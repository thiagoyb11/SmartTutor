//! Adaptador de Claude Code (TEC-01).
//!
//! Lanza `claude -p` con stream-json por stdin/stdout, carga las skills como
//! plugin (`--plugin-dir`, SPK-11) y traduce su salida a `EventoAgente`. Las
//! líneas que no se reconocen se ignoran, para que una versión nueva del CLI
//! no rompa la app. Formato verificado con Claude Code 2.1.346.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Value, json};

use super::deteccion::buscar_ejecutable;
use super::proceso::ProcesoLineas;
use super::{
    AdaptadorAgente, Agente, ConfigLanzamiento, Emisor, EventoAgente, InfoAgente, Modelo, Sesion,
    TipoAgente,
};
use crate::ipc::ErrorApp;

/// Texto con el que el CLI informa que no hay sesión iniciada.
const SIN_SESION: &str = "Not logged in";

/// Rutas donde suele instalarse Claude Code, si la shell de login no lo encuentra.
const RUTAS_CONOCIDAS: [&str; 5] = [
    "~/.local/bin/claude",
    "~/.claude/local/claude",
    "/opt/homebrew/bin/claude",
    "/usr/local/bin/claude",
    "~/.npm-global/bin/claude",
];

/// Tiempo máximo para `claude auth status`.
const ESPERA_VERIFICACION: Duration = Duration::from_secs(15);

/// Adaptador de Claude Code.
pub struct ClaudeCode;

#[async_trait]
impl AdaptadorAgente for ClaudeCode {
    fn info(&self) -> InfoAgente {
        // Alias de `--model`: siempre apuntan al último modelo de cada familia.
        let modelo = |id: &str, nombre: &str| Modelo { id: id.into(), nombre: nombre.into() };
        InfoAgente {
            tipo: TipoAgente::ClaudeCode,
            nombre: "Claude Code".into(),
            instalacion: "https://docs.anthropic.com/en/docs/claude-code/setup".into(),
            modelos: vec![
                modelo("fable", "Fable"),
                modelo("opus", "Opus"),
                modelo("sonnet", "Sonnet"),
                modelo("haiku", "Haiku"),
            ],
        }
    }

    async fn detectar(&self) -> Option<PathBuf> {
        buscar_ejecutable("claude", &RUTAS_CONOCIDAS).await
    }

    async fn verificar(&self, ejecutable: &Path) -> Result<(), ErrorApp> {
        // `auth status` responde al instante y no consume uso de la cuenta.
        let salida = tokio::time::timeout(
            ESPERA_VERIFICACION,
            tokio::process::Command::new(ejecutable)
                .args(["auth", "status", "--json"])
                .stdin(Stdio::null())
                .kill_on_drop(true)
                .output(),
        )
        .await
        .map_err(|_| ErrorApp::Agente {
            mensaje: "Claude Code no respondió a tiempo".into(),
        })?
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => {
                ErrorApp::NoEncontrado
            }
            _ => ErrorApp::from(e),
        })?;
        interpretar_estado_sesion(&salida.stdout, &salida.stderr)
    }

    fn lanzar(
        &self,
        config: &ConfigLanzamiento,
        emitir: Emisor,
    ) -> Result<Box<dyn Agente>, ErrorApp> {
        let detener_pendiente = Arc::new(AtomicBool::new(false));
        let pendiente = Arc::clone(&detener_pendiente);
        let traducir = move |linea: &str| {
            let eventos = traducir(linea, pendiente.load(Ordering::SeqCst));
            if eventos
                .iter()
                .any(|e| matches!(e, EventoAgente::Detenido | EventoAgente::Resultado { .. }))
            {
                pendiente.store(false, Ordering::SeqCst);
            }
            eventos
        };
        let proceso = ProcesoLineas::lanzar(
            &config.ejecutable,
            &argumentos(config),
            &config.dir_unidad,
            traducir,
            emitir,
        )?;
        Ok(Box::new(SesionClaudeCode {
            proceso,
            pedidos: AtomicU64::new(0),
            detener_pendiente,
        }))
    }
}

/// Una sesión viva de Claude Code.
struct SesionClaudeCode {
    proceso: ProcesoLineas,
    pedidos: AtomicU64,
    /// Hay un pedido de detener sin resolver: el próximo resultado con error es `Detenido`.
    detener_pendiente: Arc<AtomicBool>,
}

