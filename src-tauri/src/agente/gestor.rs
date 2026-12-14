//! Política de procesos del agente (TEC-01 paso 2, RN-02, RN-03).
//!
//! - La inicialización corre en un agente propio que crea la conversación de
//!   la unidad de estudio con un ID nuevo. Quien llama guarda ese ID solo si
//!   el plan quedó bien escrito; si la inicialización falla o se cancela, el ID
//!   no se guarda y la conversación queda descartada (nunca se retoma). No se
//!   borra nada del almacenamiento del agente: la app no depende de cómo guarda
//!   sus conversaciones.
//! - Cada paso de estudio y cada tarea fuera de un paso usan un agente propio,
//!   que retoma la conversación de la unidad y vive hasta que se lo finaliza.
//! - Una unidad de estudio tiene como máximo un agente activo: dos procesos
//!   nunca usan la misma conversación a la vez.
//!
//! El gestor solo conoce la interfaz `AdaptadorAgente`/`Agente`, así que la
//! política es la misma para cualquier agente.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use serde::Serialize;
use specta::Type;

use super::{AdaptadorAgente, Agente, ConfigLanzamiento, Emisor, EventoAgente, Sesion};
use crate::ipc::ErrorApp;

/// Para qué se lanzó el agente de una unidad de estudio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub enum UsoAgente {
    /// Crea el plan y la conversación de la unidad (CU-02).
    Inicializacion,
    /// Un paso de estudio (`study:next`); el chat va a este agente.
    Paso,
    /// Una tarea fuera de un paso (por ejemplo, rehacer la planificación).
    Tarea,
}

struct Activo {
    uso: UsoAgente,
    generacion: u64,
    /// `None` mientras el agente se está lanzando.
    agente: Option<Arc<dyn Agente>>,
}

type Registro = Arc<Mutex<HashMap<String, Activo>>>;

#[derive(Clone)]
struct Conexion {
    ejecutable: PathBuf,
    modelo: Option<String>,
}

/// Administra los agentes activos de todas las unidades de estudio.
pub struct GestorAgentes {
    adaptador: Box<dyn AdaptadorAgente>,
    /// Carpeta raíz de la app (`~/SmartTutor`): cada unidad es `raiz/<id>`.
    raiz: PathBuf,
    dir_skills: PathBuf,
    /// Agente conectado en Configuración (HU-01); `None` si no hay ninguno.
    conexion: RwLock<Option<Conexion>>,
    activos: Registro,
    generaciones: AtomicU64,
}

impl GestorAgentes {
    pub fn new(adaptador: Box<dyn AdaptadorAgente>, raiz: PathBuf, dir_skills: PathBuf) -> Self {
        Self {
            adaptador,
            raiz,
            dir_skills,
            conexion: RwLock::new(None),
            activos: Arc::new(Mutex::new(HashMap::new())),
            generaciones: AtomicU64::new(0),
        }
    }

    /// Usa este ejecutable y modelo para los próximos agentes que se lancen.
    /// Los agentes que ya están corriendo no cambian.
    pub fn conectar(&self, ejecutable: PathBuf, modelo: Option<String>) {
        *self.conexion.write().unwrap() = Some(Conexion { ejecutable, modelo });
    }

    /// Sin agente conectado, lanzar devuelve `NoEncontrado`.
    pub fn desconectar(&self) {
        *self.conexion.write().unwrap() = None;
    }

    /// Lanza la inicialización de la unidad con una conversación nueva y
    /// devuelve su ID. Quien llama lo guarda en los metadatos solo si el plan
    /// quedó bien escrito.
    pub fn iniciar_inicializacion(&self, unidad: &str, emitir: Emisor) -> Result<String, ErrorApp> {
        let id = uuid::Uuid::new_v4().to_string();
        self.lanzar(unidad, UsoAgente::Inicializacion, Sesion::Nueva(id.clone()), emitir)?;
        Ok(id)
    }

