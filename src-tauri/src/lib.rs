pub mod agente;
pub mod ipc;
pub mod persistencia;

#[derive(serde::Serialize, specta::Type)]
pub struct Pong {
    message: String,
    backend_version: &'static str,
}

/// Command de prueba: verifica el camino front -> IPC -> Rust -> front.
#[tauri::command]
fn ping(from: String) -> Pong {
    Pong {
        message: format!("pong para {from}"),
        backend_version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = ipc::builder();

    #[cfg(debug_assertions)]
    ipc::exportar_bindings(&builder);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