#[async_trait]
impl Agente for SesionClaudeCode {
    async fn enviar(&self, texto: &str) -> Result<(), ErrorApp> {
        let mensaje = json!({
            "type": "user",
            "message": { "role": "user", "content": texto },
        });
        self.proceso.escribir_linea(&mensaje.to_string()).await
    }

    async fn detener_respuesta(&self) -> Result<(), ErrorApp> {
        let id = self.pedidos.fetch_add(1, Ordering::Relaxed) + 1;
        self.detener_pendiente.store(true, Ordering::SeqCst);
        let pedido = json!({
            "type": "control_request",
            "request_id": format!("detener-{id}"),
            "request": { "subtype": "interrupt" },
        });
        self.proceso.escribir_linea(&pedido.to_string()).await
    }

    async fn terminar(&self) {
        self.proceso.terminar().await;
    }
}

/// Interpreta la salida de `claude auth status --json`: solo se lee `loggedIn`.
fn interpretar_estado_sesion(stdout: &[u8], stderr: &[u8]) -> Result<(), ErrorApp> {
    match serde_json::from_slice::<Value>(stdout)
        .ok()
        .and_then(|v| v.get("loggedIn").and_then(Value::as_bool))
    {
        Some(true) => Ok(()),
        Some(false) => Err(ErrorApp::SinSesion),
        None => {
            let detalle = String::from_utf8_lossy(if stderr.is_empty() { stdout } else { stderr });
            Err(ErrorApp::Agente {
                mensaje: format!("respuesta inesperada de Claude Code: {}", detalle.trim()),
            })
        }
    }
}

fn argumentos(config: &ConfigLanzamiento) -> Vec<String> {
    let mut args: Vec<String> = [
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        // Sin este ajuste el razonamiento llega vacío; con él llega un resumen.
        "--settings",
        r#"{"showThinkingSummaries":true}"#,
        // Sin pedir permiso solo se aceptan ediciones dentro de la carpeta de la
        // unidad (su directorio de trabajo): ahí escribe `study/` (RN-07).
        "--permission-mode",
        "acceptEdits",
        "--plugin-dir",
    ]
    .map(String::from)
    .into();
    args.push(config.dir_skills.to_string_lossy().into_owned());
    match &config.sesion {
        Sesion::Nueva(id) => args.extend(["--session-id".into(), id.clone()]),
        Sesion::Retomar(id) => args.extend(["--resume".into(), id.clone()]),
    }
    if let Some(modelo) = &config.modelo {
        args.extend(["--model".into(), modelo.clone()]);
    }
    args
}

