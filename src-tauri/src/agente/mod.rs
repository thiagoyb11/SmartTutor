//! Integración con el agente (TEC-01), con el patrón Adapter.
//!
//! El resto del backend solo conoce los traits [`AdaptadorAgente`] y
//! [`Agente`] y los tipos comunes de este módulo. Cada agente (Claude Code
//! hoy; agy, Codex, opencode después) tiene su adaptador, que traduce esa
//! interfaz a la forma de hablar de su CLI: flags, protocolo, cómo carga las
//! skills y cómo se interrumpe una respuesta.
//!
//! - `proceso`: base reutilizable para los agentes que hablan por stdin/stdout
//!   con una línea por mensaje.
//! - `claude_code`: adaptador de Claude Code (`claude -p` con stream-json).
//!
//! La política de procesos (uno por paso de estudio, uno por tarea fuera de un
//! paso; RN-03) vive en otro módulo y usa solo esta interfaz.

mod claude_code;
mod gestor;
mod proceso;
#[cfg(test)]
mod prueba;

use std::path::PathBuf;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ipc::ErrorApp;

pub use claude_code::ClaudeCode;
pub use gestor::{GestorAgentes, UsoAgente};

/// Agentes soportados. Sumar uno es agregar una variante y su adaptador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum TipoAgente {
    ClaudeCode,
}

/// Devuelve el adaptador del agente elegido.
pub fn adaptador(tipo: TipoAgente) -> Box<dyn AdaptadorAgente> {
    match tipo {
        TipoAgente::ClaudeCode => Box::new(ClaudeCode),
    }
}

/// Recibe los eventos del agente (en la app, los reenvía por un `Channel`).
pub type Emisor = Box<dyn Fn(EventoAgente) + Send + Sync + 'static>;

/// Crea sesiones de un agente concreto.
pub trait AdaptadorAgente: Send + Sync {
    /// Lanza el agente. `emitir` recibe cada evento, desde una tarea de tokio.
    fn lanzar(&self, config: &ConfigLanzamiento, emitir: Emisor)
    -> Result<Box<dyn Agente>, ErrorApp>;
}

/// Un agente en ejecución, con una conversación.
///
/// Al soltarlo (drop) el agente se termina.
#[async_trait]
pub trait Agente: Send + Sync {
    /// Manda un mensaje del Estudiante (o de la app) al agente.
    async fn enviar(&self, texto: &str) -> Result<(), ErrorApp>;
    /// Interrumpe la respuesta en curso sin terminar el agente (CU-14 p.5 alt.).
    /// El emisor recibe `Detenido`.
    async fn detener_respuesta(&self) -> Result<(), ErrorApp>;
    /// Termina el agente. El emisor recibe `Terminado`.
    async fn terminar(&self);
}

/// Conversación con la que arranca el agente.
#[derive(Debug, Clone)]
pub enum Sesion {
    /// Conversación nueva con el ID que eligió la app.
    Nueva(String),
    /// Conversación existente de la unidad de estudio.
    Retomar(String),
}

/// Todo lo necesario para lanzar un agente.
#[derive(Debug, Clone)]
pub struct ConfigLanzamiento {
    /// Ruta del ejecutable del agente (la detecta HU-01).
    pub ejecutable: PathBuf,
    /// Carpeta de la unidad de estudio: es el directorio de trabajo del agente.
    pub dir_unidad: PathBuf,
    /// Carpeta de las skills de SmartTutor; cada adaptador las carga a su manera
    /// (en Claude Code, el plugin `smart-tutor-skills`, SPK-11).
    pub dir_skills: PathBuf,
    pub sesion: Sesion,
}

/// Lo que el backend reenvía al frontend mientras el agente trabaja.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(tag = "tipo", content = "datos")]
pub enum EventoAgente {
    /// El agente arrancó con esta conversación.
    Inicio { id_sesion: String },
    /// Fragmento de texto de la respuesta, a medida que se genera.
    TextoParcial(String),
    /// Fragmento del razonamiento, a medida que se genera (si el agente lo entrega).
    RazonamientoParcial(String),
    /// Bloque de texto completo de la respuesta.
    Texto(String),
    /// Bloque de razonamiento completo.
    Razonamiento(String),
    /// El agente usa una herramienta (solo el nombre: la UI no muestra acciones).
    Herramienta { nombre: String },
    /// Terminó la respuesta al último mensaje.
    Resultado { texto: String },
    /// La respuesta se detuvo a pedido del Estudiante; el agente sigue vivo.
    Detenido,
    /// La respuesta o el agente fallaron.
    Error(ErrorApp),
    /// El agente terminó.
    Terminado,
}
