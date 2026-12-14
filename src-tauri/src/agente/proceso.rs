//! Base reutilizable para agentes que hablan por stdin/stdout con una línea
//! por mensaje (Claude Code con stream-json; Codex `app-server`, por ejemplo).
//!
//! Se ocupa de lo que no depende del agente: lanzar el ejecutable en su propio
//! grupo de procesos, leer stdout línea por línea, juntar stderr, detectar que
//! el proceso terminó con error y terminarlo sin dejar subprocesos huérfanos.
//! Qué significa cada línea lo decide el adaptador con la función `traducir`.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{Mutex, oneshot};

use super::{Emisor, EventoAgente};
use crate::ipc::ErrorApp;

/// Cuánto se espera a que el agente termine con SIGTERM antes de forzarlo.
const ESPERA_TERMINAR: Duration = Duration::from_secs(3);
/// Cuánto se espera el resto de stderr después de que el proceso terminó.
const ESPERA_STDERR: Duration = Duration::from_secs(1);

/// Un proceso vivo que habla por líneas.
///
/// Al soltarlo (drop) el proceso se termina.
pub struct ProcesoLineas {
    stdin: Mutex<ChildStdin>,
    terminar: Mutex<Option<oneshot::Sender<()>>>,
}

impl ProcesoLineas {
    /// Lanza `ejecutable` con `args` en `dir`. Cada línea de stdout pasa por
    /// `traducir` y los eventos resultantes van a `emitir`. Al final siempre se
    /// emite `Terminado`, precedido de `Error` si el proceso falló sin avisar.
    pub fn lanzar(
        ejecutable: &Path,
        args: &[String],
        dir: &Path,
        mut traducir: impl FnMut(&str) -> Vec<EventoAgente> + Send + 'static,
        emitir: Emisor,
    ) -> Result<Self, ErrorApp> {
        let mut comando = Command::new(ejecutable);
        comando
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        // Grupo de procesos propio: al terminar se terminan también los
        // subprocesos del agente (servidores MCP, hooks).
        #[cfg(unix)]
        comando.process_group(0);

        let mut hijo = comando.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => ErrorApp::NoEncontrado,
            _ => ErrorApp::from(e),
        })?;

        let stdin = hijo.stdin.take().expect("stdin configurado como pipe");
        let stdout = hijo.stdout.take().expect("stdout configurado como pipe");
        let mut stderr = hijo.stderr.take().expect("stderr configurado como pipe");
        let (enviar_fin, mut recibir_fin) = oneshot::channel::<()>();

        let leer_stderr = tokio::spawn(async move {
            let mut texto = String::new();
            let _ = stderr.read_to_string(&mut texto).await;
            texto
        });

        tokio::spawn(async move {
            let mut lineas = BufReader::new(stdout).lines();
            let mut hubo_error = false;
            let mut terminado_a_pedido = false;
            loop {
                tokio::select! {
                    linea = lineas.next_line() => match linea {
                        Ok(Some(linea)) => {
                            for evento in traducir(&linea) {
                                hubo_error |= matches!(evento, EventoAgente::Error(_));
                                emitir(evento);
                            }
                        }
                        _ => break,
                    },
                    // Pedido de terminar, o el ProcesoLineas se soltó.
                    _ = &mut recibir_fin => {
                        terminado_a_pedido = true;
                        terminar_grupo(&mut hijo).await;
                        break;
                    }
                }
            }

            let estado = hijo.wait().await;
            // Si un subproceso huérfano mantiene abierto stderr, no se espera para siempre.
            let stderr = tokio::time::timeout(ESPERA_STDERR, leer_stderr)
                .await
                .ok()
                .and_then(Result::ok)
                .unwrap_or_default();
            let fallo = estado.as_ref().map(|s| !s.success()).unwrap_or(true);
            if fallo && !hubo_error && !terminado_a_pedido {
                let mensaje = match stderr.trim() {
                    "" => "el agente terminó con error".to_string(),
                    texto => texto.to_string(),
                };
                emitir(EventoAgente::Error(ErrorApp::Agente { mensaje }));
            }
            emitir(EventoAgente::Terminado);
        });

        Ok(Self {
            stdin: Mutex::new(stdin),
            terminar: Mutex::new(Some(enviar_fin)),
        })
    }

    /// Escribe una línea en stdin (agrega el salto de línea).
    pub async fn escribir_linea(&self, linea: &str) -> Result<(), ErrorApp> {
        let mut stdin = self.stdin.lock().await;
        stdin.write_all(linea.as_bytes()).await?;
        stdin.write_all(b"\n").await?;
        stdin.flush().await?;
        Ok(())
    }

    /// Termina el proceso y sus subprocesos.
    pub async fn terminar(&self) {
        if let Some(fin) = self.terminar.lock().await.take() {
            let _ = fin.send(());
        }
    }
}

/// Termina el grupo de procesos: SIGTERM para que el agente guarde la
/// conversación y, si no termina a tiempo, SIGKILL.
async fn terminar_grupo(hijo: &mut Child) {
    #[cfg(unix)]
    if let Some(pid) = hijo.id() {
        let grupo = pid as libc::pid_t;
        // SAFETY: killpg solo envía una señal al grupo que creó este proceso.
        unsafe { libc::killpg(grupo, libc::SIGTERM) };
        if tokio::time::timeout(ESPERA_TERMINAR, hijo.wait()).await.is_err() {
            unsafe { libc::killpg(grupo, libc::SIGKILL) };
        }
        return;
    }
    let _ = hijo.kill().await;
}