/// Traduce una línea de stream-json a cero o más eventos.
///
/// `detener_pendiente`: se pidió detener la respuesta. El CLI informa la
/// respuesta interrumpida como un resultado con error (`error_during_execution`).
fn traducir(linea: &str, detener_pendiente: bool) -> Vec<EventoAgente> {
    let Ok(v) = serde_json::from_str::<Value>(linea) else {
        return vec![];
    };
    let texto = |v: &Value, clave: &str| v.get(clave).and_then(Value::as_str).map(String::from);

    match v.get("type").and_then(Value::as_str) {
        Some("system") if v.get("subtype").and_then(Value::as_str) == Some("init") => {
            texto(&v, "session_id")
                .map(|id_sesion| vec![EventoAgente::Inicio { id_sesion }])
                .unwrap_or_default()
        }
        Some("stream_event") => {
            let delta = &v["event"]["delta"];
            match delta.get("type").and_then(Value::as_str) {
                Some("text_delta") => texto(delta, "text").map(EventoAgente::TextoParcial),
                Some("thinking_delta") => {
                    texto(delta, "thinking").map(EventoAgente::RazonamientoParcial)
                }
                _ => None,
            }
            .into_iter()
            .collect()
        }
        Some("assistant") => v["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|bloque| match bloque.get("type").and_then(Value::as_str) {
                Some("text") => texto(bloque, "text").map(EventoAgente::Texto),
                Some("thinking") => texto(bloque, "thinking").map(EventoAgente::Razonamiento),
                Some("tool_use") => {
                    texto(bloque, "name").map(|nombre| EventoAgente::Herramienta { nombre })
                }
                _ => None,
            })
            .collect(),
        Some("result") => {
            let resultado = texto(&v, "result").unwrap_or_default();
            if v.get("is_error").and_then(Value::as_bool).unwrap_or(false) {
                if detener_pendiente {
                    return vec![EventoAgente::Detenido];
                }
                let error = if resultado.contains(SIN_SESION) {
                    ErrorApp::SinSesion
                } else {
                    ErrorApp::Agente { mensaje: resultado }
                };
                vec![EventoAgente::Error(error)]
            } else {
                vec![EventoAgente::Resultado { texto: resultado }]
            }
        }
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agente::prueba::{claude_falso, esperar_contenido, juntar_hasta};
    use std::path::PathBuf;
    use std::time::Duration;
    use tokio::sync::mpsc;

    struct Prueba {
        _herramientas: tempfile::TempDir,
        dir_herramientas: PathBuf,
        unidad: tempfile::TempDir,
        proceso: Box<dyn Agente>,
        eventos: mpsc::UnboundedReceiver<EventoAgente>,
    }

    fn lanzar(salida: &str, stderr: &str, codigo: i32, sesion: Sesion) -> Prueba {
        let herramientas = tempfile::tempdir().unwrap();
        let unidad = tempfile::tempdir().unwrap();
        let config = ConfigLanzamiento {
            ejecutable: claude_falso(herramientas.path(), salida, stderr, codigo),
            dir_unidad: unidad.path().to_path_buf(),
            dir_skills: PathBuf::from("/recursos/smart-tutor-skills"),
            sesion,
            modelo: None,
        };
        let (tx, eventos) = mpsc::unbounded_channel();
        let proceso = ClaudeCode.lanzar(&config, Box::new(move |e| {
            let _ = tx.send(e);
        }))
        .unwrap();
        Prueba {
            dir_herramientas: herramientas.path().to_path_buf(),
            _herramientas: herramientas,
            unidad,
            proceso,
            eventos,
        }
    }

    const RESPUESTA_NORMAL: &str = concat!(
        r#"{"type":"system","subtype":"init","session_id":"abc-123"}"#,
        "\n",
        r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"Pienso"}}}"#,
        "\n",
        r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hola"}}}"#,
        "\n",
        r#"{"type":"tipo_nuevo_del_cli","dato":1}"#,
        "\n",
        "esto no es json\n",
        r#"{"type":"assistant","message":{"content":[{"type":"thinking","thinking":"Pienso"},{"type":"tool_use","name":"Read","input":{}},{"type":"text","text":"Hola"}]}}"#,
        "\n",
        r#"{"type":"result","subtype":"success","is_error":false,"result":"Hola"}"#,
        "\n",
    );

    #[tokio::test(flavor = "multi_thread")]
    async fn respuesta_normal_se_traduce_en_orden() {
        let mut p = lanzar(RESPUESTA_NORMAL, "", 0, Sesion::Nueva("abc-123".into()));
        let eventos =
            juntar_hasta(&mut p.eventos, |e| matches!(e, EventoAgente::Resultado { .. })).await;
        assert_eq!(
            eventos,
            vec![
                EventoAgente::Inicio { id_sesion: "abc-123".into() },
                EventoAgente::RazonamientoParcial("Pienso".into()),
                EventoAgente::TextoParcial("Hola".into()),
                EventoAgente::Razonamiento("Pienso".into()),
                EventoAgente::Herramienta { nombre: "Read".into() },
                EventoAgente::Texto("Hola".into()),
                EventoAgente::Resultado { texto: "Hola".into() },
            ]
        );
        p.proceso.terminar().await;
        let fin = juntar_hasta(&mut p.eventos, |e| *e == EventoAgente::Terminado).await;
        assert_eq!(fin, vec![EventoAgente::Terminado], "terminar a pedido no es un error");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lanza_con_los_argumentos_y_la_carpeta_de_la_unidad() {
        let mut p = lanzar("", "", 0, Sesion::Retomar("abc-123".into()));
        let args = esperar_contenido(&p.dir_herramientas.join("args.txt"), "abc-123").await;
        let args: Vec<&str> = args.lines().collect();
        assert_eq!(
            args,
            [
                "-p",
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
                "--verbose",
                "--include-partial-messages",
                "--settings",
                r#"{"showThinkingSummaries":true}"#,
                "--permission-mode",
                "acceptEdits",
                "--plugin-dir",
                "/recursos/smart-tutor-skills",
                "--resume",
                "abc-123",
            ]
        );
        let cwd = esperar_contenido(&p.dir_herramientas.join("cwd.txt"), "/").await;
        assert_eq!(
            std::fs::canonicalize(cwd.trim()).unwrap(),
            std::fs::canonicalize(p.unidad.path()).unwrap()
        );
        p.proceso.terminar().await;
        juntar_hasta(&mut p.eventos, |e| *e == EventoAgente::Terminado).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn sin_sesion_iniciada_devuelve_sin_sesion() {
        let salida = concat!(
            r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in · Please run /login"}"#,
            "\n"
        );
        let mut p = lanzar(salida, "", 0, Sesion::Nueva("x".into()));
        let eventos = juntar_hasta(&mut p.eventos, |e| matches!(e, EventoAgente::Error(_))).await;
        assert_eq!(eventos, vec![EventoAgente::Error(ErrorApp::SinSesion)]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn salida_con_error_informa_el_stderr() {
        let mut p = lanzar("", "algo salió mal\n", 1, Sesion::Nueva("x".into()));
        let eventos = juntar_hasta(&mut p.eventos, |e| *e == EventoAgente::Terminado).await;
        assert_eq!(
            eventos,
            vec![
                EventoAgente::Error(ErrorApp::Agente { mensaje: "algo salió mal".into() }),
                EventoAgente::Terminado,
            ]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn envia_mensajes_y_pedidos_de_detener_por_stdin() {
        let mut p = lanzar("", "", 0, Sesion::Nueva("x".into()));
        p.proceso.enviar("¿Qué es un grafo?").await.unwrap();
        p.proceso.detener_respuesta().await.unwrap();

        let stdin = esperar_contenido(&p.dir_herramientas.join("stdin.txt"), "interrupt").await;
        let lineas: Vec<Value> = stdin.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(
            lineas,
            vec![
                json!({"type":"user","message":{"role":"user","content":"¿Qué es un grafo?"}}),
                json!({"type":"control_request","request_id":"detener-1","request":{"subtype":"interrupt"}}),
            ]
        );
        p.proceso.terminar().await;
        juntar_hasta(&mut p.eventos, |e| *e == EventoAgente::Terminado).await;
    }

    /// Prueba contra el Claude Code real con la sesión del usuario. Consume uso
    /// de su cuenta, por eso no corre por defecto:
    /// `CLAUDE_REAL=$(which claude) cargo test --lib claude_real -- --ignored`
    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn claude_real_responde_se_detiene_y_sigue_vivo() {
        let ejecutable = PathBuf::from(std::env::var("CLAUDE_REAL").expect("definí CLAUDE_REAL"));
        let unidad = tempfile::tempdir().unwrap();
        let plugin = tempfile::tempdir().unwrap();
        let config = ConfigLanzamiento {
            ejecutable,
            dir_unidad: unidad.path().to_path_buf(),
            dir_skills: plugin.path().to_path_buf(),
            sesion: Sesion::Nueva("6d1f3a52-0b7e-4c1a-9f2d-3e8b7c4a5d10".into()),
            modelo: None,
        };
        let (tx, mut eventos) = mpsc::unbounded_channel();
        let proceso = ClaudeCode.lanzar(&config, Box::new(move |e| {
            let _ = tx.send(e);
        }))
        .unwrap();
        let espera = Duration::from_secs(120);

        proceso
            .enviar("Pensá con cuidado y escribí unas 400 palabras sobre grafos dirigidos.")
            .await
            .unwrap();
        let mut vistos = vec![];
        tokio::time::timeout(espera, async {
            while let Some(e) = eventos.recv().await {
                if matches!(e, EventoAgente::TextoParcial(_)) && !vistos.iter().any(|v| matches!(v, EventoAgente::TextoParcial(_))) {
                    proceso.detener_respuesta().await.unwrap();
                }
                let fin = matches!(e, EventoAgente::Detenido | EventoAgente::Resultado { .. } | EventoAgente::Error(_));
                vistos.push(e);
                if fin { break; }
            }
        }).await.unwrap();
        eprintln!("primera respuesta: {:?}", vistos.iter().map(|e| format!("{e:?}").chars().take(60).collect::<String>()).collect::<Vec<_>>());
        assert!(matches!(vistos.first(), Some(EventoAgente::Inicio { id_sesion }) if id_sesion.starts_with("6d1f3a52")));
        assert!(vistos.iter().any(|e| matches!(e, EventoAgente::RazonamientoParcial(t) if !t.is_empty())), "no llegó razonamiento");
        assert_eq!(vistos.last(), Some(&EventoAgente::Detenido));

        proceso.enviar("Respondé solo: ok").await.unwrap();
        let segunda = juntar_hasta(&mut eventos, |e| matches!(e, EventoAgente::Resultado { .. } | EventoAgente::Error(_))).await;
        assert!(matches!(segunda.last(), Some(EventoAgente::Resultado { texto }) if texto.to_lowercase().contains("ok")), "{segunda:?}");

        proceso.terminar().await;
        let fin = juntar_hasta(&mut eventos, |e| *e == EventoAgente::Terminado).await;
        assert!(!fin.iter().any(|e| matches!(e, EventoAgente::Error(_))), "{fin:?}");
    }

    #[test]
    fn resultado_con_error_tras_detener_es_detenido() {
        // Formato verificado con Claude Code 2.1.346.
        let linea = r#"{"type":"result","subtype":"error_during_execution","is_error":true,"result":""}"#;
        assert_eq!(traducir(linea, true), vec![EventoAgente::Detenido]);
        assert_eq!(
            traducir(linea, false),
            vec![EventoAgente::Error(ErrorApp::Agente { mensaje: String::new() })]
        );
    }

    #[test]
    fn ejecutable_inexistente_devuelve_no_encontrado() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let config = ConfigLanzamiento {
                ejecutable: PathBuf::from("/no/existe/claude"),
                dir_unidad: std::env::temp_dir(),
                dir_skills: PathBuf::from("/x"),
                sesion: Sesion::Nueva("x".into()),
                modelo: None,
            };
            let resultado = ClaudeCode.lanzar(&config, Box::new(|_| {}));
            assert!(matches!(resultado, Err(ErrorApp::NoEncontrado)));
        });
    }

    async fn verificar_con(salida: &str, codigo: i32) -> Result<(), ErrorApp> {
        let dir = tempfile::tempdir().unwrap();
        let ejecutable = claude_falso(dir.path(), salida, "", codigo);
        let resultado = ClaudeCode.verificar(&ejecutable).await;
        let args = std::fs::read_to_string(dir.path().join("args.txt")).unwrap();
        assert_eq!(args, "auth\nstatus\n--json\n");
        resultado
    }

    #[tokio::test]
    async fn verificar_con_sesion_iniciada_es_ok() {
        let salida = r#"{"loggedIn":true,"authMethod":"claude.ai","email":"x@y.z"}"#;
        assert_eq!(verificar_con(salida, 0).await, Ok(()));
    }

    #[tokio::test]
    async fn verificar_sin_sesion_devuelve_sin_sesion() {
        assert_eq!(verificar_con(r#"{"loggedIn":false}"#, 1).await, Err(ErrorApp::SinSesion));
    }

    #[tokio::test]
    async fn verificar_con_salida_inesperada_devuelve_error_del_agente() {
        assert!(matches!(
            verificar_con("command not found", 1).await,
            Err(ErrorApp::Agente { .. })
        ));
    }

    #[tokio::test]
    async fn verificar_ejecutable_inexistente_devuelve_no_encontrado() {
        assert_eq!(
            ClaudeCode.verificar(Path::new("/no/existe/claude")).await,
            Err(ErrorApp::NoEncontrado)
        );
    }

    #[test]
    fn el_modelo_elegido_se_pasa_con_model() {
        let mut config = ConfigLanzamiento {
            ejecutable: PathBuf::from("/x/claude"),
            dir_unidad: PathBuf::from("/u"),
            dir_skills: PathBuf::from("/s"),
            sesion: Sesion::Retomar("id".into()),
            modelo: None,
        };
        assert!(!argumentos(&config).contains(&"--model".to_string()));
        config.modelo = Some("sonnet".into());
        assert!(argumentos(&config).ends_with(&["--model".to_string(), "sonnet".to_string()]));
    }

    /// Con el CLI real: `CLAUDE_REAL=$(which claude) cargo test --lib claude_real -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn claude_real_se_detecta_y_tiene_sesion() {
        let real = PathBuf::from(std::env::var("CLAUDE_REAL").expect("falta CLAUDE_REAL"));
        assert_eq!(ClaudeCode.detectar().await, Some(real.clone()));
        assert_eq!(ClaudeCode.verificar(&real).await, Ok(()));
    }
}

