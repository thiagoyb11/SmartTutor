use tauri::Manager;

pub mod agente;
pub mod conexion;
pub mod inicializacion;
pub mod ipc;
pub mod lecturas;
pub mod persistencia;
pub mod study;
pub mod unidades;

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
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            // Raíz de la app: una carpeta por unidad de estudio (RN-13).
            let raiz = app.path().home_dir()?.join("SmartTutor");
            // Skills de SmartTutor empaquetadas como recurso (SPK-11).
            let dir_skills = app.path().resource_dir()?.join("smart-tutor-skills");
            let tipo = agente::TipoAgente::ClaudeCode;
            app.manage(unidades::Unidades::new(raiz.clone()));
            app.manage(inicializacion::Inicializaciones::default());
            app.manage(agente::GestorAgentes::new(agente::adaptador(tipo), raiz, dir_skills));
            // Configuración de la app (HU-01): agente conectado y modelo, sin credenciales.
            let ruta_config = conexion::ruta_config(&app.path().app_config_dir()?);
            app.manage(conexion::Conexiones::new(ruta_config));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, evento| {
            // Cierre ordenado: el agente recibe SIGTERM y alcanza a guardar la conversación.
            if let tauri::RunEvent::Exit = evento {
                let gestor = app.state::<agente::GestorAgentes>();
                tauri::async_runtime::block_on(gestor.terminar_todos());
            }
        });
}
