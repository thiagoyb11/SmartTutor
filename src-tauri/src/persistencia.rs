//! Persistencia del estado de la sesión de una unidad de estudio (TEC-05) y,
//! con el mismo mecanismo, de la configuración de la app (HU-01).
//!
//! El módulo es genérico: guarda y carga cualquier valor serializable sin
//! conocer los estados de la máquina. La máquina de estados (TEC-06) decide
//! qué se guarda y cuándo (al final de cada estado, RN-04).
//!
//! El original nunca se modifica en el lugar: se escribe una copia, se fuerza
//! a disco y la copia reemplaza al original con un rename atómico. Si la app
//! se cae en cualquier punto, `estado.json` tiene el contenido viejo entero o
//! el nuevo entero.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Versión del formato del archivo. Se incrementa cuando cambia la estructura.
pub const VERSION_FORMATO: u32 = 1;

const CARPETA_APP: &str = ".smarttutor";
const ARCHIVO: &str = "estado.json";

/// Resultado de cargar el estado de una unidad de estudio.
#[derive(Debug, PartialEq)]
pub enum Carga<T> {
    /// Había un estado válido.
    Encontrado(T),
    /// No hay estado guardado: la sesión empieza en INICIO.
    NoExiste,
    /// El archivo no se pudo interpretar (o es de una versión desconocida).
    /// Se conservó con otro nombre y la sesión empieza en INICIO.
    Corrupto { conservado_en: PathBuf },
}

#[derive(Serialize)]
struct SobreEscritura<'a, T> {
    version: u32,
    datos: &'a T,
}

#[derive(Deserialize)]
struct SobreLectura<T> {
    version: u32,
    datos: T,
}

/// Guarda `valor` como estado de la unidad de estudio en `dir_unidad`.
pub fn guardar<T: Serialize>(dir_unidad: &Path, valor: &T) -> io::Result<()> {
    guardar_archivo(&ruta_estado(dir_unidad), valor)
}

/// Carga el estado de la unidad de estudio en `dir_unidad`.
pub fn cargar<T: DeserializeOwned>(dir_unidad: &Path) -> io::Result<Carga<T>> {
    cargar_archivo(&ruta_estado(dir_unidad))
}

fn ruta_estado(dir_unidad: &Path) -> PathBuf {
    dir_unidad.join(CARPETA_APP).join(ARCHIVO)
}

/// Guarda `valor` en `ruta` con escritura atómica. Lo usan el estado de cada
/// unidad y la configuración de la app.
pub fn guardar_archivo<T: Serialize>(ruta: &Path, valor: &T) -> io::Result<()> {
    let sobre = SobreEscritura {
        version: VERSION_FORMATO,
        datos: valor,
    };
    let json = serde_json::to_vec_pretty(&sobre).map_err(io::Error::other)?;
    escribir_atomico(ruta, &json)
}

/// Reemplaza el contenido de `ruta` con escritura atómica: copia, fsync y rename.
/// Lo usan [`guardar_archivo`] y los archivos de `study/` (TEC-03).
pub fn escribir_atomico(ruta: &Path, contenido: &[u8]) -> io::Result<()> {
    let carpeta = carpeta_de(ruta)?;
    fs::create_dir_all(carpeta)?;

    let copia = ruta_copia(ruta);
    let mut archivo = File::create(&copia)?;
    archivo.write_all(contenido)?;
    // En macOS, sync_all usa F_FULLFSYNC: los datos llegan al disco, no solo al caché.
    archivo.sync_all()?;
    drop(archivo);

    fs::rename(&copia, ruta)?;
    sincronizar_carpeta(carpeta)
}

/// Carga el archivo `ruta` guardado con [`guardar_archivo`].
///
/// Una copia que haya quedado de un guardado interrumpido se descarta: si
/// existe, el rename no llegó a hacerse y ese guardado no se completó.
pub fn cargar_archivo<T: DeserializeOwned>(ruta: &Path) -> io::Result<Carga<T>> {
    let carpeta = carpeta_de(ruta)?;

    match fs::remove_file(ruta_copia(ruta)) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }

    let bytes = match fs::read(ruta) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Carga::NoExiste),
        Err(e) => return Err(e),
    };

    match serde_json::from_slice::<SobreLectura<T>>(&bytes) {
        Ok(sobre) if sobre.version == VERSION_FORMATO => Ok(Carga::Encontrado(sobre.datos)),
        _ => {
            let mut nombre = ruta.file_name().unwrap_or_default().to_os_string();
            nombre.push(format!(".corrupto-{}", marca_de_tiempo()));
            let conservado_en = carpeta.join(nombre);
            fs::rename(ruta, &conservado_en)?;
            sincronizar_carpeta(carpeta)?;
            Ok(Carga::Corrupto { conservado_en })
        }
    }
}

