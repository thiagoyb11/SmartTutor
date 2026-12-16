//! Lo que el frontend muestra de una unidad con plan (HU-08): el plan, los
//! repasos y el historial para el panel de la unidad, y el texto de cada lectura.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use specta::Type;

use crate::ipc::ErrorApp;
use crate::study::{self, log::FilaLog, plan::Plan, reviews::Reviews};
use crate::unidades::Unidades;

/// Datos del panel de la unidad (pestañas Inicio, Plan e Historial) y del árbol del Sidebar.
#[derive(Debug, Clone, Serialize, Type)]
pub struct VistaUnidad {
    pub plan: Plan,
    pub reviews: Reviews,
    pub log: Vec<FilaLog>,
    /// Subtemas cuya lectura ya se generó y se puede abrir.
    pub lecturas: Vec<String>,
}

/// Lee y valida `study/` entero (la misma validación del fin de cada paso).
#[tauri::command]
pub fn leer_unidad(unidades: tauri::State<'_, Unidades>, unidad: String) -> Result<VistaUnidad, ErrorApp> {
    vista(&unidades.carpeta(&unidad)?)
}

/// Texto Markdown de la lectura de un subtema, sin el frontmatter.
#[tauri::command]
pub fn leer_lectura(unidades: tauri::State<'_, Unidades>, unidad: String, subtema: String) -> Result<String, ErrorApp> {
    let dir = unidades.carpeta(&unidad)?;
    let plan = study::leer(&dir).map_err(|e| ErrorApp::PlanInvalido { mensaje: study::describir(&e) })?.plan;
    let ruta = plan
        .temas
        .iter()
        .flat_map(|t| &t.subtemas)
        .find(|s| s.id == subtema)
        .and_then(|s| ruta_lectura(&dir, s.lectura.as_deref()?))
        .filter(|r| r.is_file())
        .ok_or_else(|| ErrorApp::LecturaNoDisponible { subtema: subtema.clone() })?;
    Ok(sin_frontmatter(&fs::read_to_string(ruta)?).to_string())
}

fn vista(dir: &Path) -> Result<VistaUnidad, ErrorApp> {
    let s = study::leer(dir).map_err(|e| ErrorApp::PlanInvalido { mensaje: study::describir(&e) })?;
    let lecturas = s
        .plan
        .temas
        .iter()
        .flat_map(|t| &t.subtemas)
        .filter(|sub| sub.lectura.as_deref().and_then(|l| ruta_lectura(dir, l)).is_some_and(|r| r.is_file()))
        .map(|sub| sub.id.clone())
        .collect();
    Ok(VistaUnidad { plan: s.plan, reviews: s.reviews, log: s.log, lecturas })
}

/// `` `study/lecturas/1.1 - Título.md` `` → ruta dentro de la unidad. Solo se aceptan
/// archivos `.md` dentro de `study/lecturas/`: el plan lo escribe el agente y no puede
/// apuntar afuera de la unidad.
fn ruta_lectura(dir: &Path, valor: &str) -> Option<PathBuf> {
    let relativa = valor.trim().trim_matches('`');
    let nombre = relativa.strip_prefix("study/lecturas/")?;
    let valido = nombre.ends_with(".md") && !nombre.contains(['/', '\\']) && !nombre.starts_with('.');
    valido.then(|| study::carpeta(dir).join("lecturas").join(nombre))
}

/// Saca el bloque `---` … `---` del principio (metadatos de Obsidian).
fn sin_frontmatter(texto: &str) -> &str {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let Some(resto) = texto.strip_prefix("---\n").or_else(|| texto.strip_prefix("---\r\n")) else { return texto };
    match resto.find("\n---") {
        Some(i) => resto[i + 4..].trim_start_matches(['\r', '\n']),
        None => texto,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_acepta_lecturas_dentro_de_study() {
        let dir = Path::new("/u");
        assert_eq!(ruta_lectura(dir, "`study/lecturas/1.1 - Qué es.md`"), Some(PathBuf::from("/u/study/lecturas/1.1 - Qué es.md")));
        assert_eq!(ruta_lectura(dir, "study/lecturas/../../secreto.md"), None);
        assert_eq!(ruta_lectura(dir, "study/plan.md"), None);
        assert_eq!(ruta_lectura(dir, "/etc/passwd"), None);
        assert_eq!(ruta_lectura(dir, "study/lecturas/1.1.txt"), None);
    }

    #[test]
    fn saca_el_frontmatter() {
        assert_eq!(sin_frontmatter("---\nsubtema: \"4.1\"\nestado: aprobado\n---\n\n# 4.1 APIs\nTexto"), "# 4.1 APIs\nTexto");
        assert_eq!(sin_frontmatter("# Sin metadatos\n---\nseparador"), "# Sin metadatos\n---\nseparador");
    }

    #[test]
    fn la_vista_marca_solo_las_lecturas_que_existen() {
        let dir = tempfile::tempdir().unwrap();
        let st = study::carpeta(dir.path());
        fs::create_dir_all(st.join("lecturas")).unwrap();
        let plan = "# Plan\n\n## T1. Procesos — [en curso]\nQuiz intermedio: —\n\n- [~] 1.1 Qué es (~12 min)\n  - Fuente: `a.pdf`\n  - Puntos clave: a; b; c\n  - Lectura: `study/lecturas/1.1 - Qué es.md`\n- [ ] 1.2 Estados (~10 min)\n  - Fuente: `a.pdf`\n  - Puntos clave: a; b; c\n  - Lectura: `study/lecturas/1.2 - Estados.md`\n\n## Examen final\nEstado: pendiente\n";
        fs::write(st.join("plan.md"), plan).unwrap();
        fs::write(st.join("config.md"), "# SO\n\n## Examen\n- Fecha: —\n- Formato: —\n- Cantidad de preguntas y duración: —\n- Escala: —\n- Umbral para avanzar: 80%\n\n## Temas (peso en el examen)\n- T1 Procesos: alto\n").unwrap();
        fs::write(st.join("reviews.md"), study::reviews::escribir_reviews(&Reviews::default())).unwrap();
        fs::write(st.join("log.md"), study::log::escribir_log(&[])).unwrap();
        fs::write(st.join("lecturas/1.1 - Qué es.md"), "---\nx: 1\n---\n# 1.1 Qué es\n").unwrap();
        // 1.2 tiene la línea Lectura pero el archivo no existe: no se puede abrir.
        assert_eq!(vista(dir.path()).unwrap().lecturas, vec!["1.1"]);
    }
}
