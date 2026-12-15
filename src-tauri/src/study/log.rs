//! `study/log.md`: el historial de actividades (TEC-03).

use serde::Serialize;
use specta::Type;

use super::formato::{encabezado_tabla, es_fecha, fila, leer_tabla, numerar, ErrorFormato};

/// Una fila del historial. Los textos los arma el motor (TEC-04).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct FilaLog {
    pub fecha: String,
    /// `subtema`, `repaso`, `quiz intermedio`, `examen final`…
    pub actividad: String,
    /// `1.2`, `T1`, `6 conceptos`, `todo`…
    pub alcance: String,
    pub resultado: String,
    pub calibracion: String,
    pub tiempo: String,
}

const COLUMNAS: [&str; 6] = ["fecha", "actividad", "alcance", "resultado", "calibración", "tiempo"];

pub fn leer_log(texto: &str) -> Result<Vec<FilaLog>, ErrorFormato> {
    let lineas: Vec<(usize, &str)> = numerar(texto).into_iter().filter(|(_, l)| !l.trim().is_empty()).collect();
    match lineas.first() {
        Some((_, l)) if l.trim() == "# Historial" => {}
        Some((n, _)) => return Err(ErrorFormato::en(*n, "log.md tiene que empezar con \"# Historial\"")),
        None => return Err(ErrorFormato::general("log.md está vacío")),
    }
    if lineas.get(1).is_none_or(|(_, l)| !l.trim_start().starts_with('|')) {
        return Err(ErrorFormato::en(lineas.get(1).map_or(lineas[0].0, |(n, _)| *n), format!("falta la tabla | {} |", COLUMNAS.join(" | "))));
    }
    let (filas, usadas) = leer_tabla(&lineas[1..], &COLUMNAS)?;
    if let Some((n, l)) = lineas.get(1 + usadas) {
        return Err(ErrorFormato::en(*n, format!("línea que no corresponde al formato de log.md: \"{}\"", l.trim())));
    }
    filas
        .into_iter()
        .map(|(n, c)| {
            let [fecha, actividad, alcance, resultado, calibracion, tiempo]: [String; 6] = c.try_into().expect("leer_tabla controla las columnas");
            if !es_fecha(&fecha) {
                return Err(ErrorFormato::en(n, "la fecha de la fila tiene que ser AAAA-MM-DD"));
            }
            if actividad.is_empty() {
                return Err(ErrorFormato::en(n, "la fila no dice la actividad"));
            }
            Ok(FilaLog { fecha, actividad, alcance, resultado, calibracion, tiempo })
        })
        .collect()
}

/// `log.md` en el formato canónico.
pub fn escribir_log(filas: &[FilaLog]) -> String {
    let mut out = vec!["# Historial".to_string(), String::new(), encabezado_tabla(&COLUMNAS)];
    for f in filas {
        out.push(fila(&[&f.fecha, &f.actividad, &f.alcance, &f.resultado, &f.calibracion, &f.tiempo]));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Historial

| fecha | actividad | alcance | resultado | calibración | tiempo |
|---|---|---|---|---|---|
| 2026-11-30 | subtema | 1.2 | 4/5 (80%) | conf 4: 2/2 · conf 3: 1/2 | 26 min (est. 22) · r 2,17 · f 1,67 → 1,92 |
| 2026-11-30 | repaso | 6 conceptos | 5/6 | conf 4: 4/4 · conf 2: 1/2 | — |
";

    #[test]
    fn lee_y_escribe_el_historial() {
        let filas = leer_log(LOG).unwrap();
        assert_eq!(filas.len(), 2);
        assert_eq!(filas[1].alcance, "6 conceptos");
        assert_eq!(escribir_log(&filas), LOG);
        assert_eq!(leer_log(&escribir_log(&[])).unwrap(), vec![]);
    }

    #[test]
    fn rechaza_lo_que_no_sigue_el_formato() {
        assert!(leer_log(&LOG.replace("| 2026-11-30 | repaso", "| ayer | repaso")).unwrap_err().to_string().starts_with("línea 6: la fecha"));
        assert!(leer_log(&LOG.replace("| calibración |", "|")).unwrap_err().to_string().contains("columnas"));
        assert!(leer_log("# Log\n").unwrap_err().to_string().contains("# Historial"));
    }
}
