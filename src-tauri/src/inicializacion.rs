//! Inicialización del plan de estudio (CU-02, HU-06).
//!
//! Lanza una instancia propia del agente con una conversación nueva y la skill
//! `smart-tutor-skills:init`. Le reenvía al frontend el razonamiento y las
//! preguntas que el agente no pudo responder con el material. Cuando el agente
//! termina, valida los cuatro archivos de `study/` (TEC-03): si están bien, guarda la conversación en los
//! metadatos de la unidad; si no (o si se cancela), borra `study/` y la
//! conversación queda descartada porque su ID no se guarda nunca.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use crate::agente::{EventoAgente, GestorAgentes};
use crate::ipc::ErrorApp;
use crate::study::{self, plan::{self, Plan}};
use crate::unidades::{Unidad, Unidades};

/// Bloque con el que la skill `init` pide datos al Estudiante.
const BLOQUE_PREGUNTAS: &str = "```smarttutor-preguntas";

/// Una pregunta de la inicialización (CU-02 p.6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PreguntaInicio {
    pub id: String,
    pub texto: String,
    pub tipo: TipoPregunta,
    #[serde(default)]
    pub opciones: Vec<String>,
    /// En una pregunta de opciones, si se puede elegir más de una.
    #[serde(default)]
    pub multiple: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum TipoPregunta {
    Fecha,
    Opcion,
    Texto,
}

/// Respuesta del Estudiante a una pregunta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct RespuestaInicio {
    pub pregunta: String,
    pub respuesta: String,
}

/// Lo que pasa durante la inicialización de una unidad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "tipo", content = "datos")]
pub enum PasoInicializacion {
    /// Fragmento del razonamiento del agente.
    Razonamiento(String),
    /// El agente usa una herramienta: está trabajando aunque no razone en voz alta.
    Trabajando,
    /// Datos que el agente no pudo inferir, en una sola tanda.
    Preguntas(Vec<PreguntaInicio>),
    /// El plan quedó escrito y válido.
    Listo(Unidad),
    /// "No se pudo generar el plan" (CU-02 p.10 alt.), con el motivo.
    Fallo(String),
}

/// Evento que escucha la página de inicialización.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct EventoInicializacion {
    pub unidad: String,
    pub paso: PasoInicializacion,
}

/// Inicializaciones en curso: la conversación creada y si ya se resolvieron.
#[derive(Default)]
pub struct Inicializaciones {
    activas: Mutex<HashMap<String, Arc<Mutex<Estado>>>>,
}

#[derive(Default)]
struct Estado {
    id_conversacion: Option<String>,
    /// Terminó (bien, mal o cancelada): lo que llegue después se ignora.
    resuelta: bool,
}

/// Qué hacer con la respuesta final del agente.
#[derive(Debug, PartialEq)]
enum Cierre {
    Preguntar(Vec<PreguntaInicio>),
    Plan(Plan, Option<String>),
    Fallo(String),
}

/// Interpreta el `Resultado` del agente: preguntas, o el plan ya escrito.
fn cerrar(texto: &str, dir_unidad: &Path) -> Cierre {
    if let Some(preguntas) = extraer_preguntas(texto) {
        return match preguntas {
            Ok(p) if !p.is_empty() => Cierre::Preguntar(p),
            Ok(_) => Cierre::Fallo("el agente mandó una tanda de preguntas vacía".into()),
            Err(e) => Cierre::Fallo(format!("las preguntas del agente no tienen el formato esperado: {e}")),
        };
    }
    // Validación de fin de paso (TEC-03): los cuatro archivos de study/.
    match study::leer(dir_unidad) {
        Ok(s) => Cierre::Plan(s.plan, s.config.examen.fecha),
        Err(errores) => Cierre::Fallo(study::describir(&errores)),
    }
}

fn extraer_preguntas(texto: &str) -> Option<Result<Vec<PreguntaInicio>, String>> {
    let (_, resto) = texto.split_once(BLOQUE_PREGUNTAS)?;
    let json = resto.split_once("```").map_or(resto, |(j, _)| j);
    #[derive(Deserialize)]
    struct Tanda {
        preguntas: Vec<PreguntaInicio>,
    }
    Some(serde_json::from_str::<Tanda>(json).map(|t| t.preguntas).map_err(|e| e.to_string()))
}

/// Primer mensaje: invoca la skill y le pasa lo que ya cargó el Estudiante.
fn mensaje_inicial(m: &crate::unidades::Metadatos) -> String {
    let mut datos = vec![format!("unidad de estudio \"{}\"", m.nombre)];
    if let Some(fecha) = &m.fecha_examen {
        datos.push(format!("fecha del examen {fecha} (no la preguntes)"));
    }
    format!("/smart-tutor-skills:init Datos que ya cargó el Estudiante: {}.", datos.join("; "))
}

fn mensaje_respuestas(respuestas: &[RespuestaInicio]) -> String {
    let lineas: Vec<String> = respuestas.iter().map(|r| format!("- {}: {}", r.pregunta, r.respuesta)).collect();
    format!("Respuestas del Estudiante:\n{}\n\nSeguí con la inicialización.", lineas.join("\n"))
}