    /// Lanza un agente que retoma la conversación de la unidad, para un paso
    /// de estudio o una tarea.
    pub fn iniciar(
        &self,
        unidad: &str,
        uso: UsoAgente,
        id_conversacion: &str,
        emitir: Emisor,
    ) -> Result<(), ErrorApp> {
        assert!(
            uso != UsoAgente::Inicializacion,
            "la inicialización se lanza con iniciar_inicializacion"
        );
        self.lanzar(unidad, uso, Sesion::Retomar(id_conversacion.to_string()), emitir)
    }

    /// Uso del agente activo de la unidad, si hay uno.
    pub fn activo(&self, unidad: &str) -> Option<UsoAgente> {
        self.activos.lock().unwrap().get(unidad).map(|a| a.uso)
    }

    /// Manda un mensaje al agente activo de la unidad.
    pub async fn enviar(&self, unidad: &str, texto: &str) -> Result<(), ErrorApp> {
        self.agente(unidad)?.enviar(texto).await
    }

    /// Interrumpe la respuesta en curso del agente activo de la unidad.
    pub async fn detener_respuesta(&self, unidad: &str) -> Result<(), ErrorApp> {
        self.agente(unidad)?.detener_respuesta().await
    }

    /// Termina el agente activo de la unidad (fin del paso, cancelación).
    pub async fn finalizar(&self, unidad: &str) {
        let activo = self.activos.lock().unwrap().remove(unidad);
        if let Some(agente) = activo.and_then(|a| a.agente) {
            agente.terminar().await;
        }
    }

    /// Termina todos los agentes (cierre de la app).
    pub async fn terminar_todos(&self) {
        let activos: Vec<_> = self.activos.lock().unwrap().drain().collect();
        for (_, activo) in activos {
            if let Some(agente) = activo.agente {
                agente.terminar().await;
            }
        }
    }

    fn agente(&self, unidad: &str) -> Result<Arc<dyn Agente>, ErrorApp> {
        self.activos
            .lock()
            .unwrap()
            .get(unidad)
            .and_then(|a| a.agente.clone())
            .ok_or(ErrorApp::SinAgente)
    }

    fn lanzar(
        &self,
        unidad: &str,
        uso: UsoAgente,
        sesion: Sesion,
        emitir: Emisor,
    ) -> Result<(), ErrorApp> {
        validar_id(unidad)?;
        let Conexion { ejecutable, modelo } = self
            .conexion
            .read()
            .unwrap()
            .clone()
            .ok_or(ErrorApp::NoEncontrado)?;
        let generacion = self.generaciones.fetch_add(1, Ordering::Relaxed);

        // Reservar la unidad antes de lanzar: así el chequeo y la reserva son
        // atómicos, y un `Terminado` temprano encuentra la entrada.
        {
            let mut activos = self.activos.lock().unwrap();
            if activos.contains_key(unidad) {
                return Err(ErrorApp::Ocupado);
            }
            activos.insert(unidad.to_string(), Activo { uso, generacion, agente: None });
        }

        let config = ConfigLanzamiento {
            ejecutable,
            dir_unidad: self.raiz.join(unidad),
            dir_skills: self.dir_skills.clone(),
            sesion,
            modelo,
        };
        let emitir = liberar_al_terminar(Arc::clone(&self.activos), unidad.to_string(), generacion, emitir);

        match self.adaptador.lanzar(&config, emitir) {
            Ok(agente) => {
                let mut activos = self.activos.lock().unwrap();
                match activos.get_mut(unidad) {
                    Some(a) if a.generacion == generacion => a.agente = Some(Arc::from(agente)),
                    // Ya terminó (o se finalizó) mientras se lanzaba: se suelta y termina.
                    _ => {}
                }
                Ok(())
            }
            Err(e) => {
                quitar_si_es(&self.activos, unidad, generacion);
                Err(e)
            }
        }
    }
}

