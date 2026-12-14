//! Unidades de estudio (HU-03, HU-04, HU-05; CU-01; RN-13).
//!
//! Cada unidad vive en `~/SmartTutor/<id>/`, con un ID fijo que nunca cambia.
//! El material se copia ahí tal como se soltó y el nombre visible se guarda
//! en `<id>/.smarttutor/unidad.json`: renombrar nunca toca la carpeta ni la
//! conversación del agente.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ipc::ErrorApp;
use crate::persistencia::{self, Carga};

/// Largo máximo del nombre (HU-04).
const LARGO_MAXIMO_NOMBRE: usize = 80;

/// Extensiones de material de estudio que se aceptan (CU-01 p.4).
const EXTENSIONES: &[&str] = &[
    // Documentos
    "pdf", "pptx", "key", "docx", "md", "tex", "txt", "ipynb",
    // Código
    "py", "js", "jsx", "ts", "tsx", "java", "kt", "c", "h", "cpp", "hpp", "cc", "cs", "rs",
    "go", "rb", "php", "swift", "scala", "sql", "r", "m", "hs", "ml", "lua", "pl", "sh", "asm",
    "s", "vhd", "v", "html", "css", "json", "yaml", "yml", "xml", "toml",
];

/// Tipo de unidad: solo descriptivo, no cambia ningún comportamiento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum TipoUnidad {
    Materia,
    Tema,
    UnidadTematica,
    Otro,
}

/// Lo que el Estudiante completa en el formulario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct DatosUnidad {
    pub nombre: String,
    pub tipo: Option<TipoUnidad>,
    /// `AAAA-MM-DD`, desde hoy.
    pub fecha_examen: Option<String>,
}

/// Contenido de `unidad.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metadatos {
    pub nombre: String,
    pub tipo: Option<TipoUnidad>,
    pub fecha_examen: Option<String>,
    /// `AAAA-MM-DD`.
    pub creada: String,
    /// Conversación del agente; la guarda la inicialización (HU-06) si el plan quedó bien.
    pub id_conversacion: Option<String>,
}

/// Una unidad de estudio, como la ve el frontend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct Unidad {
    /// También es el nombre de su carpeta en `~/SmartTutor/`.
    pub id: String,
    pub nombre: String,
    pub tipo: Option<TipoUnidad>,
    pub fecha_examen: Option<String>,
    /// Ya tiene plan de estudio (se inicializó).
    pub tiene_plan: bool,
}

/// Un archivo a copiar: de dónde viene y dónde queda dentro de la unidad.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub struct ArchivoMaterial {
    pub origen: String,
    /// Ruta relativa dentro de la unidad (conserva la estructura de una carpeta soltada).
    pub destino: String,
}

/// Resultado de revisar lo que se soltó.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct RevisionMaterial {
    pub aceptados: Vec<ArchivoMaterial>,
    /// Archivos con un tipo que no es de estudio (CU-01 p.4 alt.).
    pub rechazados: Vec<ArchivoMaterial>,
}

/// Estado de Tauri: la carpeta raíz de las unidades.
pub struct Unidades {
    raiz: PathBuf,
}

impl Unidades {
    pub fn new(raiz: PathBuf) -> Self {
        Self { raiz }
    }

