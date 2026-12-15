//! `study/reviews.md`: la cola de repaso espaciado y los conceptos aprendidos (TEC-03).

use serde::Serialize;
use specta::Type;

use super::formato::{encabezado_tabla, es_fecha, fila, leer_tabla, numerar, ErrorFormato, SIN_DATO};

/// De más grave a menos, como `PRIORITIES` de study.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Type)]
pub enum Prioridad {
    /// Error con confianza alta (RN-09).
    FalsaSeguridad,
    Normal,
    /// Acierto con confianza baja.
    Fragil,
}

impl Prioridad {
    fn texto(self) -> &'static str {
        match self {
            Prioridad::FalsaSeguridad => "⚠ falsa seguridad",
            Prioridad::Normal => "normal",
            Prioridad::Fragil => "frágil",
        }
    }
}

/// `✅ conf 3 · 2026-11-30`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct UltimoResultado {
    pub correcta: bool,
    /// Confianza de 1 a 4.
    pub confianza: u8,
    pub fecha: String,
}

/// Un concepto en la cola de repaso.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Repaso {
    /// `r12`.
    pub id: String,
    pub concepto: String,
    pub subtema: String,
    pub prioridad: Prioridad,
    /// Aciertos seguidos.
    pub racha: u32,
    /// Fecha del próximo repaso.
    pub proximo: String,
    pub ultimo: Option<UltimoResultado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Aprendido {
    pub id: String,
    pub concepto: String,
    pub subtema: String,
    pub aprendido_el: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct Reviews {
    pub cola: Vec<Repaso>,
    pub aprendidos: Vec<Aprendido>,
}

const COLUMNAS_COLA: [&str; 7] = ["id", "concepto", "subtema", "prioridad", "racha", "próximo", "último resultado"];
const COLUMNAS_APRENDIDOS: [&str; 4] = ["id", "concepto", "subtema", "aprendido el"];
const APRENDIDOS: &str = "## Aprendidos";

pub fn leer_reviews(texto: &str) -> Result<Reviews, ErrorFormato> {
    let lineas: Vec<(usize, &str)> = numerar(texto).into_iter().filter(|(_, l)| !l.trim().is_empty()).collect();
    match lineas.first() {
        Some((_, l)) if l.trim() == "# Repasos" => {}
        Some((n, _)) => return Err(ErrorFormato::en(*n, "reviews.md tiene que empezar con \"# Repasos\"")),
        None => return Err(ErrorFormato::general("reviews.md está vacío")),
    }
    let mut i = 1;
    let mut reviews = Reviews::default();

    let tabla = |i: usize, columnas: &[&str]| {
        if lineas.get(i).is_none_or(|(_, l)| !l.trim_start().starts_with('|')) {
            let n = lineas.get(i).map_or(lineas[i - 1].0, |(n, _)| *n);
            return Err(ErrorFormato::en(n, format!("falta la tabla | {} |", columnas.join(" | "))));
        }
        leer_tabla(&lineas[i..], columnas)
    };

    let (filas, usadas) = tabla(i, &COLUMNAS_COLA)?;
    i += usadas;
    for (n, c) in filas {
        reviews.cola.push(leer_repaso(n, c)?);
    }
    match lineas.get(i) {
        Some((_, l)) if l.trim() == APRENDIDOS => i += 1,
        Some((n, l)) => return Err(ErrorFormato::en(*n, format!("después de la cola va \"{APRENDIDOS}\": \"{}\"", l.trim()))),
        None => return Err(ErrorFormato::general(format!("falta la sección \"{APRENDIDOS}\""))),
    }
    let (filas, usadas) = tabla(i, &COLUMNAS_APRENDIDOS)?;
    i += usadas;
    for (n, c) in filas {
        let [id, concepto, subtema, aprendido_el]: [String; 4] = c.try_into().expect("leer_tabla controla las columnas");
        validar_id(n, &id)?;
        if !es_fecha(&aprendido_el) {
            return Err(ErrorFormato::en(n, format!("la fecha en que se aprendió {id} tiene que ser AAAA-MM-DD")));
        }
        reviews.aprendidos.push(Aprendido { id, concepto, subtema, aprendido_el });
    }
    if let Some((n, l)) = lineas.get(i) {
        return Err(ErrorFormato::en(*n, format!("línea que no corresponde al formato de reviews.md: \"{}\"", l.trim())));
    }

    let mut ids = std::collections::HashSet::new();
    for id in reviews.cola.iter().map(|r| &r.id).chain(reviews.aprendidos.iter().map(|a| &a.id)) {
        if !ids.insert(id) {
            return Err(ErrorFormato::general(format!("el concepto {id} está dos veces")));
        }
    }
    Ok(reviews)
}

fn validar_id(n: usize, id: &str) -> Result<(), ErrorFormato> {
    let valido = id.strip_prefix('r').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    if valido { Ok(()) } else { Err(ErrorFormato::en(n, format!("el id de un concepto tiene que ser r<n>: \"{id}\""))) }
}

fn leer_repaso(n: usize, c: Vec<String>) -> Result<Repaso, ErrorFormato> {
    let [id, concepto, subtema, prioridad, racha, proximo, ultimo]: [String; 7] = c.try_into().expect("leer_tabla controla las columnas");
    validar_id(n, &id)?;
    if concepto.is_empty() {
        return Err(ErrorFormato::en(n, format!("el concepto {id} no tiene texto")));
    }
    let prioridad = [Prioridad::FalsaSeguridad, Prioridad::Normal, Prioridad::Fragil]
        .into_iter()
        .find(|p| p.texto() == prioridad)
        .ok_or_else(|| ErrorFormato::en(n, format!("prioridad desconocida en {id}: \"{prioridad}\" (⚠ falsa seguridad, normal o frágil)")))?;
    let racha = racha.parse().map_err(|_| ErrorFormato::en(n, format!("la racha de {id} tiene que ser un número")))?;
    if !es_fecha(&proximo) {
        return Err(ErrorFormato::en(n, format!("el próximo repaso de {id} tiene que ser AAAA-MM-DD")));
    }
    let ultimo = if ultimo.is_empty() || ultimo == SIN_DATO {
        None
    } else {
        Some(leer_ultimo(&ultimo).ok_or_else(|| {
            ErrorFormato::en(n, format!("el último resultado de {id} tiene que ser \"✅ conf 3 · AAAA-MM-DD\" o \"❌ conf 3 · AAAA-MM-DD\""))
        })?)
    };
    Ok(Repaso { id, concepto, subtema, prioridad, racha, proximo, ultimo })
}

fn leer_ultimo(texto: &str) -> Option<UltimoResultado> {
    let (marca, resto) = texto.split_once(" conf ")?;
    let correcta = match marca {
        "✅" => true,
        "❌" => false,
        _ => return None,
    };
    let (confianza, fecha) = resto.split_once(" · ")?;
    let confianza = confianza.parse().ok().filter(|c| (1..=4).contains(c))?;
    es_fecha(fecha).then(|| UltimoResultado { correcta, confianza, fecha: fecha.to_string() })
}

/// `reviews.md` en el formato canónico.
pub fn escribir_reviews(r: &Reviews) -> String {
    let mut out = vec!["# Repasos".to_string(), String::new(), encabezado_tabla(&COLUMNAS_COLA)];
    for x in &r.cola {
        let ultimo = x.ultimo.as_ref().map_or(SIN_DATO.to_string(), |u| {
            format!("{} conf {} · {}", if u.correcta { "✅" } else { "❌" }, u.confianza, u.fecha)
        });
        let racha = x.racha.to_string();
        out.push(fila(&[&x.id, &x.concepto, &x.subtema, x.prioridad.texto(), &racha, &x.proximo, &ultimo]));
    }
    out.push(String::new());
    out.push(APRENDIDOS.to_string());
    out.push(encabezado_tabla(&COLUMNAS_APRENDIDOS));
    for a in &r.aprendidos {
        out.push(fila(&[&a.id, &a.concepto, &a.subtema, &a.aprendido_el]));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    const REVIEWS: &str = "# Repasos

| id | concepto | subtema | prioridad | racha | próximo | último resultado |
|---|---|---|---|---|---|---|
| r12 | fetch vs pull | 1.4 | ⚠ falsa seguridad | 0 | 2026-12-01 | ❌ conf 4 · 2026-11-30 |
| r13 | código 201 \\| 200 | 3.2 | normal | 1 | 2026-12-03 | ✅ conf 3 · 2026-11-30 |

## Aprendidos
| id | concepto | subtema | aprendido el |
|---|---|---|---|
| r2 | qué es un commit | 1.1 | 2026-11-28 |
";

    /// El reviews.md que deja la inicialización.
    const VACIO: &str = "# Repasos

| id | concepto | subtema | prioridad | racha | próximo | último resultado |
|---|---|---|---|---|---|---|

## Aprendidos
| id | concepto | subtema | aprendido el |
|---|---|---|---|
";

    #[test]
    fn lee_la_cola_y_los_aprendidos() {
        let r = leer_reviews(REVIEWS).unwrap();
        assert_eq!(r.cola.len(), 2);
        assert_eq!(r.cola[0].prioridad, Prioridad::FalsaSeguridad);
        assert_eq!(r.cola[0].ultimo, Some(UltimoResultado { correcta: false, confianza: 4, fecha: "2026-11-30".into() }));
        assert_eq!(r.cola[1].concepto, "código 201 | 200");
        assert_eq!(r.cola[1].racha, 1);
        assert_eq!(r.aprendidos[0].aprendido_el, "2026-11-28");
        assert_eq!(leer_reviews(VACIO).unwrap(), Reviews::default());
    }

    #[test]
    fn escribir_y_leer_devuelve_el_mismo_archivo() {
        assert_eq!(escribir_reviews(&leer_reviews(REVIEWS).unwrap()), REVIEWS);
        assert_eq!(escribir_reviews(&Reviews::default()), VACIO);
    }

    fn error(texto: &str) -> String {
        leer_reviews(texto).unwrap_err().to_string()
    }

    #[test]
    fn rechaza_lo_que_no_sigue_el_formato() {
        assert!(error(&REVIEWS.replace("| normal |", "| urgente |")).starts_with("línea 6: prioridad desconocida en r13"));
        assert!(error(&REVIEWS.replace("| 0 | 2026-12-01", "| cero | 2026-12-01")).contains("racha de r12"));
        assert!(error(&REVIEWS.replace("❌ conf 4", "❌ conf 7")).contains("último resultado de r12"));
        assert!(error(&REVIEWS.replace("| r13 |", "| r12 |")).contains("r12 está dos veces"));
        assert!(error(&REVIEWS.replace("| 1.4 | ⚠", "| ⚠")).contains("6 celdas y la tabla tiene 7"));
        // Sin el título, la tabla de aprendidos queda pegada a la cola y no encaja.
        assert!(error(&REVIEWS.replace("## Aprendidos\n", "")).starts_with("línea 8: la fila tiene 4 celdas"));
        assert!(error(&REVIEWS.replace("## Aprendidos\n", "## Aprendidas\n")).contains("después de la cola va \"## Aprendidos\""));
        assert!(error(&REVIEWS.replace("| r2 | qué es un commit | 1.1 | 2026-11-28 |\n", "| r2 | qué es un commit | 1.1 | 2026-11-28 |\nNota final\n")).contains("\"Nota final\""));
    }
}
