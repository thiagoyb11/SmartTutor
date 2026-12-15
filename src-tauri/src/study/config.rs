//! `study/config.md`: la unidad de estudio y su examen (TEC-03).

use serde::Serialize;
use specta::Type;

use super::formato::{es_fecha, numerar, ErrorFormato, SIN_DATO};

/// La sección `## Examen`. `None` es un dato que no se sabe (`—`).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Examen {
    /// `AAAA-MM-DD`.
    pub fecha: Option<String>,
    pub formato: Option<String>,
    pub preguntas_y_duracion: Option<String>,
    pub escala: Option<String>,
    /// Porcentaje para aprobar un subtema. Sin dato, el motor usa 80.
    pub umbral: Option<u32>,
}

/// `- T1 Procesos: alto`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PesoTema {
    pub tema: String,
    pub titulo: String,
    pub peso: String,
}

/// Una sección que la app no interpreta (por ejemplo, `## Obsidian`): se
/// conserva tal cual.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct OtraSeccion {
    pub titulo: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Config {
    /// `<Unidad> — <Examen>`.
    pub titulo: String,
    pub examen: Examen,
    /// Secciones que la app no interpreta. Se escriben después de `## Examen`.
    pub otras: Vec<OtraSeccion>,
    pub temas: Vec<PesoTema>,
    pub fuera_de_alcance: Vec<String>,
    pub fuentes: Vec<String>,
    pub notas: Vec<String>,
}

const EXAMEN: &str = "Examen";
const TEMAS: &str = "Temas (peso en el examen)";
const FUERA_DE_ALCANCE: &str = "Fuera de alcance";
const FUENTES: &str = "Fuentes";
const NOTAS: &str = "Notas";

const FECHA: &str = "Fecha";
const FORMATO: &str = "Formato";
const PREGUNTAS: &str = "Cantidad de preguntas y duración";
const ESCALA: &str = "Escala";
const UMBRAL: &str = "Umbral para avanzar";

pub fn leer_config(texto: &str) -> Result<Config, ErrorFormato> {
    let mut titulo: Option<String> = None;
    // Cada sección con su línea y sus ítems (lo que va después de "- ").
    let mut secciones: Vec<(usize, String, Vec<(usize, String)>)> = vec![];
    for (n, linea) in numerar(texto) {
        if linea.trim().is_empty() {
            continue;
        }
        if titulo.is_none() {
            let t = linea.strip_prefix("# ").ok_or_else(|| ErrorFormato::en(n, "config.md tiene que empezar con \"# <Unidad> — <Examen>\""))?;
            titulo = Some(t.trim().to_string());
        } else if let Some(s) = linea.strip_prefix("## ") {
            if secciones.iter().any(|(_, t, _)| t == s.trim()) {
                return Err(ErrorFormato::en(n, format!("la sección \"## {}\" está dos veces", s.trim())));
            }
            secciones.push((n, s.trim().to_string(), vec![]));
        } else if let Some(item) = linea.strip_prefix("- ") {
            let (_, _, items) = secciones.last_mut().ok_or_else(|| ErrorFormato::en(n, "hay un ítem antes de la primera sección"))?;
            items.push((n, item.trim().to_string()));
        } else {
            return Err(ErrorFormato::en(n, format!("en config.md cada dato va como ítem \"- …\" dentro de una sección: \"{}\"", linea.trim())));
        }
    }
    let titulo = titulo.ok_or_else(|| ErrorFormato::general("config.md está vacío"))?;

    let mut examen = None;
    let mut temas = None;
    let (mut fuera_de_alcance, mut fuentes, mut notas, mut otras) = (vec![], vec![], vec![], vec![]);
    for (n, seccion, items) in secciones {
        match seccion.as_str() {
            EXAMEN => examen = Some(leer_examen(n, &items)?),
            TEMAS => temas = Some(items.iter().map(|(n, i)| leer_peso(*n, i)).collect::<Result<Vec<_>, _>>()?),
            FUERA_DE_ALCANCE => fuera_de_alcance = solo_texto(items),
            FUENTES => fuentes = solo_texto(items),
            NOTAS => notas = solo_texto(items),
            _ => otras.push(OtraSeccion { titulo: seccion, items: solo_texto(items) }),
        }
    }
    Ok(Config {
        titulo,
        examen: examen.ok_or_else(|| ErrorFormato::general(format!("falta la sección \"## {EXAMEN}\"")))?,
        otras,
        temas: temas.ok_or_else(|| ErrorFormato::general(format!("falta la sección \"## {TEMAS}\"")))?,
        fuera_de_alcance,
        fuentes,
        notas,
    })
}