    /// Unidades guardadas, ordenadas por nombre. Las carpetas sin metadatos válidos se ignoran.
    pub fn listar(&self) -> Result<Vec<Unidad>, ErrorApp> {
        let entradas = match fs::read_dir(&self.raiz) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e.into()),
        };
        let mut unidades: Vec<Unidad> = entradas
            .filter_map(Result::ok)
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .filter_map(|e| {
                let id = e.file_name().to_str()?.to_string();
                match persistencia::cargar_archivo::<Metadatos>(&ruta_metadatos(&e.path())) {
                    Ok(Carga::Encontrado(m)) => Some(unidad(id, m)),
                    _ => None,
                }
            })
            .collect();
        unidades.sort_by_key(|u| u.nombre.to_lowercase());
        Ok(unidades)
    }

    /// Carpeta de la unidad. El ID tiene que ser un nombre de carpeta, sin rutas.
    pub fn carpeta(&self, id: &str) -> Result<PathBuf, ErrorApp> {
        let valido = !id.is_empty() && !id.starts_with('.') && !id.contains(['/', '\\']);
        if valido { Ok(self.raiz.join(id)) } else { Err(ErrorApp::UnidadInvalida) }
    }

    /// Metadatos de una unidad guardada.
    pub fn metadatos(&self, id: &str) -> Result<Metadatos, ErrorApp> {
        match persistencia::cargar_archivo::<Metadatos>(&ruta_metadatos(&self.carpeta(id)?))? {
            Carga::Encontrado(m) => Ok(m),
            _ => Err(ErrorApp::UnidadInvalida),
        }
    }

    /// Registra el plan recién generado (HU-06): guarda la conversación y, si
    /// la unidad no tenía fecha de examen, la que quedó en `config.md`.
    pub fn registrar_plan(&self, id: &str, id_conversacion: String, fecha: Option<String>) -> Result<Unidad, ErrorApp> {
        let mut m = self.metadatos(id)?;
        m.id_conversacion = Some(id_conversacion);
        if m.fecha_examen.is_none() {
            m.fecha_examen = fecha;
        }
        persistencia::guardar_archivo(&ruta_metadatos(&self.carpeta(id)?), &m)?;
        Ok(unidad(id.to_string(), m))
    }

    /// Crea la unidad: valida, genera el ID, copia el material y guarda los
    /// metadatos. Si algo falla después de crear la carpeta, la borra.
    pub fn crear(&self, datos: DatosUnidad, archivos: Vec<ArchivoMaterial>) -> Result<Unidad, ErrorApp> {
        let nombre = datos.nombre.trim().to_string();
        self.validar_nombre(&nombre)?;
        if let Some(fecha) = &datos.fecha_examen {
            validar_fecha(fecha)?;
        }
        if archivos.is_empty() {
            return Err(ErrorApp::SinArchivos);
        }
        let rechazados: Vec<String> = archivos
            .iter()
            .filter(|a| !es_material(Path::new(&a.origen)) || !destino_valido(&a.destino))
            .map(|a| a.destino.clone())
            .collect();
        if !rechazados.is_empty() {
            return Err(ErrorApp::ArchivosNoAdmitidos { archivos: rechazados });
        }

        fs::create_dir_all(&self.raiz)?;
        let (id, carpeta) = self.crear_carpeta()?;
        let metadatos = Metadatos {
            nombre,
            tipo: datos.tipo,
            fecha_examen: datos.fecha_examen,
            creada: hoy(),
            id_conversacion: None,
        };
        let resultado = copiar(&archivos, &carpeta)
            .and_then(|()| persistencia::guardar_archivo(&ruta_metadatos(&carpeta), &metadatos));
        match resultado {
            Ok(()) => Ok(unidad(id, metadatos)),
            Err(e) => {
                let _ = fs::remove_dir_all(&carpeta);
                Err(ErrorApp::CopiaFallida { mensaje: e.to_string() })
            }
        }
    }

    /// HU-04: obligatorio, hasta 80 caracteres y sin repetir otra unidad.
    fn validar_nombre(&self, nombre: &str) -> Result<(), ErrorApp> {
        if nombre.is_empty() || nombre.chars().count() > LARGO_MAXIMO_NOMBRE {
            return Err(ErrorApp::NombreInvalido);
        }
        let clave = nombre.to_lowercase();
        if self.listar()?.iter().any(|u| u.nombre.trim().to_lowercase() == clave) {
            return Err(ErrorApp::NombreInvalido);
        }
        Ok(())
    }

    /// Crea la carpeta con un ID nuevo. `create_dir` falla si ya existe, así que
    /// dos unidades nunca comparten carpeta.
    fn crear_carpeta(&self) -> Result<(String, PathBuf), ErrorApp> {
        for _ in 0..10 {
            let id = format!("u-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
            let carpeta = self.raiz.join(&id);
            match fs::create_dir(&carpeta) {
                Ok(()) => return Ok((id, carpeta)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(ErrorApp::CopiaFallida { mensaje: e.to_string() }),
            }
        }
        Err(ErrorApp::CopiaFallida { mensaje: "no se pudo generar un ID libre".into() })
    }
}

/// Separa lo que se soltó en material aceptado y rechazado. Las carpetas se
/// recorren y conservan su estructura; los archivos ocultos y los enlaces se omiten.
pub fn revisar(rutas: &[String]) -> RevisionMaterial {
    let mut revision = RevisionMaterial::default();
    for ruta in rutas {
        let ruta = Path::new(ruta);
        let Some(nombre) = ruta.file_name().and_then(|n| n.to_str()) else { continue };
        recorrer(ruta, nombre.to_string(), &mut revision);
    }
    revision
}

fn recorrer(ruta: &Path, destino: String, revision: &mut RevisionMaterial) {
    let Ok(tipo) = fs::symlink_metadata(ruta).map(|m| m.file_type()) else { return };
    let oculto = ruta.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.'));
    if oculto || tipo.is_symlink() {
        return;
    }
    if tipo.is_dir() {
        let Ok(entradas) = fs::read_dir(ruta) else { return };
        let mut hijos: Vec<_> = entradas.filter_map(Result::ok).collect();
        hijos.sort_by_key(|e| e.file_name());
        for hijo in hijos {
            if let Some(nombre) = hijo.file_name().to_str() {
                recorrer(&hijo.path(), format!("{destino}/{nombre}"), revision);
            }
        }
    } else if tipo.is_file() {
        let archivo = ArchivoMaterial { origen: ruta.to_string_lossy().into_owned(), destino };
        if es_material(ruta) {
            revision.aceptados.push(archivo);
        } else {
            revision.rechazados.push(archivo);
        }
    }
}

fn es_material(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONES.contains(&e.to_lowercase().as_str()))
}

