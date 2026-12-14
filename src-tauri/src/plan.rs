//! Lectura y validación de `study/plan.md` y `study/config.md` (parte de
//! TEC-03 que necesita la inicialización, HU-06). El formato es el de
//! study-skills (`references/state-files.md` del plugin).

use serde::Serialize;
use specta::Type;

/// Estado de un subtema: `[ ]`, `[~]`, `[x]` o `[!]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub enum EstadoSubtema {
    Pendiente,
    EnCurso,
    Aprobado,
    ConDeuda,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Subtema {
    /// Por ejemplo, `1.2`.
    pub id: String,
    pub titulo: String,
    /// Minutos de lectura estimados.
    pub minutos: u32,
    pub fuente: String,
    pub puntos_clave: Vec<String>,
    pub estado: EstadoSubtema,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Tema {
    /// Por ejemplo, `T1`.
    pub id: String,
    pub titulo: String,
    pub subtemas: Vec<Subtema>,
}

/// Plan de estudio, como lo ve el frontend.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Plan {
    pub temas: Vec<Tema>,
    /// Minutos de lectura de todos los subtemas.
    pub lectura_min: u32,
    /// Tiempo total estimado con el factor inicial (ver [`Plan::calcular`]).
    pub total_min: u32,
}

/// Minutos fijos de actividades por subtema, para el factor inicial f₀.
const ACTIVIDADES_POR_SUBTEMA: u32 = 8;
/// Quiz intermedio por tema.
const QUIZ_INTERMEDIO_MIN: u32 = 10;
/// Examen final si `config.md` no dice la duración.
const EXAMEN_FINAL_MIN: u32 = 30;

impl Plan {
    /// Estimación inicial de study-skills: cada subtema cuesta su lectura más 8
    /// minutos de actividades (f₀ = Σ(lectura + 8) / Σ lectura), cada tema suma
    /// su quiz intermedio y al final va el examen. TEC-04 la ajusta con el
    /// ritmo real del Estudiante.
    fn calcular(temas: Vec<Tema>) -> Plan {
        let subtemas = temas.iter().flat_map(|t| &t.subtemas);
        let lectura_min: u32 = subtemas.clone().map(|s| s.minutos).sum();
        let actividades = subtemas.count() as u32 * ACTIVIDADES_POR_SUBTEMA;
        let total_min = lectura_min + actividades + temas.len() as u32 * QUIZ_INTERMEDIO_MIN + EXAMEN_FINAL_MIN;
        Plan { temas, lectura_min, total_min }
    }
}

/// Interpreta `plan.md`. Devuelve qué está mal si el plan no es válido (CU-02 p.10).
pub fn leer_plan(texto: &str) -> Result<Plan, String> {
    let mut temas: Vec<Tema> = vec![];
    for linea in texto.lines() {
        let recortada = linea.trim();
        if let Some(titulo) = linea.strip_prefix("## ") {
            // `## T1. Procesos — [pendiente]`; "Examen final" no es un tema.
            if let Some((id, resto)) = titulo.split_once(". ").filter(|(id, _)| es_id_tema(id)) {
                let titulo = resto.rsplit_once(" — [").map_or(resto, |(t, _)| t).trim();
                temas.push(Tema { id: id.to_string(), titulo: titulo.to_string(), subtemas: vec![] });
            }
        } else if let Some((estado, resto)) = marca_subtema(linea) {
            let tema = temas.last_mut().ok_or("hay subtemas antes del primer tema")?;
            let (id, resto) = resto.split_once(' ').ok_or_else(|| format!("subtema sin título: {recortada}"))?;
            let (titulo, minutos) = resto
                .rsplit_once(" (~")
                .and_then(|(t, m)| Some((t, m.strip_suffix(" min)")?.parse::<u32>().ok()?)))
                .ok_or_else(|| format!("el subtema {id} no tiene \"(~N min)\""))?;
            tema.subtemas.push(Subtema {
                id: id.to_string(),
                titulo: titulo.trim().to_string(),
                minutos,
                fuente: String::new(),
                puntos_clave: vec![],
                estado,
            });
        } else if let Some(dato) = recortada.strip_prefix("- ") {
            let Some(subtema) = temas.last_mut().and_then(|t| t.subtemas.last_mut()) else { continue };
            if let Some(fuente) = dato.strip_prefix("Fuente:") {
                subtema.fuente = fuente.trim().to_string();
            } else if let Some(puntos) = dato.strip_prefix("Puntos clave:") {
                subtema.puntos_clave =
                    puntos.split(';').map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect();
            }
        }
    }
    validar(&temas)?;
    Ok(Plan::calcular(temas))
}

fn validar(temas: &[Tema]) -> Result<(), String> {
    if temas.is_empty() {
        return Err("el plan no tiene temas".into());
    }
    for tema in temas {
        if tema.subtemas.is_empty() {
            return Err(format!("el tema {} no tiene subtemas", tema.id));
        }
        for s in &tema.subtemas {
            if s.minutos == 0 {
                return Err(format!("el subtema {} no tiene tiempo estimado", s.id));
            }
            if s.fuente.is_empty() {
                return Err(format!("el subtema {} no tiene fuente", s.id));
            }
            if !(3..=5).contains(&s.puntos_clave.len()) {
                return Err(format!("el subtema {} tiene {} puntos clave (van de 3 a 5)", s.id, s.puntos_clave.len()));
            }
        }
    }
    Ok(())
}