fn solo_texto(items: Vec<(usize, String)>) -> Vec<String> {
    items.into_iter().map(|(_, i)| i).collect()
}

fn leer_examen(n_seccion: usize, items: &[(usize, String)]) -> Result<Examen, ErrorFormato> {
    let mut datos: Vec<(&str, Option<String>)> = vec![(FECHA, None), (FORMATO, None), (PREGUNTAS, None), (ESCALA, None), (UMBRAL, None)];
    for (n, item) in items {
        let (clave, valor) = item.split_once(':').ok_or_else(|| ErrorFormato::en(*n, format!("el dato del examen tiene que ser \"- Clave: valor\": \"{item}\"")))?;
        let dato = datos
            .iter_mut()
            .find(|(c, _)| *c == clave.trim())
            .ok_or_else(|| ErrorFormato::en(*n, format!("dato desconocido en el examen: \"{}\"", clave.trim())))?;
        dato.1 = Some(valor.trim().to_string());
    }
    let mut valores = vec![];
    for (clave, valor) in datos {
        let valor = valor.ok_or_else(|| ErrorFormato::en(n_seccion, format!("falta \"- {clave}: …\" en el examen (si no se sabe, va {SIN_DATO})")))?;
        valores.push((valor != SIN_DATO).then_some(valor));
    }
    let [fecha, formato, preguntas_y_duracion, escala, umbral]: [Option<String>; 5] = valores.try_into().expect("cinco datos");
    if fecha.as_deref().is_some_and(|f| !es_fecha(f)) {
        return Err(ErrorFormato::en(n_seccion, format!("la fecha del examen tiene que ser AAAA-MM-DD o {SIN_DATO}")));
    }
    let umbral = match umbral {
        None => None,
        Some(u) => Some(
            u.strip_suffix('%')
                .and_then(|p| p.trim().parse::<u32>().ok())
                .filter(|p| (1..=100).contains(p))
                .ok_or_else(|| ErrorFormato::en(n_seccion, format!("el umbral para avanzar tiene que ser un porcentaje, como 80%: \"{u}\"")))?,
        ),
    };
    Ok(Examen { fecha, formato, preguntas_y_duracion, escala, umbral })
}

/// `T1 Procesos: alto`.
fn leer_peso(n: usize, item: &str) -> Result<PesoTema, ErrorFormato> {
    let (tema, resto) = item.split_once(' ').unwrap_or((item, ""));
    let (titulo, peso) = resto
        .rsplit_once(':')
        .filter(|(t, p)| tema.starts_with('T') && !t.trim().is_empty() && !p.trim().is_empty())
        .ok_or_else(|| ErrorFormato::en(n, format!("el peso de un tema tiene que ser \"- T<n> <Tema>: alto|medio|bajo\": \"{item}\"")))?;
    Ok(PesoTema { tema: tema.to_string(), titulo: titulo.trim().to_string(), peso: peso.trim().to_string() })
}

