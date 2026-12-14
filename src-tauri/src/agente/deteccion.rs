//! Búsqueda del ejecutable de un agente (HU-01, CU-03 p.2).
//!
//! Una app abierta desde el Finder no hereda el `PATH` de la terminal, así que
//! primero se le pregunta a la shell de login del usuario dónde está el
//! comando y después se prueban las rutas de instalación conocidas.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

/// Tiempo máximo para que la shell de login responda (puede cargar un perfil lento).
const ESPERA_SHELL: Duration = Duration::from_secs(5);

/// Busca `comando`: primero con la shell de login y después en `conocidas`
/// (rutas absolutas o relativas a la carpeta personal).
pub async fn buscar_ejecutable(comando: &str, conocidas: &[&str]) -> Option<PathBuf> {
    if let Some(ruta) = buscar_con_shell(comando).await {
        return Some(ruta);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    conocidas
        .iter()
        .filter_map(|r| match r.strip_prefix("~/") {
            Some(resto) => home.as_ref().map(|h| h.join(resto)),
            None => Some(PathBuf::from(r)),
        })
        .find(|r| es_ejecutable(r))
}

async fn buscar_con_shell(comando: &str) -> Option<PathBuf> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let salida = tokio::time::timeout(
        ESPERA_SHELL,
        Command::new(shell)
            .args(["-lc", &format!("command -v {comando}")])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    // El perfil puede imprimir otras cosas: vale la última línea que sea un ejecutable.
    String::from_utf8_lossy(&salida.stdout)
        .lines()
        .rev()
        .map(|l| PathBuf::from(l.trim()))
        .find(|r| r.is_absolute() && es_ejecutable(r))
}

/// La ruta existe, es un archivo y tiene permiso de ejecución.
pub fn es_ejecutable(ruta: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(ruta)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn crear(ruta: &Path, modo: u32) {
        std::fs::write(ruta, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(modo)).unwrap();
    }

    #[tokio::test]
    async fn encuentra_en_una_ruta_conocida() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("agente-de-prueba-inexistente");
        crear(&ruta, 0o755);
        let conocida = ruta.to_string_lossy().into_owned();
        assert_eq!(
            buscar_ejecutable("agente-de-prueba-inexistente", &[&conocida]).await,
            Some(ruta)
        );
    }

    #[tokio::test]
    async fn ignora_archivos_sin_permiso_de_ejecucion() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("agente-de-prueba-inexistente");
        crear(&ruta, 0o644);
        let conocida = ruta.to_string_lossy().into_owned();
        assert_eq!(buscar_ejecutable("agente-de-prueba-inexistente", &[&conocida]).await, None);
    }

    #[tokio::test]
    async fn encuentra_comandos_del_path_de_la_shell() {
        assert!(buscar_ejecutable("sh", &[]).await.is_some());
    }
}
