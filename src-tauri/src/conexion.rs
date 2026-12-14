//! Conexión con el agente desde Configuración (HU-01, CU-03).
//!
//! Guarda en `config.json` (carpeta de configuración de la app) qué agente
//! está conectado, la ruta de su ejecutable y el modelo elegido. Nunca guarda
//! credenciales: la sesión es la del propio agente.
//!
//! En el primer arranque (no hay `config.json`) se busca Claude Code y, si
//! tiene la sesión iniciada, se conecta solo. Después, la conexión cambia
//! solo desde Configuración.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::Mutex;

use crate::agente::{self, GestorAgentes, InfoAgente, TipoAgente};
use crate::ipc::ErrorApp;
use crate::persistencia::{self, Carga};

/// Lo que se guarda en `config.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfigApp {
    pub agente: Option<AgenteGuardado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgenteGuardado {
    pub tipo: TipoAgente,
    pub ejecutable: PathBuf,
    /// `None`: el modelo predeterminado del agente.
    pub modelo: Option<String>,
}

/// Estado de los agentes que ve el frontend.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EstadoAgentes {
    /// Agentes soportados, para la lista de Configuración.
    pub disponibles: Vec<InfoAgente>,
    /// Agente conectado y listo para usar.
    pub conectado: Option<AgenteConectado>,
    /// Agente guardado que no pasó la verificación al arrancar (por ejemplo,
    /// se cerró la sesión). Sigue guardado: "Reintentar" vuelve a conectarlo.
    pub problema: Option<ProblemaAgente>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct AgenteConectado {
    pub tipo: TipoAgente,
    pub modelo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ProblemaAgente {
    pub tipo: TipoAgente,
    pub error: ErrorApp,
}

/// Estado de Tauri: la configuración y el resultado de la última verificación.
pub struct Conexiones {
    ruta: PathBuf,
    estado: Mutex<Interno>,
}

#[derive(Default)]
struct Interno {
    config: ConfigApp,
    /// El agente guardado pasó la verificación.
    verificado: bool,
    problema: Option<ProblemaAgente>,
}

impl Conexiones {
    /// `ruta`: el archivo `config.json`.
    pub fn new(ruta: PathBuf) -> Self {
        Self { ruta, estado: Mutex::new(Interno::default()) }
    }

    /// Carga la configuración y verifica el agente guardado. En el primer
    /// arranque intenta conectar Claude Code solo.
    pub async fn preparar(&self, gestor: &GestorAgentes) -> Result<EstadoAgentes, ErrorApp> {
        let mut interno = self.estado.lock().await;
        let primer_arranque = match persistencia::cargar_archivo::<ConfigApp>(&self.ruta)? {
            Carga::Encontrado(config) => {
                interno.config = config;
                false
            }
            // Configuración corrupta: se conserva aparte y se empieza de cero.
            Carga::NoExiste | Carga::Corrupto { .. } => true,
        };

        interno.verificado = false;
        interno.problema = None;
        gestor.desconectar();

        if primer_arranque {
            let tipo = TipoAgente::ClaudeCode;
            let adaptador = agente::adaptador(tipo);
            if let Some(ejecutable) = adaptador.detectar().await {
                if adaptador.verificar(&ejecutable).await.is_ok() {
                    interno.config.agente =
                        Some(AgenteGuardado { tipo, ejecutable, modelo: None });
                    interno.verificado = true;
                }
            }
            // Se guarda aunque no se haya conectado: el próximo arranque ya no es el primero.
            persistencia::guardar_archivo(&self.ruta, &interno.config)?;
        } else if let Some(guardado) = interno.config.agente.clone() {
            match agente::adaptador(guardado.tipo).verificar(&guardado.ejecutable).await {
                Ok(()) => interno.verificado = true,
                Err(error) => interno.problema = Some(ProblemaAgente { tipo: guardado.tipo, error }),
            }
        }

        aplicar(&interno, gestor);
        Ok(estado(&interno))
    }

    /// Conecta el agente `tipo`. Con `ruta`, usa ese ejecutable (CU-03 p.2.2);
    /// sin ella, lo busca.
    pub async fn conectar(
        &self,
        gestor: &GestorAgentes,
        tipo: TipoAgente,
        ruta: Option<PathBuf>,
    ) -> Result<EstadoAgentes, ErrorApp> {
        let adaptador = agente::adaptador(tipo);
        let ejecutable = match ruta {
            Some(r) => r,
            None => adaptador.detectar().await.ok_or(ErrorApp::NoEncontrado)?,
        };
        adaptador.verificar(&ejecutable).await?;

        let mut interno = self.estado.lock().await;
        // Reconectar el mismo agente conserva el modelo elegido.
        let modelo = interno
            .config
            .agente
            .as_ref()
            .filter(|a| a.tipo == tipo)
            .and_then(|a| a.modelo.clone());
        let mut config = interno.config.clone();
        config.agente = Some(AgenteGuardado { tipo, ejecutable, modelo });
        persistencia::guardar_archivo(&self.ruta, &config)?;
        interno.config = config;
        interno.verificado = true;
        interno.problema = None;
        aplicar(&interno, gestor);
        Ok(estado(&interno))
    }

    /// Desconecta el agente. No cierra la sesión del agente: solo la app deja de usarlo.
    pub async fn desconectar(&self, gestor: &GestorAgentes) -> Result<EstadoAgentes, ErrorApp> {
        let mut interno = self.estado.lock().await;
        let mut config = interno.config.clone();
        config.agente = None;
        persistencia::guardar_archivo(&self.ruta, &config)?;
        interno.config = config;
        interno.verificado = false;
        interno.problema = None;
        aplicar(&interno, gestor);
        Ok(estado(&interno))
    }

    /// Elige el modelo del agente conectado (`None`: el predeterminado).
    pub async fn elegir_modelo(
        &self,
        gestor: &GestorAgentes,
        modelo: Option<String>,
    ) -> Result<EstadoAgentes, ErrorApp> {
        let mut interno = self.estado.lock().await;
        let mut config = interno.config.clone();
        let guardado = config.agente.as_mut().ok_or(ErrorApp::SinAgente)?;
        if let Some(id) = &modelo {
            let info = agente::adaptador(guardado.tipo).info();
            if !info.modelos.iter().any(|m| &m.id == id) {
                return Err(ErrorApp::ModeloInvalido);
            }
        }
        guardado.modelo = modelo;
        persistencia::guardar_archivo(&self.ruta, &config)?;
        interno.config = config;
        aplicar(&interno, gestor);
        Ok(estado(&interno))
    }
}

// Commands (HU-01). Todos devuelven el estado completo, así la UI se redibuja con una sola fuente.

/// Pantalla de carga: carga la configuración y verifica el agente.
#[tauri::command]
pub async fn preparar_entorno(
    conexiones: tauri::State<'_, Conexiones>,
    gestor: tauri::State<'_, GestorAgentes>,
) -> Result<EstadoAgentes, ErrorApp> {
    conexiones.preparar(&gestor).await
}

/// Botón "Conectar" (o "Reintentar"). `ruta`: el ejecutable que eligió el Estudiante.
#[tauri::command]
pub async fn conectar_agente(
    conexiones: tauri::State<'_, Conexiones>,
    gestor: tauri::State<'_, GestorAgentes>,
    tipo: TipoAgente,
    ruta: Option<String>,
) -> Result<EstadoAgentes, ErrorApp> {
    conexiones.conectar(&gestor, tipo, ruta.map(PathBuf::from)).await
}

/// Botón "Desconectar".
#[tauri::command]
pub async fn desconectar_agente(
    conexiones: tauri::State<'_, Conexiones>,
    gestor: tauri::State<'_, GestorAgentes>,
) -> Result<EstadoAgentes, ErrorApp> {
    conexiones.desconectar(&gestor).await
}

/// Selector de modelo. `modelo`: `null` para el predeterminado del agente.
#[tauri::command]
pub async fn elegir_modelo(
    conexiones: tauri::State<'_, Conexiones>,
    gestor: tauri::State<'_, GestorAgentes>,
    modelo: Option<String>,
) -> Result<EstadoAgentes, ErrorApp> {
    conexiones.elegir_modelo(&gestor, modelo).await
}

/// Pasa la conexión verificada al gestor de agentes.
fn aplicar(interno: &Interno, gestor: &GestorAgentes) {
    match (&interno.config.agente, interno.verificado) {
        (Some(a), true) => gestor.conectar(a.ejecutable.clone(), a.modelo.clone()),
        _ => gestor.desconectar(),
    }
}

fn estado(interno: &Interno) -> EstadoAgentes {
    EstadoAgentes {
        disponibles: TipoAgente::TODOS.iter().map(|t| agente::adaptador(*t).info()).collect(),
        conectado: interno
            .config
            .agente
            .as_ref()
            .filter(|_| interno.verificado)
            .map(|a| AgenteConectado { tipo: a.tipo, modelo: a.modelo.clone() }),
        problema: interno.problema.clone(),
    }
}

/// Ruta de `config.json` dentro de la carpeta de configuración de la app.
pub fn ruta_config(dir_config: &Path) -> PathBuf {
    dir_config.join("config.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gestor() -> GestorAgentes {
        GestorAgentes::new(
            agente::adaptador(TipoAgente::ClaudeCode),
            PathBuf::from("/raiz"),
            PathBuf::from("/skills"),
        )
    }

    fn guardar(dir: &Path, config: &ConfigApp) -> PathBuf {
        let ruta = ruta_config(dir);
        persistencia::guardar_archivo(&ruta, config).unwrap();
        ruta
    }

    fn agente_falso(dir: &Path, sesion_iniciada: bool) -> PathBuf {
        let salida = format!(r#"{{"loggedIn":{sesion_iniciada}}}"#);
        crate::agente::claude_falso_para_tests(dir, &salida)
    }

    #[tokio::test]
    async fn agente_guardado_con_sesion_queda_conectado() {
        let dir = tempfile::tempdir().unwrap();
        let ejecutable = agente_falso(dir.path(), true);
        let config = ConfigApp {
            agente: Some(AgenteGuardado {
                tipo: TipoAgente::ClaudeCode,
                ejecutable,
                modelo: Some("sonnet".into()),
            }),
        };
        let conexiones = Conexiones::new(guardar(dir.path(), &config));
        let estado = conexiones.preparar(&gestor()).await.unwrap();
        assert_eq!(
            estado.conectado,
            Some(AgenteConectado { tipo: TipoAgente::ClaudeCode, modelo: Some("sonnet".into()) })
        );
        assert_eq!(estado.problema, None);
        assert_eq!(estado.disponibles.len(), 1);
    }

    #[tokio::test]
    async fn agente_guardado_sin_sesion_informa_el_problema_y_se_conserva() {
        let dir = tempfile::tempdir().unwrap();
        let ejecutable = agente_falso(dir.path(), false);
        let guardado = AgenteGuardado { tipo: TipoAgente::ClaudeCode, ejecutable, modelo: None };
        let ruta = guardar(dir.path(), &ConfigApp { agente: Some(guardado.clone()) });
        let estado = Conexiones::new(ruta.clone()).preparar(&gestor()).await.unwrap();
        assert_eq!(estado.conectado, None);
        assert_eq!(
            estado.problema,
            Some(ProblemaAgente { tipo: TipoAgente::ClaudeCode, error: ErrorApp::SinSesion })
        );
        assert_eq!(
            persistencia::cargar_archivo::<ConfigApp>(&ruta).unwrap(),
            Carga::Encontrado(ConfigApp { agente: Some(guardado) })
        );
    }

    #[tokio::test]
    async fn conectar_con_ruta_desconectar_y_elegir_modelo() {
        let dir = tempfile::tempdir().unwrap();
        let ejecutable = agente_falso(dir.path(), true);
        let ruta = guardar(dir.path(), &ConfigApp::default());
        let conexiones = Conexiones::new(ruta.clone());
        let g = gestor();
        conexiones.preparar(&g).await.unwrap();

        let estado = conexiones
            .conectar(&g, TipoAgente::ClaudeCode, Some(ejecutable.clone()))
            .await
            .unwrap();
        assert!(estado.conectado.is_some());

        let estado = conexiones.elegir_modelo(&g, Some("opus".into())).await.unwrap();
        assert_eq!(estado.conectado.unwrap().modelo, Some("opus".into()));
        assert_eq!(
            conexiones.elegir_modelo(&g, Some("gpt".into())).await,
            Err(ErrorApp::ModeloInvalido)
        );

        let estado = conexiones.desconectar(&g).await.unwrap();
        assert_eq!(estado.conectado, None);
        assert_eq!(
            persistencia::cargar_archivo::<ConfigApp>(&ruta).unwrap(),
            Carga::Encontrado(ConfigApp::default())
        );
    }

    #[tokio::test]
    async fn conectar_sin_sesion_no_cambia_la_configuracion() {
        let dir = tempfile::tempdir().unwrap();
        let ejecutable = agente_falso(dir.path(), false);
        let ruta = guardar(dir.path(), &ConfigApp::default());
        let conexiones = Conexiones::new(ruta.clone());
        let g = gestor();
        conexiones.preparar(&g).await.unwrap();
        assert_eq!(
            conexiones.conectar(&g, TipoAgente::ClaudeCode, Some(ejecutable)).await,
            Err(ErrorApp::SinSesion)
        );
        assert_eq!(
            persistencia::cargar_archivo::<ConfigApp>(&ruta).unwrap(),
            Carga::Encontrado(ConfigApp::default())
        );
    }

    #[tokio::test]
    async fn conectar_con_ruta_inexistente_devuelve_no_encontrado() {
        let dir = tempfile::tempdir().unwrap();
        let conexiones = Conexiones::new(guardar(dir.path(), &ConfigApp::default()));
        let g = gestor();
        assert_eq!(
            conexiones
                .conectar(&g, TipoAgente::ClaudeCode, Some(PathBuf::from("/no/existe/claude")))
                .await,
            Err(ErrorApp::NoEncontrado)
        );
    }
}