/// El destino es una ruta relativa que no sale de la unidad ni pisa `.smarttutor`.
fn destino_valido(destino: &str) -> bool {
    let ruta = Path::new(destino);
    let mut componentes = ruta.components().peekable();
    componentes.peek().is_some()
        && ruta.components().all(|c| matches!(c, Component::Normal(_)))
        && ruta.components().next() != Some(Component::Normal(".smarttutor".as_ref()))
}

fn copiar(archivos: &[ArchivoMaterial], carpeta: &Path) -> io::Result<()> {
    let mut usados = HashSet::new();
    for archivo in archivos {
        let destino = destino_libre(carpeta.join(&archivo.destino), &mut usados);
        if let Some(padre) = destino.parent() {
            fs::create_dir_all(padre)?;
        }
        fs::copy(&archivo.origen, &destino)?;
    }
    Ok(())
}

/// Si dos archivos sueltos tienen el mismo nombre, el segundo queda como `nombre (2).ext`.
fn destino_libre(destino: PathBuf, usados: &mut HashSet<PathBuf>) -> PathBuf {
    let mut candidato = destino.clone();
    let mut n = 2;
    while !usados.insert(candidato.clone()) {
        let base = destino.file_stem().and_then(|s| s.to_str()).unwrap_or("archivo");
        let nombre = match destino.extension().and_then(|e| e.to_str()) {
            Some(ext) => format!("{base} ({n}).{ext}"),
            None => format!("{base} ({n})"),
        };
        candidato = destino.with_file_name(nombre);
        n += 1;
    }
    candidato
}

fn ruta_metadatos(carpeta: &Path) -> PathBuf {
    carpeta.join(".smarttutor").join("unidad.json")
}

fn unidad(id: String, m: Metadatos) -> Unidad {
    Unidad {
        id,
        nombre: m.nombre,
        tipo: m.tipo,
        fecha_examen: m.fecha_examen,
        tiene_plan: m.id_conversacion.is_some(),
    }
}

/// `AAAA-MM-DD` válida y desde hoy.
fn validar_fecha(fecha: &str) -> Result<(), ErrorApp> {
    let partes: Vec<u32> = fecha.split('-').filter_map(|p| p.parse().ok()).collect();
    let valida = fecha.len() == 10
        && matches!(partes.as_slice(), [a, m, d] if *a >= 1970 && (1..=12).contains(m) && (1..=dias_del_mes(*a, *m)).contains(d));
    // Comparar como texto funciona porque el formato es fijo.
    if !valida || fecha < hoy().as_str() {
        return Err(ErrorApp::FechaInvalida);
    }
    Ok(())
}