fn es_id_tema(id: &str) -> bool {
    id.strip_prefix('T').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `- [x] 1.2 …` sin sangría: estado y el resto de la línea.
fn marca_subtema(linea: &str) -> Option<(EstadoSubtema, &str)> {
    let resto = linea.strip_prefix("- [")?;
    let (marca, resto) = resto.split_at_checked(1)?;
    let resto = resto.strip_prefix("] ")?;
    let estado = match marca {
        " " => EstadoSubtema::Pendiente,
        "~" => EstadoSubtema::EnCurso,
        "x" | "X" => EstadoSubtema::Aprobado,
        "!" => EstadoSubtema::ConDeuda,
        _ => return None,
    };
    Some((estado, resto))
}

/// Fecha del examen de `config.md` (`- Fecha: AAAA-MM-DD`), si tiene una válida.
pub fn fecha_examen(config: &str) -> Option<String> {
    config.lines().find_map(|l| {
        let fecha = l.trim().strip_prefix("- Fecha:")?.trim();
        let valida = fecha.len() == 10
            && fecha.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
        valida.then(|| fecha.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "# Plan

## T1. Procesos — [pendiente]
Quiz intermedio: —

- [ ] 1.1 Qué es un proceso (~12 min)
  - Fuente: `teoria/procesos.pdf` p. 1–6
  - Puntos clave: un proceso es un programa en ejecución; tiene su espacio de memoria; el SO lo representa con un PCB
  - Lectura: `study/lecturas/1.1 - Qué es un proceso.md`
- [x] 1.2 Estados (~10 min)
  - Fuente: `teoria/procesos.pdf` p. 7–10
  - Puntos clave: nuevo, listo, ejecutando, bloqueado y terminado; el planificador pasa de listo a ejecutando; una E/S bloquea

## T2. Memoria — [pendiente]
Quiz intermedio: —

- [!] 2.1 Paginación (~15 min)
  - Fuente: `slides/memoria.pptx` diapositivas 1–12
  - Puntos clave: la memoria se divide en marcos; la tabla de páginas traduce direcciones; hay fragmentación interna; el TLB cachea traducciones

## Examen final
Estado: pendiente
";

    #[test]
    fn lee_temas_subtemas_y_tiempos() {
        let plan = leer_plan(PLAN).unwrap();
        assert_eq!(plan.temas.len(), 2);
        assert_eq!(plan.temas[0].id, "T1");
        assert_eq!(plan.temas[0].titulo, "Procesos");
        let s = &plan.temas[0].subtemas[0];
        assert_eq!((s.id.as_str(), s.titulo.as_str(), s.minutos), ("1.1", "Qué es un proceso", 12));
        assert_eq!(s.fuente, "`teoria/procesos.pdf` p. 1–6");
        assert_eq!(s.puntos_clave.len(), 3);
        assert_eq!(plan.temas[0].subtemas[1].estado, EstadoSubtema::Aprobado);
        assert_eq!(plan.temas[1].subtemas[0].estado, EstadoSubtema::ConDeuda);
        assert_eq!(plan.lectura_min, 37);
        // 37 de lectura + 3 × 8 de actividades + 2 × 10 de quizzes intermedios + 30 de examen.
        assert_eq!(plan.total_min, 37 + 24 + 20 + 30);
    }

    #[test]
    fn ignora_las_lineas_de_encabezado() {
        let con_encabezado = PLAN.replace(
            "# Plan\n",
            "# Plan\n\nTiempo total estimado: 2 h\nFactor de ritmo: 1,67\nProgreso: ░░ 0%\n",
        );
        assert_eq!(leer_plan(&con_encabezado), leer_plan(PLAN));
    }

    #[test]
    fn rechaza_planes_incompletos() {
        assert_eq!(leer_plan("# Plan\n").unwrap_err(), "el plan no tiene temas");
        assert!(leer_plan("# Plan\n\n## T1. Vacío — [pendiente]\n").unwrap_err().contains("no tiene subtemas"));
        assert!(leer_plan(&PLAN.replace(" (~12 min)", "")).unwrap_err().contains("(~N min)"));
        assert!(leer_plan(&PLAN.replace("  - Fuente: `teoria/procesos.pdf` p. 7–10\n", "")).unwrap_err().contains("1.2 no tiene fuente"));
        let dos_puntos = PLAN.replace("; el SO lo representa con un PCB", "");
        assert!(leer_plan(&dos_puntos).unwrap_err().contains("2 puntos clave"));
    }

    #[test]
    fn lee_la_fecha_del_examen() {
        let config = "# SO — Parcial 1\n\n## Examen\n- Fecha: 2027-03-15\n- Formato: mixto\n";
        assert_eq!(fecha_examen(config).as_deref(), Some("2027-03-15"));
        assert_eq!(fecha_examen("## Examen\n- Fecha: a confirmar\n"), None);
    }
}
