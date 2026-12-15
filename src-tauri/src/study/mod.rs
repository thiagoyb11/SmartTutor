//! Los archivos de `study/` de una unidad de estudio (TEC-03): `plan.md`,
//! `config.md`, `reviews.md` y `log.md`, en el formato de study-skills.
//!
//! Los escriben solo el agente y la app; nadie los edita a mano. La app los
//! lee enteros, los valida estricto y, cuando cambia algo, los reescribe
//! enteros en el formato canónico con escritura atómica.
//!
//! Después de cada paso de `study:next`, la app relee y valida los cuatro con
//! [`leer`] porque el agente pudo haberlos tocado. Si algo falla, los errores
//! dicen archivo, línea y qué está mal, para que el agente lo corrija (HU-10).
//! Ante un conflicto con el JSON de estado gana el JSON (RN-06, TEC-06).

pub mod config;
pub mod formato;
pub mod log;
pub mod plan;
pub mod reviews;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::persistencia::escribir_atomico;
use config::Config;
use formato::ErrorFormato;
use log::FilaLog;
use plan::Plan;
use reviews::Reviews;

pub const CARPETA: &str = "study";
pub const PLAN: &str = "plan.md";
pub const CONFIG: &str = "config.md";
pub const REVIEWS: &str = "reviews.md";
pub const LOG: &str = "log.md";

/// Los cuatro archivos ya interpretados.
#[derive(Debug, Clone, PartialEq)]
pub struct Study {
    pub plan: Plan,
    pub config: Config,
    pub reviews: Reviews,
    pub log: Vec<FilaLog>,
}

/// Un problema en uno de los archivos de `study/`.
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorStudy {
    /// `plan.md`, `config.md`, `reviews.md` o `log.md`.
    pub archivo: &'static str,
    pub error: ErrorFormato,
}

impl fmt::Display for ErrorStudy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{CARPETA}/{}, {}", self.archivo, self.error)
    }
}

/// Todos los errores juntos, uno por línea.
pub fn describir(errores: &[ErrorStudy]) -> String {
    errores.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
}

pub fn carpeta(dir_unidad: &Path) -> PathBuf {
    dir_unidad.join(CARPETA)
}

/// Lee y valida los cuatro archivos. Junta el primer error de cada archivo y
/// los que surgen de cruzarlos (un tema con peso que no está en el plan, un
/// concepto de un subtema que no existe).
pub fn leer(dir_unidad: &Path) -> Result<Study, Vec<ErrorStudy>> {
    let dir = carpeta(dir_unidad);
    let mut errores = vec![];
    let plan = cargar(&dir, PLAN, plan::leer_plan, &mut errores);
    let config = cargar(&dir, CONFIG, config::leer_config, &mut errores);
    let reviews = cargar(&dir, REVIEWS, reviews::leer_reviews, &mut errores);
    let log = cargar(&dir, LOG, log::leer_log, &mut errores);

    let (Some(plan), Some(config), Some(reviews), Some(log)) = (plan, config, reviews, log) else {
        return Err(errores);
    };
    cruzar(&plan, &config, &reviews, &mut errores);
    if errores.is_empty() { Ok(Study { plan, config, reviews, log }) } else { Err(errores) }
}

/// Lee e interpreta un archivo; si falla, anota el error y devuelve `None`.
fn cargar<T>(
    dir: &Path,
    archivo: &'static str,
    interpretar: impl Fn(&str) -> Result<T, ErrorFormato>,
    errores: &mut Vec<ErrorStudy>,
) -> Option<T> {
    let resultado = match std::fs::read_to_string(dir.join(archivo)) {
        Ok(texto) => interpretar(&texto),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(ErrorFormato::general("falta el archivo")),
        Err(e) => Err(ErrorFormato::general(format!("no se pudo leer: {e}"))),
    };
    resultado.map_err(|error| errores.push(ErrorStudy { archivo, error })).ok()
}

fn cruzar(plan: &Plan, config: &Config, reviews: &Reviews, errores: &mut Vec<ErrorStudy>) {
    let temas: Vec<&str> = plan.temas.iter().map(|t| t.id.as_str()).collect();
    for p in &config.temas {
        if !temas.contains(&p.tema.as_str()) {
            errores.push(ErrorStudy {
                archivo: CONFIG,
                error: ErrorFormato::general(format!("el tema {} tiene peso pero no está en plan.md", p.tema)),
            });
        }
    }
    let subtemas: Vec<&str> = plan.temas.iter().flat_map(|t| &t.subtemas).map(|s| s.id.as_str()).collect();
    let conceptos = reviews.cola.iter().map(|r| (&r.id, &r.subtema)).chain(reviews.aprendidos.iter().map(|a| (&a.id, &a.subtema)));
    for (id, subtema) in conceptos {
        if !subtemas.contains(&subtema.as_str()) {
            errores.push(ErrorStudy {
                archivo: REVIEWS,
                error: ErrorFormato::general(format!("el concepto {id} es del subtema {subtema}, que no está en plan.md")),
            });
        }
    }
}

pub fn guardar_plan(dir_unidad: &Path, p: &Plan) -> io::Result<()> {
    escribir_atomico(&carpeta(dir_unidad).join(PLAN), plan::escribir_plan(p).as_bytes())
}

pub fn guardar_config(dir_unidad: &Path, c: &Config) -> io::Result<()> {
    escribir_atomico(&carpeta(dir_unidad).join(CONFIG), config::escribir_config(c).as_bytes())
}