fn carpeta_de(ruta: &Path) -> io::Result<&Path> {
    ruta.parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "ruta sin carpeta"))
}

fn ruta_copia(ruta: &Path) -> PathBuf {
    let mut nombre = ruta.as_os_str().to_os_string();
    nombre.push(".tmp");
    PathBuf::from(nombre)
}

/// Fuerza a disco la entrada de directorio, para que el rename sobreviva a un corte de luz.
#[cfg(unix)]
fn sincronizar_carpeta(carpeta: &Path) -> io::Result<()> {
    File::open(carpeta)?.sync_all()
}

#[cfg(not(unix))]
fn sincronizar_carpeta(_carpeta: &Path) -> io::Result<()> {
    Ok(())
}

fn marca_de_tiempo() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Prueba {
        estado: String,
        n: u32,
    }

    fn prueba(estado: &str, n: u32) -> Prueba {
        Prueba {
            estado: estado.into(),
            n,
        }
    }

    #[test]
    fn guarda_y_carga_el_mismo_valor() {
        let dir = tempfile::tempdir().unwrap();
        guardar(dir.path(), &prueba("QUIZ", 3)).unwrap();
        assert_eq!(cargar(dir.path()).unwrap(), Carga::Encontrado(prueba("QUIZ", 3)));
    }

    #[test]
    fn sin_archivo_devuelve_no_existe() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(cargar::<Prueba>(dir.path()).unwrap(), Carga::NoExiste);
    }

    #[test]
    fn segundo_guardado_reemplaza_al_primero() {
        let dir = tempfile::tempdir().unwrap();
        guardar(dir.path(), &prueba("LECTURA", 1)).unwrap();
        guardar(dir.path(), &prueba("QUIZ", 2)).unwrap();
        assert_eq!(cargar(dir.path()).unwrap(), Carga::Encontrado(prueba("QUIZ", 2)));
    }

    #[test]
    fn copia_sobrante_se_borra_y_el_original_sigue_intacto() {
        let dir = tempfile::tempdir().unwrap();
        guardar(dir.path(), &prueba("LECTURA", 1)).unwrap();
        // Simula un guardado interrumpido antes del rename.
        let copia = ruta_copia(&ruta_estado(dir.path()));
        fs::write(&copia, b"{\"version\":1,\"datos\":{\"estado\":\"QU").unwrap();

        assert_eq!(cargar(dir.path()).unwrap(), Carga::Encontrado(prueba("LECTURA", 1)));
        assert!(!copia.exists());
    }

    #[test]
    fn json_roto_se_conserva_y_devuelve_corrupto() {
        let dir = tempfile::tempdir().unwrap();
        let carpeta = dir.path().join(CARPETA_APP);
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join(ARCHIVO), b"no es json").unwrap();

        match cargar::<Prueba>(dir.path()).unwrap() {
            Carga::Corrupto { conservado_en } => {
                assert_eq!(fs::read(&conservado_en).unwrap(), b"no es json");
                assert!(!carpeta.join(ARCHIVO).exists());
            }
            otro => panic!("se esperaba Corrupto, llegó {otro:?}"),
        }
    }

    #[test]
    fn version_desconocida_se_trata_como_corrupto() {
        let dir = tempfile::tempdir().unwrap();
        let carpeta = dir.path().join(CARPETA_APP);
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(
            carpeta.join(ARCHIVO),
            b"{\"version\":999,\"datos\":{\"estado\":\"QUIZ\",\"n\":1}}",
        )
        .unwrap();

        assert!(matches!(
            cargar::<Prueba>(dir.path()).unwrap(),
            Carga::Corrupto { .. }
        ));
    }

    #[test]
    fn guarda_y_carga_en_una_ruta_cualquiera() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("config").join("config.json");
        guardar_archivo(&ruta, &prueba("CONFIG", 3)).unwrap();
        assert_eq!(cargar_archivo(&ruta).unwrap(), Carga::Encontrado(prueba("CONFIG", 3)));
        assert!(!ruta_copia(&ruta).exists());
    }
}
