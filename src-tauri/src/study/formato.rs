//! Piezas comunes a los archivos de `study/`: errores con número de línea,
//! fechas, números con coma decimal y tablas Markdown.

use std::fmt;

/// Qué está mal en un archivo de `study/` y en qué línea (contada desde 1).
/// El mensaje es lo bastante preciso para que el agente lo corrija (HU-10).
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorFormato {
    pub linea: Option<usize>,
    pub mensaje: String,
}

impl ErrorFormato {
    pub fn en(linea: usize, mensaje: impl Into<String>) -> Self {
        ErrorFormato { linea: Some(linea), mensaje: mensaje.into() }
    }

    pub fn general(mensaje: impl Into<String>) -> Self {
        ErrorFormato { linea: None, mensaje: mensaje.into() }
    }
}

impl fmt::Display for ErrorFormato {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.linea {
            Some(n) => write!(f, "línea {n}: {}", self.mensaje),
            None => f.write_str(&self.mensaje),
        }
    }
}

/// Lo que el agente escribe cuando no sabe un dato.
pub const SIN_DATO: &str = "—";

/// `AAAA-MM-DD`.
pub fn es_fecha(texto: &str) -> bool {
    texto.len() == 10
        && texto.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

/// `AAAA-MM-DD HH:MM`, el formato de los relojes de `plan.md`.
pub fn es_fecha_hora(texto: &str) -> bool {
    let Some((fecha, hora)) = texto.split_once(' ') else { return false };
    es_fecha(fecha)
        && hora.len() == 5
        && hora.bytes().enumerate().all(|(i, b)| if i == 2 { b == b':' } else { b.is_ascii_digit() })
}

/// `1,82` → 1.82.
pub fn leer_decimal(texto: &str) -> Option<f64> {
    texto.trim().replace(',', ".").parse().ok()
}

/// 1.82 → `1,82`, con dos decimales como `num` de study.py.
pub fn decimal(x: f64) -> String {
    format!("{x:.2}").replace('.', ",")
}

/// Celdas de una fila `| a | b |`. Un `\|` dentro de una celda es una barra literal.
pub fn celdas(linea: &str) -> Vec<String> {
    let interior = linea.trim().trim_start_matches('|');
    let interior = interior.strip_suffix('|').filter(|_| !interior.ends_with("\\|")).unwrap_or(interior);
    let mut celdas = vec![];
    let mut actual = String::new();
    let mut chars = interior.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                actual.push('|');
                chars.next();
            }
            '|' => celdas.push(std::mem::take(&mut actual).trim().to_string()),
            _ => actual.push(c),
        }
    }
    celdas.push(actual.trim().to_string());
    celdas
}

/// Fila `| a | b |` con las barras de las celdas escapadas.
pub fn fila(celdas: &[&str]) -> String {
    let celdas: Vec<String> = celdas.iter().map(|c| c.replace('|', "\\|")).collect();
    format!("| {} |", celdas.join(" | "))
}

/// Encabezado de tabla: los nombres de las columnas y la línea `|---|`.
pub fn encabezado_tabla(columnas: &[&str]) -> String {
    format!("{}\n|{}", fila(columnas), "---|".repeat(columnas.len()))
}

/// `|---|---|` (o con `:`), la línea que separa el encabezado de las filas.
pub fn es_separador(linea: &str) -> bool {
    linea.trim().starts_with('|') && linea.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Lee una tabla que empieza en `lineas[0]` con las `columnas` esperadas.
/// Devuelve las filas y cuántas líneas ocupó.
pub fn leer_tabla(
    lineas: &[(usize, &str)],
    columnas: &[&str],
) -> Result<(Vec<(usize, Vec<String>)>, usize), ErrorFormato> {
    let (n, encabezado) = lineas[0];
    let nombres = celdas(encabezado);
    if nombres != columnas {
        return Err(ErrorFormato::en(n, format!("la tabla tiene que tener las columnas: {}", columnas.join(" | "))));
    }
    match lineas.get(1) {
        Some((_, l)) if es_separador(l) => {}
        Some((n, _)) => return Err(ErrorFormato::en(*n, "falta la línea |---| debajo del encabezado de la tabla")),
        None => return Err(ErrorFormato::en(n, "falta la línea |---| debajo del encabezado de la tabla")),
    }
    let mut filas = vec![];
    let mut usadas = 2;
    for &(n, l) in &lineas[2..] {
        if !l.trim_start().starts_with('|') {
            break;
        }
        let c = celdas(l);
        if c.len() != columnas.len() {
            return Err(ErrorFormato::en(n, format!("la fila tiene {} celdas y la tabla tiene {} columnas", c.len(), columnas.len())));
        }
        filas.push((n, c));
        usadas += 1;
    }
    Ok((filas, usadas))
}

/// Líneas numeradas desde 1, sin el `\r` de un archivo con fin de línea de Windows.
pub fn numerar(texto: &str) -> Vec<(usize, &str)> {
    texto.lines().map(|l| l.strip_suffix('\r').unwrap_or(l)).enumerate().map(|(i, l)| (i + 1, l)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fechas() {
        assert!(es_fecha("2026-12-15"));
        assert!(!es_fecha("15/12/2026"));
        assert!(es_fecha_hora("2026-12-15 18:42"));
        assert!(!es_fecha_hora("2026-12-15 18.42"));
    }

    #[test]
    fn decimales_con_coma() {
        assert_eq!(leer_decimal("1,82"), Some(1.82));
        assert_eq!(decimal(1.8), "1,80");
    }

    #[test]
    fn celdas_con_barra_escapada() {
        assert_eq!(celdas("| r1 | a \\| b | 1.2 |"), vec!["r1", "a | b", "1.2"]);
        assert_eq!(fila(&["r1", "a | b"]), "| r1 | a \\| b |");
        assert_eq!(celdas(&fila(&["x", "a | b", ""])), vec!["x", "a | b", ""]);
    }
}
