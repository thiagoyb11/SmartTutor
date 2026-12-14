//! Ayudantes compartidos por los tests del agente.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::mpsc;

use super::EventoAgente;

/// Crea un `claude` falso: guarda sus argumentos, su cwd y lo que recibe
/// por stdin, emite `salida` por stdout y `stderr` por stderr, y sale con
/// `codigo` (con 0 espera a que se cierre stdin o lo terminen).
pub fn claude_falso(dir: &Path, salida: &str, stderr: &str, codigo: i32) -> PathBuf {
    fs_escribir(&dir.join("salida.jsonl"), salida);
    fs_escribir(&dir.join("stderr.txt"), stderr);
    let d = dir.display();
    let script = format!(
        "#!/bin/sh\n\
         printf '%s\\n' \"$@\" > '{d}/args.txt'\n\
         pwd > '{d}/cwd.txt'\n\
         cat '{d}/salida.jsonl'\n\
         cat '{d}/stderr.txt' >&2\n\
         if [ {codigo} -ne 0 ]; then exit {codigo}; fi\n\
         cat > '{d}/stdin.txt'\n"
    );
    let ruta = dir.join("claude");
    fs_escribir(&ruta, &script);
    std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
    ruta
}

fn fs_escribir(ruta: &Path, contenido: &str) {
    std::fs::write(ruta, contenido).unwrap();
}

/// Junta eventos hasta `hasta` (incluido) o falla a los 5 s.
pub async fn juntar_hasta(
    eventos: &mut mpsc::UnboundedReceiver<EventoAgente>,
    hasta: impl Fn(&EventoAgente) -> bool,
) -> Vec<EventoAgente> {
    let mut vistos = vec![];
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(e) = eventos.recv().await {
            let fin = hasta(&e);
            vistos.push(e);
            if fin {
                break;
            }
        }
    })
    .await
    .expect("no llegaron los eventos esperados");
    vistos
}

/// Espera a que un archivo del claude falso contenga `texto`.
pub async fn esperar_contenido(ruta: &Path, texto: &str) -> String {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(c) = std::fs::read_to_string(ruta) {
                if c.contains(texto) {
                    return c;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("el archivo no llegó a tener el contenido esperado")
}

