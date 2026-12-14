//! Capa de IPC entre el frontend y el backend (TEC-02).
//!
//! Los tipos se definen una sola vez, en Rust: `tauri-specta` genera
//! `src/api/bindings.ts` con los commands y events registrados acá.
//! - Commands: pedidos del frontend (`collect_commands!`).
//! - Channels: streaming ligado a un pedido (`tauri::ipc::Channel<T>` como argumento).
//! - Events: cambios de estado que no responden a un pedido (`collect_events!`).
//!
//! Los commands que pueden fallar devuelven `Result<T, ErrorApp>`; en TS llegan
//! como `{ status: "ok", data } | { status: "error", error }`.

use serde::Serialize;
use specta::Type;
use tauri_specta::{Builder, ErrorHandlingMode, collect_commands, collect_events};

/// Ruta de los bindings generados, relativa a `src-tauri/`.
const RUTA_BINDINGS: &str = "../src/api/bindings.ts";

/// Error que un command devuelve al frontend.
#[derive(Debug, Clone, PartialEq, thiserror::Error, Serialize, Type)]
#[serde(tag = "tipo", content = "detalle")]
pub enum ErrorApp {
    /// Falla de lectura o escritura de archivos.
    #[error("error de entrada/salida: {0}")]
    Io(String),
    /// No se encontró el ejecutable de Claude Code.
    #[error("no se encontró Claude Code")]
    NoEncontrado,
    /// Claude Code no tiene una sesión iniciada.
    #[error("Claude Code no tiene una sesión iniciada")]
    SinSesion,
    /// El agente devolvió un error o terminó con un código distinto de 0.
    #[error("error del agente: {mensaje}")]
    Agente { mensaje: String },
    /// La unidad de estudio ya tiene un agente activo.
    #[error("la unidad de estudio ya tiene un agente activo")]
    Ocupado,
    /// La unidad de estudio no tiene un agente activo.
    #[error("la unidad de estudio no tiene un agente activo")]
    SinAgente,
    /// El modelo elegido no es uno de los que acepta el agente.
    #[error("modelo inválido para el agente")]
    ModeloInvalido,
    /// El ID de la unidad de estudio no es un nombre de carpeta válido.
    #[error("ID de unidad de estudio inválido")]
    UnidadInvalida,
}

impl From<std::io::Error> for ErrorApp {
    fn from(e: std::io::Error) -> Self {
        ErrorApp::Io(e.to_string())
    }
}

/// Construye el builder con todos los commands y events de la app.
pub fn builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            crate::ping,
            crate::conexion::preparar_entorno,
            crate::conexion::conectar_agente,
            crate::conexion::desconectar_agente,
            crate::conexion::elegir_modelo,
        ])
        .events(collect_events![])
        .typ::<ErrorApp>()
        .typ::<crate::agente::EventoAgente>()
        .error_handling(ErrorHandlingMode::Result)
}

/// Escribe `src/api/bindings.ts`.
pub fn exportar_bindings(builder: &Builder<tauri::Wry>) {
    builder
        .export(
            specta_typescript::Typescript::default().header("// @ts-nocheck\n"),
            RUTA_BINDINGS,
        )
        .expect("no se pudieron exportar los bindings de TypeScript");
}

#[cfg(test)]
mod tests {
    /// Regenera `src/api/bindings.ts` con `cargo test`, sin abrir la app.
    #[test]
    fn exporta_bindings() {
        super::exportar_bindings(&super::builder());
    }
}