/// `config.md` en el formato canónico.
pub fn escribir_config(c: &Config) -> String {
    let dato = |v: &Option<String>| v.clone().unwrap_or_else(|| SIN_DATO.to_string());
    let e = &c.examen;
    let mut out = vec![
        format!("# {}", c.titulo),
        String::new(),
        format!("## {EXAMEN}"),
        format!("- {FECHA}: {}", dato(&e.fecha)),
        format!("- {FORMATO}: {}", dato(&e.formato)),
        format!("- {PREGUNTAS}: {}", dato(&e.preguntas_y_duracion)),
        format!("- {ESCALA}: {}", dato(&e.escala)),
        format!("- {UMBRAL}: {}", e.umbral.map_or(SIN_DATO.to_string(), |u| format!("{u}%"))),
    ];
    let mut seccion = |titulo: &str, items: Vec<String>| {
        out.push(String::new());
        out.push(format!("## {titulo}"));
        out.extend(items.into_iter().map(|i| format!("- {i}")));
    };
    for o in &c.otras {
        seccion(&o.titulo, o.items.clone());
    }
    seccion(TEMAS, c.temas.iter().map(|t| format!("{} {}: {}", t.tema, t.titulo, t.peso)).collect());
    seccion(FUERA_DE_ALCANCE, c.fuera_de_alcance.clone());
    seccion(FUENTES, c.fuentes.clone());
    seccion(NOTAS, c.notas.clone());
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El config.md de la inicialización real (HU-06).
    const CONFIG: &str = "# SO — Procesos — Examen

## Examen
- Fecha: 2027-03-15
- Formato: opción múltiple
- Cantidad de preguntas y duración: —
- Escala: —
- Umbral para avanzar: 80%

## Obsidian
- obsidian: no

## Temas (peso en el examen)
- T1 Procesos: alto
- T2 Memoria virtual: medio

## Fuera de alcance
- Ninguno: el Estudiante indicó que entran todos los temas del material.

## Fuentes
- `procesos.md`: teoría — apunte breve de la Unidad 2.

## Notas
- Material en español.
- El material es muy corto.
";

    #[test]
    fn lee_el_config() {
        let c = leer_config(CONFIG).unwrap();
        assert_eq!(c.titulo, "SO — Procesos — Examen");
        assert_eq!(c.examen.fecha.as_deref(), Some("2027-03-15"));
        assert_eq!(c.examen.escala, None);
        assert_eq!(c.examen.umbral, Some(80));
        assert_eq!(c.temas[1], PesoTema { tema: "T2".into(), titulo: "Memoria virtual".into(), peso: "medio".into() });
        assert_eq!(c.otras, vec![OtraSeccion { titulo: "Obsidian".into(), items: vec!["obsidian: no".into()] }]);
        assert_eq!(c.notas.len(), 2);
    }

    #[test]
    fn escribir_y_leer_devuelve_el_mismo_archivo() {
        assert_eq!(escribir_config(&leer_config(CONFIG).unwrap()), CONFIG);
    }

    fn error(texto: &str) -> String {
        leer_config(texto).unwrap_err().to_string()
    }

    #[test]
    fn rechaza_lo_que_no_sigue_el_formato() {
        assert!(error(&CONFIG.replace("- Fecha: 2027-03-15", "- Fecha: 15 de marzo")).contains("AAAA-MM-DD"));
        assert!(error(&CONFIG.replace("- Fecha: 2027-03-15\n", "")).contains("falta \"- Fecha: …\""));
        assert!(error(&CONFIG.replace("Umbral para avanzar: 80%", "Umbral para avanzar: mucho")).contains("porcentaje"));
        assert!(error(&CONFIG.replace("- Escala: —", "- Dificultad: alta")).contains("dato desconocido en el examen: \"Dificultad\""));
        assert!(error(&CONFIG.replace("- T1 Procesos: alto", "- Procesos")).starts_with("línea 14:"));
        assert!(error(&CONFIG.replace("## Notas\n", "## Notas\nTexto suelto\n")).contains("\"Texto suelto\""));
        assert!(error(&CONFIG.replace("## Temas (peso en el examen)", "## Temas")).contains("falta la sección \"## Temas (peso en el examen)\""));
    }
}