/// Envuelve el emisor para sacar al agente del registro cuando termina solo.
fn liberar_al_terminar(activos: Registro, unidad: String, generacion: u64, emitir: Emisor) -> Emisor {
    Box::new(move |evento| {
        if evento == EventoAgente::Terminado {
            quitar_si_es(&activos, &unidad, generacion);
        }
        emitir(evento);
    })
}

/// Quita la entrada de la unidad solo si es de esa generación (no una más nueva).
fn quitar_si_es(activos: &Registro, unidad: &str, generacion: u64) {
    let mut activos = activos.lock().unwrap();
    if activos.get(unidad).is_some_and(|a| a.generacion == generacion) {
        activos.remove(unidad);
    }
}

/// El ID de la unidad es el nombre de su carpeta: no puede salir de la raíz.
fn validar_id(unidad: &str) -> Result<(), ErrorApp> {
    let valido = !unidad.is_empty()
        && Path::new(unidad).components().count() == 1
        && !matches!(unidad, "." | "..")
        && !unidad.contains(['/', '\\']);
    if valido { Ok(()) } else { Err(ErrorApp::UnidadInvalida) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agente::ClaudeCode;
    use crate::agente::prueba::{claude_falso, esperar_contenido, juntar_hasta};
    use tokio::sync::mpsc;

    struct Prueba {
        herramientas: tempfile::TempDir,
        raiz: tempfile::TempDir,
        gestor: GestorAgentes,
    }

    /// Gestor con un `claude` falso que espera en stdin hasta que lo terminen.
    fn preparar(salida: &str) -> Prueba {
        let herramientas = tempfile::tempdir().unwrap();
        let raiz = tempfile::tempdir().unwrap();
        for unidad in ["u1", "u2"] {
            std::fs::create_dir(raiz.path().join(unidad)).unwrap();
        }
        let gestor = GestorAgentes::new(
            Box::new(ClaudeCode),
            raiz.path().to_path_buf(),
            PathBuf::from("/recursos/smart-tutor-skills"),
        );
        gestor.conectar(claude_falso(herramientas.path(), salida, "", 0), None);
        Prueba { herramientas, raiz, gestor }
    }

    fn canal() -> (Emisor, mpsc::UnboundedReceiver<EventoAgente>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Box::new(move |e| { let _ = tx.send(e); }), rx)
    }

    async fn argumentos(p: &Prueba, contiene: &str) -> Vec<String> {
        esperar_contenido(&p.herramientas.path().join("args.txt"), contiene)
            .await
            .lines()
            .map(String::from)
            .collect()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn inicializacion_crea_conversacion_nueva_con_id_propio() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        let id = p.gestor.iniciar_inicializacion("u1", emitir).unwrap();

        assert!(uuid::Uuid::parse_str(&id).is_ok());
        let args = argumentos(&p, &id).await;
        assert!(args.windows(2).any(|w| w == ["--session-id", id.as_str()]));
        assert_eq!(p.gestor.activo("u1"), Some(UsoAgente::Inicializacion));
        let cwd = esperar_contenido(&p.herramientas.path().join("cwd.txt"), "u1").await;
        assert_eq!(
            std::fs::canonicalize(cwd.trim()).unwrap(),
            std::fs::canonicalize(p.raiz.path().join("u1")).unwrap()
        );
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reintentar_la_inicializacion_usa_otra_conversacion() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        let primera = p.gestor.iniciar_inicializacion("u1", emitir).unwrap();
        p.gestor.finalizar("u1").await; // cancelación: el ID no se guarda
        let (emitir, _rx) = canal();
        let segunda = p.gestor.iniciar_inicializacion("u1", emitir).unwrap();
        assert_ne!(primera, segunda);
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn paso_retoma_la_conversacion_de_la_unidad() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        let args = argumentos(&p, "conv-1").await;
        assert!(args.windows(2).any(|w| w == ["--resume", "conv-1"]));
        assert_eq!(p.gestor.activo("u1"), Some(UsoAgente::Paso));
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn unidad_con_agente_activo_esta_ocupada() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        let (emitir, _rx2) = canal();
        assert_eq!(
            p.gestor.iniciar("u1", UsoAgente::Tarea, "conv-1", emitir),
            Err(ErrorApp::Ocupado)
        );
        let (emitir, _rx3) = canal();
        assert_eq!(p.gestor.iniciar_inicializacion("u1", emitir), Err(ErrorApp::Ocupado));
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn unidades_distintas_tienen_agentes_independientes() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        let (emitir, _rx2) = canal();
        p.gestor.iniciar("u2", UsoAgente::Tarea, "conv-2", emitir).unwrap();
        assert_eq!(p.gestor.activo("u1"), Some(UsoAgente::Paso));
        assert_eq!(p.gestor.activo("u2"), Some(UsoAgente::Tarea));
        p.gestor.terminar_todos().await;
        assert_eq!(p.gestor.activo("u1"), None);
        assert_eq!(p.gestor.activo("u2"), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn finalizar_libera_la_unidad_y_termina_el_proceso() {
        let p = preparar("");
        let (emitir, mut rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        p.gestor.finalizar("u1").await;
        assert_eq!(p.gestor.activo("u1"), None);
        let eventos = juntar_hasta(&mut rx, |e| *e == EventoAgente::Terminado).await;
        assert_eq!(eventos, vec![EventoAgente::Terminado]);
        let (emitir, _rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn proceso_que_termina_solo_libera_la_unidad() {
        let herramientas = tempfile::tempdir().unwrap();
        let raiz = tempfile::tempdir().unwrap();
        std::fs::create_dir(raiz.path().join("u1")).unwrap();
        let gestor = GestorAgentes::new(Box::new(ClaudeCode), raiz.path().to_path_buf(), PathBuf::from("/x"));
        gestor.conectar(claude_falso(herramientas.path(), "", "se cayó", 1), None);

        let (emitir, mut rx) = canal();
        gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        juntar_hasta(&mut rx, |e| *e == EventoAgente::Terminado).await;
        assert_eq!(gestor.activo("u1"), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn enviar_sin_agente_activo_devuelve_sin_agente() {
        let p = preparar("");
        assert_eq!(p.gestor.enviar("u1", "hola").await, Err(ErrorApp::SinAgente));
        assert_eq!(p.gestor.detener_respuesta("u1").await, Err(ErrorApp::SinAgente));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn enviar_llega_al_agente_de_la_unidad() {
        let p = preparar("");
        let (emitir, _rx) = canal();
        p.gestor.iniciar("u1", UsoAgente::Paso, "conv-1", emitir).unwrap();
        p.gestor.enviar("u1", "¿Qué es un grafo?").await.unwrap();
        esperar_contenido(&p.herramientas.path().join("stdin.txt"), "grafo").await;
        p.gestor.terminar_todos().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn sin_ejecutable_configurado_devuelve_no_encontrado() {
        let raiz = tempfile::tempdir().unwrap();
        let gestor = GestorAgentes::new(Box::new(ClaudeCode), raiz.path().to_path_buf(), PathBuf::from("/x"));
        let (emitir, _rx) = canal();
        assert_eq!(gestor.iniciar_inicializacion("u1", emitir), Err(ErrorApp::NoEncontrado));
        assert_eq!(gestor.activo("u1"), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn id_de_unidad_que_sale_de_la_raiz_se_rechaza() {
        let p = preparar("");
        for id in ["", ".", "..", "../otra", "a/b", "/abs"] {
            let (emitir, _rx) = canal();
            assert_eq!(
                p.gestor.iniciar(id, UsoAgente::Paso, "c", emitir),
                Err(ErrorApp::UnidadInvalida),
                "{id:?}"
            );
        }
    }
}