pub fn guardar_reviews(dir_unidad: &Path, r: &Reviews) -> io::Result<()> {
    escribir_atomico(&carpeta(dir_unidad).join(REVIEWS), reviews::escribir_reviews(r).as_bytes())
}

pub fn guardar_log(dir_unidad: &Path, filas: &[FilaLog]) -> io::Result<()> {
    escribir_atomico(&carpeta(dir_unidad).join(LOG), log::escribir_log(filas).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const PLAN_MD: &str = "# Plan\n\n## T1. Procesos — [pendiente]\nQuiz intermedio: —\n\n- [ ] 1.1 Qué es (~12 min)\n  - Fuente: `a.pdf`\n  - Puntos clave: a; b; c\n\n## Examen final\nEstado: pendiente\n";
    const CONFIG_MD: &str = "# SO — Parcial\n\n## Examen\n- Fecha: 2027-03-15\n- Formato: —\n- Cantidad de preguntas y duración: —\n- Escala: —\n- Umbral para avanzar: 80%\n\n## Temas (peso en el examen)\n- T1 Procesos: alto\n\n## Fuera de alcance\n\n## Fuentes\n- `a.pdf`: teoría\n\n## Notas\n";

    /// Una unidad recién inicializada.
    fn unidad() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let study = carpeta(dir.path());
        fs::create_dir_all(&study).unwrap();
        fs::write(study.join(PLAN), PLAN_MD).unwrap();
        fs::write(study.join(CONFIG), CONFIG_MD).unwrap();
        fs::write(study.join(REVIEWS), reviews::escribir_reviews(&Reviews::default())).unwrap();
        fs::write(study.join(LOG), log::escribir_log(&[])).unwrap();
        dir
    }

    #[test]
    fn lee_una_unidad_recien_inicializada() {
        let dir = unidad();
        let s = leer(dir.path()).unwrap();
        assert_eq!(s.plan.temas[0].subtemas[0].id, "1.1");
        assert_eq!(s.config.examen.fecha.as_deref(), Some("2027-03-15"));
        assert!(s.reviews.cola.is_empty() && s.log.is_empty());
    }

    #[test]
    fn guarda_y_vuelve_a_leer_lo_mismo() {
        let dir = unidad();
        let mut s = leer(dir.path()).unwrap();
        s.plan.subtema_mut("1.1").unwrap().estado = plan::EstadoSubtema::EnCurso;
        s.log.push(FilaLog {
            fecha: "2026-12-15".into(),
            actividad: "subtema".into(),
            alcance: "1.1".into(),
            resultado: "4/5 (80%)".into(),
            calibracion: "—".into(),
            tiempo: "—".into(),
        });
        guardar_plan(dir.path(), &s.plan).unwrap();
        guardar_log(dir.path(), &s.log).unwrap();
        guardar_config(dir.path(), &s.config).unwrap();
        guardar_reviews(dir.path(), &s.reviews).unwrap();
        assert_eq!(leer(dir.path()).unwrap(), s);
    }

    #[test]
    fn junta_los_errores_de_todos_los_archivos() {
        let dir = unidad();
        let study = carpeta(dir.path());
        fs::write(study.join(PLAN), PLAN_MD.replace(" (~12 min)", "")).unwrap();
        fs::remove_file(study.join(LOG)).unwrap();
        let errores = leer(dir.path()).unwrap_err();
        assert_eq!(
            describir(&errores),
            "study/plan.md, línea 6: el subtema 1.1 no tiene \"(~N min)\" al final\nstudy/log.md, falta el archivo"
        );
    }

    #[test]
    fn cruza_los_archivos() {
        let dir = unidad();
        let study = carpeta(dir.path());
        fs::write(study.join(CONFIG), CONFIG_MD.replace("- T1 Procesos: alto", "- T1 Procesos: alto\n- T2 Memoria: bajo")).unwrap();
        let mut r = Reviews::default();
        r.aprendidos.push(reviews::Aprendido { id: "r1".into(), concepto: "x".into(), subtema: "4.1".into(), aprendido_el: "2026-12-01".into() });
        guardar_reviews(dir.path(), &r).unwrap();
        let errores = describir(&leer(dir.path()).unwrap_err());
        assert!(errores.contains("study/config.md, el tema T2 tiene peso pero no está en plan.md"));
        assert!(errores.contains("study/reviews.md, el concepto r1 es del subtema 4.1, que no está en plan.md"));
    }
}

#[cfg(test)]
mod real {
    /// Reescribe una unidad inicializada por el agente real y la compara con el original:
    /// `UNIDAD_REAL=<carpeta> cargo test --lib -- --ignored reescritura_real`.
    #[test]
    #[ignore]
    fn reescritura_real_es_identica() {
        let dir = std::path::PathBuf::from(std::env::var("UNIDAD_REAL").expect("falta UNIDAD_REAL"));
        let s = super::leer(&dir).unwrap_or_else(|e| panic!("{}", super::describir(&e)));
        let leer = |a: &str| std::fs::read_to_string(super::carpeta(&dir).join(a)).unwrap();
        assert_eq!(super::plan::escribir_plan(&s.plan), leer(super::PLAN));
        assert_eq!(super::config::escribir_config(&s.config), leer(super::CONFIG));
        assert_eq!(super::reviews::escribir_reviews(&s.reviews), leer(super::REVIEWS));
        assert_eq!(super::log::escribir_log(&s.log), leer(super::LOG));
    }
}