fn dias_del_mes(anio: u32, mes: u32) -> u32 {
    match mes {
        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Fecha local de hoy en `AAAA-MM-DD`.
fn hoy() -> String {
    let segundos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let local = segundos + desfase_local();
    let (a, m, d) = fecha_civil(local.div_euclid(86_400));
    format!("{a:04}-{m:02}-{d:02}")
}

/// Desfase de la zona horaria local, en segundos.
fn desfase_local() -> i64 {
    let ahora = unsafe { libc::time(std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&ahora, &mut tm) };
    tm.tm_gmtoff
}

/// Días desde 1970-01-01 a fecha civil (algoritmo de Howard Hinnant).
fn fecha_civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

// Commands (HU-03, HU-05).

/// Unidades de estudio guardadas, para el Sidebar.
#[tauri::command]
pub fn listar_unidades(unidades: tauri::State<'_, Unidades>) -> Result<Vec<Unidad>, ErrorApp> {
    unidades.listar()
}

/// Revisa los archivos soltados o elegidos: aceptados y rechazados.
#[tauri::command]
pub async fn revisar_material(rutas: Vec<String>) -> RevisionMaterial {
    tauri::async_runtime::spawn_blocking(move || revisar(&rutas)).await.unwrap_or_default()
}

/// "Cargar material": crea la unidad con el material aceptado.
#[tauri::command]
pub async fn crear_unidad(
    unidades: tauri::State<'_, Unidades>,
    datos: DatosUnidad,
    archivos: Vec<ArchivoMaterial>,
) -> Result<Unidad, ErrorApp> {
    let raiz = unidades.raiz.clone();
    tauri::async_runtime::spawn_blocking(move || Unidades::new(raiz).crear(datos, archivos))
        .await
        .map_err(|e| ErrorApp::CopiaFallida { mensaje: e.to_string() })?
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Prueba {
        _dir: tempfile::TempDir,
        origen: PathBuf,
        unidades: Unidades,
    }

    fn preparar() -> Prueba {
        let dir = tempfile::tempdir().unwrap();
        let origen = dir.path().join("descargas");
        fs::create_dir_all(origen.join("tp/src")).unwrap();
        fs::write(origen.join("apunte.pdf"), b"pdf").unwrap();
        fs::write(origen.join("foto.jpg"), b"jpg").unwrap();
        fs::write(origen.join("tp/consigna.md"), b"md").unwrap();
        fs::write(origen.join("tp/src/main.rs"), b"fn main() {}").unwrap();
        fs::write(origen.join("tp/.DS_Store"), b"x").unwrap();
        fs::write(origen.join("tp/datos.bin"), b"x").unwrap();
        let unidades = Unidades::new(dir.path().join("SmartTutor"));
        Prueba { _dir: dir, origen, unidades }
    }

    fn datos(nombre: &str) -> DatosUnidad {
        DatosUnidad { nombre: nombre.into(), tipo: Some(TipoUnidad::Materia), fecha_examen: None }
    }

    fn r(p: &Prueba, nombre: &str) -> String {
        p.origen.join(nombre).to_string_lossy().into_owned()
    }

    #[test]
    fn revisar_separa_por_tipo_recorre_carpetas_y_omite_ocultos() {
        let p = preparar();
        let rev = revisar(&[r(&p, "apunte.pdf"), r(&p, "foto.jpg"), r(&p, "tp")]);
        let destinos = |v: &[ArchivoMaterial]| v.iter().map(|a| a.destino.clone()).collect::<Vec<_>>();
        assert_eq!(destinos(&rev.aceptados), ["apunte.pdf", "tp/consigna.md", "tp/src/main.rs"]);
        assert_eq!(destinos(&rev.rechazados), ["foto.jpg", "tp/datos.bin"]);
    }

    #[test]
    fn crear_copia_el_material_guarda_metadatos_y_aparece_en_la_lista() {
        let p = preparar();
        let rev = revisar(&[r(&p, "apunte.pdf"), r(&p, "tp")]);
        let u = p.unidades.crear(datos("  Sistemas Operativos "), rev.aceptados).unwrap();

        assert!(u.id.starts_with("u-") && u.id.len() == 10);
        assert_eq!(u.nombre, "Sistemas Operativos");
        assert!(!u.tiene_plan);
        let carpeta = p.unidades.raiz.join(&u.id);
        assert_eq!(fs::read(carpeta.join("tp/src/main.rs")).unwrap(), b"fn main() {}");
        assert!(carpeta.join("apunte.pdf").exists());
        assert!(carpeta.join(".smarttutor/unidad.json").exists());
        assert_eq!(p.unidades.listar().unwrap(), vec![u]);
    }

    #[test]
    fn nombre_vacio_largo_o_repetido_es_invalido() {
        let p = preparar();
        let archivos = || revisar(&[r(&p, "apunte.pdf")]).aceptados;
        assert_eq!(p.unidades.crear(datos("  "), archivos()), Err(ErrorApp::NombreInvalido));
        assert_eq!(p.unidades.crear(datos(&"a".repeat(81)), archivos()), Err(ErrorApp::NombreInvalido));
        p.unidades.crear(datos("Física"), archivos()).unwrap();
        assert_eq!(p.unidades.crear(datos(" física "), archivos()), Err(ErrorApp::NombreInvalido));
        assert!(p.unidades.crear(datos(&"a".repeat(80)), archivos()).is_ok());
    }

    #[test]
    fn sin_archivos_o_con_tipos_no_admitidos_no_crea_nada() {
        let p = preparar();
        assert_eq!(p.unidades.crear(datos("A"), vec![]), Err(ErrorApp::SinArchivos));
        let foto = ArchivoMaterial { origen: r(&p, "foto.jpg"), destino: "foto.jpg".into() };
        assert_eq!(
            p.unidades.crear(datos("A"), vec![foto]),
            Err(ErrorApp::ArchivosNoAdmitidos { archivos: vec!["foto.jpg".into()] })
        );
        let escape = ArchivoMaterial { origen: r(&p, "apunte.pdf"), destino: "../fuera.pdf".into() };
        assert!(matches!(p.unidades.crear(datos("A"), vec![escape]), Err(ErrorApp::ArchivosNoAdmitidos { .. })));
        assert!(p.unidades.listar().unwrap().is_empty());
    }

    #[test]
    fn si_la_copia_falla_se_borra_la_carpeta() {
        let p = preparar();
        let perdido = ArchivoMaterial { origen: r(&p, "no-existe.pdf"), destino: "no-existe.pdf".into() };
        assert!(matches!(p.unidades.crear(datos("A"), vec![perdido]), Err(ErrorApp::CopiaFallida { .. })));
        assert_eq!(fs::read_dir(&p.unidades.raiz).unwrap().count(), 0);
    }

    #[test]
    fn nombres_repetidos_al_copiar_no_se_pisan() {
        let p = preparar();
        let a = ArchivoMaterial { origen: r(&p, "apunte.pdf"), destino: "apunte.pdf".into() };
        let b = ArchivoMaterial { origen: r(&p, "tp/consigna.md"), destino: "apunte.pdf".into() };
        let u = p.unidades.crear(datos("A"), vec![a, b]).unwrap();
        assert!(p.unidades.raiz.join(&u.id).join("apunte (2).pdf").exists());
    }

    #[test]
    fn fecha_del_examen_desde_hoy() {
        assert_eq!(validar_fecha(&hoy()), Ok(()));
        assert_eq!(validar_fecha("2000-01-01"), Err(ErrorApp::FechaInvalida));
        assert_eq!(validar_fecha("2999-02-30"), Err(ErrorApp::FechaInvalida));
        assert_eq!(validar_fecha("mañana"), Err(ErrorApp::FechaInvalida));
        assert_eq!(validar_fecha("2999-12-31"), Ok(()));
    }

    #[test]
    fn fecha_civil_conocida() {
        assert_eq!(fecha_civil(0), (1970, 1, 1));
        assert_eq!(fecha_civil(20_819), (2027, 1, 1));
    }

    #[test]
    fn listar_ignora_carpetas_sin_metadatos() {
        let p = preparar();
        fs::create_dir_all(p.unidades.raiz.join("otra-cosa")).unwrap();
        assert!(p.unidades.listar().unwrap().is_empty());
    }
}