fn borrar_study(dir_unidad: &Path) -> io::Result<()> {
    match fs::remove_dir_all(dir_unidad.join("study")) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Reacciona a cada evento del agente de inicialización.
fn al_evento(app: &tauri::AppHandle, unidad: &str, dir: &Path, estado: &Mutex<Estado>, evento: EventoAgente) {
    let emitir = |paso| {
        let _ = EventoInicializacion { unidad: unidad.to_string(), paso }.emit(app);
    };
    if estado.lock().unwrap().resuelta {
        return;
    }
    let fallar = |motivo: String| {
        estado.lock().unwrap().resuelta = true;
        let _ = borrar_study(dir);
        emitir(PasoInicializacion::Fallo(motivo));
        terminar_agente(app, unidad);
    };
    match evento {
        EventoAgente::Inicio { id_sesion } => estado.lock().unwrap().id_conversacion = Some(id_sesion),
        EventoAgente::RazonamientoParcial(t) => emitir(PasoInicializacion::Razonamiento(t)),
        EventoAgente::Herramienta { .. } => emitir(PasoInicializacion::Trabajando),
        EventoAgente::Resultado { texto } => match cerrar(&texto, dir) {
            Cierre::Preguntar(p) => emitir(PasoInicializacion::Preguntas(p)),
            Cierre::Fallo(motivo) => fallar(motivo),
            Cierre::Plan(_, fecha) => {
                let id = estado.lock().unwrap().id_conversacion.clone();
                let registro = id
                    .ok_or_else(|| "el agente no informó su conversación".to_string())
                    .and_then(|id| app.state::<Unidades>().registrar_plan(unidad, id, fecha).map_err(|e| e.to_string()));
                match registro {
                    Ok(u) => {
                        estado.lock().unwrap().resuelta = true;
                        emitir(PasoInicializacion::Listo(u));
                        terminar_agente(app, unidad);
                    }
                    Err(e) => fallar(e),
                }
            }
        },
        EventoAgente::Error(e) => fallar(e.to_string()),
        EventoAgente::Terminado => fallar("el agente terminó sin escribir el plan".into()),
        _ => {}
    }
}

fn terminar_agente(app: &tauri::AppHandle, unidad: &str) {
    let app = app.clone();
    let unidad = unidad.to_string();
    tauri::async_runtime::spawn(async move {
        app.state::<GestorAgentes>().finalizar(&unidad).await;
        app.state::<Inicializaciones>().activas.lock().unwrap().remove(&unidad);
    });
}

// Commands.

/// Arranca la inicialización (al crear la unidad o con "Inicializar plan").
#[tauri::command]
pub async fn inicializar_plan(
    app: tauri::AppHandle,
    unidades: tauri::State<'_, Unidades>,
    gestor: tauri::State<'_, GestorAgentes>,
    inicializaciones: tauri::State<'_, Inicializaciones>,
    unidad: String,
) -> Result<(), ErrorApp> {
    let metadatos = unidades.metadatos(&unidad)?;
    let dir: PathBuf = unidades.carpeta(&unidad)?;
    if gestor.activo(&unidad).is_some() {
        return Err(ErrorApp::Ocupado);
    }
    // Restos de una inicialización interrumpida (por ejemplo, la app se cerró).
    borrar_study(&dir)?;

    let estado = Arc::new(Mutex::new(Estado::default()));
    inicializaciones.activas.lock().unwrap().insert(unidad.clone(), Arc::clone(&estado));
    let (app2, unidad2, dir2) = (app.clone(), unidad.clone(), dir.clone());
    let lanzado = gestor.iniciar_inicializacion(
        &unidad,
        Box::new(move |evento| al_evento(&app2, &unidad2, &dir2, &estado, evento)),
    );
    if let Err(e) = lanzado {
        inicializaciones.activas.lock().unwrap().remove(&unidad);
        return Err(e);
    }
    gestor.enviar(&unidad, &mensaje_inicial(&metadatos)).await
}

/// "Continuar" con las respuestas a las preguntas del agente.
#[tauri::command]
pub async fn responder_inicializacion(
    gestor: tauri::State<'_, GestorAgentes>,
    unidad: String,
    respuestas: Vec<RespuestaInicio>,
) -> Result<(), ErrorApp> {
    gestor.enviar(&unidad, &mensaje_respuestas(&respuestas)).await
}

/// "Cancelar": termina el agente sin escribir el plan y descarta la conversación.
#[tauri::command]
pub async fn cancelar_inicializacion(
    unidades: tauri::State<'_, Unidades>,
    gestor: tauri::State<'_, GestorAgentes>,
    inicializaciones: tauri::State<'_, Inicializaciones>,
    unidad: String,
) -> Result<(), ErrorApp> {
    let estado = inicializaciones.activas.lock().unwrap().remove(&unidad);
    if let Some(e) = estado {
        e.lock().unwrap().resuelta = true;
    }
    gestor.finalizar(&unidad).await;
    borrar_study(&unidades.carpeta(&unidad)?)?;
    Ok(())
}

/// Plan de la unidad, para el Resumen.
#[tauri::command]
pub fn leer_plan(unidades: tauri::State<'_, Unidades>, unidad: String) -> Result<Plan, ErrorApp> {
    let texto = fs::read_to_string(study::carpeta(&unidades.carpeta(&unidad)?).join(study::PLAN))?;
    plan::leer_plan(&texto).map_err(|e| ErrorApp::PlanInvalido { mensaje: e.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "# Plan\n\n## T1. Procesos — [pendiente]\nQuiz intermedio: —\n\n- [ ] 1.1 Qué es (~12 min)\n  - Fuente: `a.pdf` p. 1–6\n  - Puntos clave: uno; dos; tres\n\n## Examen final\nEstado: pendiente\n";
    const CONFIG: &str = "# SO — Parcial\n\n## Examen\n- Fecha: 2027-03-15\n- Formato: —\n- Cantidad de preguntas y duración: —\n- Escala: —\n- Umbral para avanzar: 80%\n\n## Temas (peso en el examen)\n- T1 Procesos: alto\n";

    #[test]
    fn interpreta_las_preguntas_del_agente() {
        let texto = "Relevé el material.\n\n```smarttutor-preguntas\n{\"preguntas\": [{\"id\": \"fecha_examen\", \"texto\": \"¿Cuándo es?\", \"tipo\": \"fecha\"}, {\"id\": \"formato\", \"texto\": \"¿Cómo es?\", \"tipo\": \"opcion\", \"opciones\": [\"Oral\", \"Mixto\"], \"multiple\": false}]}\n```";
        let dir = tempfile::tempdir().unwrap();
        let Cierre::Preguntar(p) = cerrar(texto, dir.path()) else { panic!() };
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].tipo, TipoPregunta::Fecha);
        assert_eq!(p[1].opciones, ["Oral", "Mixto"]);
    }

    #[test]
    fn preguntas_mal_formadas_son_un_fallo() {
        let dir = tempfile::tempdir().unwrap();
        let cierre = cerrar("```smarttutor-preguntas\n{\"preguntas\": [{\"id\": 1}]}\n```", dir.path());
        assert!(matches!(cierre, Cierre::Fallo(m) if m.contains("formato")));
    }

    #[test]
    fn sin_preguntas_valida_el_plan_y_lee_la_fecha() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(cerrar("Plan listo.", dir.path()), Cierre::Fallo(m) if m.contains("plan.md")));

        let study = dir.path().join("study");
        fs::create_dir(&study).unwrap();
        fs::write(study.join("plan.md"), "# Plan\n").unwrap();
        assert!(matches!(cerrar("Plan listo.", dir.path()), Cierre::Fallo(m) if m.contains("no tiene temas")));

        fs::write(study.join("plan.md"), PLAN).unwrap();
        fs::write(study.join("config.md"), CONFIG).unwrap();
        // Sin reviews.md ni log.md el paso no cierra: se validan los cuatro archivos.
        assert!(matches!(cerrar("Plan listo.", dir.path()), Cierre::Fallo(m) if m.contains("study/reviews.md, falta el archivo")));
        fs::write(study.join("reviews.md"), crate::study::reviews::escribir_reviews(&Default::default())).unwrap();
        fs::write(study.join("log.md"), crate::study::log::escribir_log(&[])).unwrap();
        let Cierre::Plan(plan, fecha) = cerrar("Plan listo.", dir.path()) else { panic!() };
        assert_eq!(plan.temas.len(), 1);
        assert_eq!(fecha.as_deref(), Some("2027-03-15"));
    }

    #[test]
    fn el_mensaje_inicial_pasa_la_fecha_si_ya_esta() {
        let mut m = crate::unidades::Metadatos {
            nombre: "SO".into(),
            tipo: None,
            fecha_examen: None,
            creada: "2026-12-14".into(),
            id_conversacion: None,
        };
        assert!(mensaje_inicial(&m).starts_with("/smart-tutor-skills:init "));
        assert!(!mensaje_inicial(&m).contains("fecha"));
        m.fecha_examen = Some("2027-03-15".into());
        assert!(mensaje_inicial(&m).contains("2027-03-15"));
    }

    /// Valida una carpeta inicializada por el agente real:
    /// `UNIDAD_REAL=<carpeta> cargo test --lib -- --ignored plan_real`.
    #[test]
    #[ignore]
    fn plan_real_es_valido() {
        let dir = std::env::var("UNIDAD_REAL").expect("falta UNIDAD_REAL");
        match cerrar("Plan listo.", Path::new(&dir)) {
            Cierre::Plan(plan, fecha) => println!("{} temas, {} min en total, examen {fecha:?}", plan.temas.len(), plan.total_min),
            otro => panic!("{otro:?}"),
        }
    }

    #[test]
    fn borrar_study_tolera_que_no_exista() {
        let dir = tempfile::tempdir().unwrap();
        borrar_study(dir.path()).unwrap();
        fs::create_dir_all(dir.path().join("study/lecturas")).unwrap();
        borrar_study(dir.path()).unwrap();
        assert!(!dir.path().join("study").exists());
    }
}
