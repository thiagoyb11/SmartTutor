//! `study/plan.md`: temas, subtemas, su estado y lo que mide el motor (TEC-03).
//! El formato es el de study-skills (`references/state-files.md` del plugin).
//!
//! Lo escriben solo el agente y la app: se lee entero, se valida estricto y se
//! reescribe entero en el formato canónico.

use serde::Serialize;
use specta::Type;

use super::formato::{decimal, es_fecha, es_fecha_hora, leer_decimal, numerar, ErrorFormato, SIN_DATO};

/// Estado de un subtema: `[ ]`, `[~]`, `[x]` o `[!]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub enum EstadoSubtema {
    Pendiente,
    EnCurso,
    Aprobado,
    /// Aprobado con deuda: no llegó al umbral después de la revancha.
    ConDeuda,
}

/// Estado de un tema: `[pendiente]`, `[en curso]` o `[completo]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub enum EstadoTema {
    Pendiente,
    EnCurso,
    Completo,
}

/// `Factor de ritmo: 1,82 (inicial 1,67 · 4 mediciones)`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Factor {
    pub actual: f64,
    pub inicial: f64,
    pub mediciones: u32,
}

/// Las tres líneas de arriba del plan. Las escribe el motor (TEC-04); un plan
/// recién generado no las tiene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct Encabezado {
    /// Lo que va después de `Tiempo total estimado:`.
    pub tiempo_total: Option<String>,
    pub factor: Option<Factor>,
    /// Lo que va después de `Progreso:`.
    pub progreso: Option<String>,
}

/// Un resultado con fecha: `2026-12-01 · 10/12 (83%)`. Lo usan el quiz
/// intermedio de cada tema y el examen final.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Registro {
    pub fecha: String,
    pub resultado: String,
}

/// `tiempo 26 min (est. 22) · r = 2,17`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct TiempoMedido {
    pub minutos: u32,
    pub estimado: u32,
    pub r: f64,
}

/// `Resultado: pretest 1/3 · quiz 5/5 (100%) · 2026-11-30 · tiempo 26 min (est. 22) · r = 2,17`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Resultado {
    /// Por ejemplo, `1/3`.
    pub pretest: Option<String>,
    /// Por ejemplo, `5/5 (100%)` o `3/5 (60%) · revancha 2/3`.
    pub quiz: Option<String>,
    pub fecha: String,
    /// `None`: `tiempo no medido` (la medición se descartó).
    pub tiempo: Option<TiempoMedido>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Subtema {
    /// Por ejemplo, `1.2`.
    pub id: String,
    pub titulo: String,
    /// Minutos de lectura estimados.
    pub minutos: u32,
    pub estado: EstadoSubtema,
    pub fuente: String,
    pub puntos_clave: Vec<String>,
    /// Ruta de la lectura generada, si ya existe.
    pub lectura: Option<String>,
    /// Inicio del reloj, `AAAA-MM-DD HH:MM`.
    pub inicio: Option<String>,
    /// Inicio de la pausa en curso, `AAAA-MM-DD HH:MM`.
    pub pausa: Option<String>,
    /// Minutos que estuvo en pausa.
    pub pausado_min: Option<u32>,
    pub resultado: Option<Resultado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Tema {
    /// Por ejemplo, `T1`.
    pub id: String,
    pub titulo: String,
    pub estado: EstadoTema,
    pub quiz_intermedio: Option<Registro>,
    pub subtemas: Vec<Subtema>,
}

/// Plan de estudio.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Plan {
    pub encabezado: Encabezado,
    pub temas: Vec<Tema>,
    /// `None` mientras el examen final esté pendiente.
    pub examen_final: Option<Registro>,
    /// Minutos de lectura de todos los subtemas. Se calcula al leer.
    pub lectura_min: u32,
    /// Tiempo total estimado con el factor inicial (ver [`Plan::calcular`]). Se calcula al leer.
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
    fn calcular(encabezado: Encabezado, temas: Vec<Tema>, examen_final: Option<Registro>) -> Plan {
        let subtemas = temas.iter().flat_map(|t| &t.subtemas);
        let lectura_min: u32 = subtemas.clone().map(|s| s.minutos).sum();
        let actividades = subtemas.count() as u32 * ACTIVIDADES_POR_SUBTEMA;
        let total_min = lectura_min + actividades + temas.len() as u32 * QUIZ_INTERMEDIO_MIN + EXAMEN_FINAL_MIN;
        Plan { encabezado, temas, examen_final, lectura_min, total_min }
    }

    pub fn subtema_mut(&mut self, id: &str) -> Option<&mut Subtema> {
        self.temas.iter_mut().flat_map(|t| &mut t.subtemas).find(|s| s.id == id)
    }

    pub fn tema_mut(&mut self, id: &str) -> Option<&mut Tema> {
        self.temas.iter_mut().find(|t| t.id == id)
    }
}

const TIEMPO_TOTAL: &str = "Tiempo total estimado:";
const FACTOR: &str = "Factor de ritmo:";
const PROGRESO: &str = "Progreso:";
const QUIZ_INTERMEDIO: &str = "Quiz intermedio:";
const EXAMEN_FINAL: &str = "## Examen final";
const ESTADO_EXAMEN: &str = "Estado:";

/// Dónde está la lectura dentro del archivo.
enum Seccion {
    Arriba,
    Tema,
    Examen,
}

/// Interpreta y valida `plan.md` (CU-02 p.10). Devuelve el primer error, con su línea.
pub fn leer_plan(texto: &str) -> Result<Plan, ErrorFormato> {
    let mut encabezado = Encabezado::default();
    let mut temas: Vec<Tema> = vec![];
    // Línea de cada subtema, para los errores de la validación.
    let mut lineas_subtema: Vec<usize> = vec![];
    let mut examen: Option<Option<Registro>> = None;
    let mut titulo = false;
    let mut seccion = Seccion::Arriba;

    for (n, linea) in numerar(texto) {
        if linea.trim().is_empty() {
            continue;
        }
        if !titulo {
            if linea.trim() != "# Plan" {
                return Err(ErrorFormato::en(n, "el plan tiene que empezar con \"# Plan\""));
            }
            titulo = true;
            continue;
        }
        if linea == EXAMEN_FINAL {
            if examen.is_some() {
                return Err(ErrorFormato::en(n, "hay dos secciones \"## Examen final\""));
            }
            seccion = Seccion::Examen;
            examen = Some(None);
            continue;
        }
        if let Some(resto) = linea.strip_prefix("## ") {
            if examen.is_some() {
                return Err(ErrorFormato::en(n, "\"## Examen final\" tiene que ir después de todos los temas"));
            }
            temas.push(leer_tema(n, resto)?);
            seccion = Seccion::Tema;
            continue;
        }
        match seccion {
            Seccion::Arriba => leer_encabezado(n, linea, &mut encabezado)?,
            Seccion::Examen => {
                let Some(estado) = linea.strip_prefix(ESTADO_EXAMEN) else {
                    return Err(ErrorFormato::en(n, "en \"## Examen final\" solo va la línea \"Estado: …\""));
                };
                let estado = estado.trim();
                let registro = if estado == "pendiente" { None } else { Some(leer_registro(n, estado)?) };
                examen = Some(registro);
            }
            Seccion::Tema => {
                let tema = temas.last_mut().expect("la sección Tema empieza con un tema");
                if let Some(valor) = linea.strip_prefix(QUIZ_INTERMEDIO) {
                    let valor = valor.trim();
                    tema.quiz_intermedio = if valor == SIN_DATO { None } else { Some(leer_registro(n, valor)?) };
                } else if let Some((estado, resto)) = marca_subtema(linea) {
                    tema.subtemas.push(leer_subtema(n, estado, resto)?);
                    lineas_subtema.push(n);
                } else if linea.starts_with([' ', '\t']) {
                    let subtema = tema
                        .subtemas
                        .last_mut()
                        .ok_or_else(|| ErrorFormato::en(n, "hay un dato con sangría antes del primer subtema del tema"))?;
                    leer_dato(n, linea.trim(), subtema)?;
                } else {
                    return Err(ErrorFormato::en(n, format!("línea que no corresponde al formato del plan: \"{}\"", linea.trim())));
                }
            }
        }
    }

    if !titulo {
        return Err(ErrorFormato::general("plan.md está vacío"));
    }
    validar(&temas, &lineas_subtema)?;
    let examen_final = examen.ok_or_else(|| ErrorFormato::general("falta la sección \"## Examen final\" con \"Estado: pendiente\""))?;
    Ok(Plan::calcular(encabezado, temas, examen_final))
}

fn leer_encabezado(n: usize, linea: &str, encabezado: &mut Encabezado) -> Result<(), ErrorFormato> {
    if let Some(v) = linea.strip_prefix(TIEMPO_TOTAL) {
        encabezado.tiempo_total = Some(v.trim().to_string());
    } else if let Some(v) = linea.strip_prefix(PROGRESO) {
        encabezado.progreso = Some(v.trim().to_string());
    } else if let Some(v) = linea.strip_prefix(FACTOR) {
        encabezado.factor = Some(leer_factor(v.trim()).ok_or_else(|| {
            ErrorFormato::en(n, "el factor de ritmo tiene que ser \"Factor de ritmo: 1,82 (inicial 1,67 · 4 mediciones)\"")
        })?);
    } else {
        return Err(ErrorFormato::en(n, format!("línea que no corresponde al formato del plan: \"{}\"", linea.trim())));
    }
    Ok(())
}

/// `1,82 (inicial 1,67 · 4 mediciones)`.
fn leer_factor(texto: &str) -> Option<Factor> {
    let (actual, resto) = texto.split_once(" (inicial ")?;
    let (inicial, resto) = resto.split_once(" · ")?;
    let mediciones = resto.strip_suffix(" mediciones)").or_else(|| resto.strip_suffix(" medición)"))?;
    Some(Factor { actual: leer_decimal(actual)?, inicial: leer_decimal(inicial)?, mediciones: mediciones.parse().ok()? })
}

/// `T1. Procesos — [pendiente]`.
fn leer_tema(n: usize, texto: &str) -> Result<Tema, ErrorFormato> {
    let formato = || {
        ErrorFormato::en(n, format!("el tema tiene que ser \"## T<n>. <Título> — [pendiente|en curso|completo]\": \"## {texto}\""))
    };
    let (id, resto) = texto.split_once(". ").filter(|(id, _)| es_id_tema(id)).ok_or_else(formato)?;
    let (titulo, estado) = resto.rsplit_once(" — [").ok_or_else(formato)?;
    let estado = match estado.strip_suffix(']').ok_or_else(formato)? {
        "pendiente" => EstadoTema::Pendiente,
        "en curso" => EstadoTema::EnCurso,
        "completo" => EstadoTema::Completo,
        otro => return Err(ErrorFormato::en(n, format!("estado de tema desconocido: \"{otro}\" (pendiente, en curso o completo)"))),
    };
    Ok(Tema { id: id.to_string(), titulo: titulo.trim().to_string(), estado, quiz_intermedio: None, subtemas: vec![] })
}

/// `1.2 Estados (~10 min)`, después de la marca.
fn leer_subtema(n: usize, estado: EstadoSubtema, texto: &str) -> Result<Subtema, ErrorFormato> {
    let (id, resto) = texto.split_once(' ').ok_or_else(|| ErrorFormato::en(n, format!("subtema sin título: \"{texto}\"")))?;
    let (titulo, minutos) = resto
        .rsplit_once(" (~")
        .and_then(|(t, m)| Some((t, m.strip_suffix(" min)")?.parse::<u32>().ok()?)))
        .ok_or_else(|| ErrorFormato::en(n, format!("el subtema {id} no tiene \"(~N min)\" al final")))?;
    Ok(Subtema {
        id: id.to_string(),
        titulo: titulo.trim().to_string(),
        minutos,
        estado,
        fuente: String::new(),
        puntos_clave: vec![],
        lectura: None,
        inicio: None,
        pausa: None,
        pausado_min: None,
        resultado: None,
    })
}

/// `- Fuente: …`, `- Puntos clave: …`, `- Inicio: …`, etc., debajo de un subtema.
fn leer_dato(n: usize, texto: &str, s: &mut Subtema) -> Result<(), ErrorFormato> {
    let (clave, valor) = texto
        .strip_prefix("- ")
        .and_then(|d| d.split_once(':'))
        .ok_or_else(|| ErrorFormato::en(n, format!("los datos del subtema {} van como \"  - Clave: valor\"", s.id)))?;
    let valor = valor.trim();
    let fecha_hora = |campo: &str| {
        if es_fecha_hora(valor) {
            Ok(Some(valor.to_string()))
        } else {
            Err(ErrorFormato::en(n, format!("{campo} del subtema {} tiene que ser AAAA-MM-DD HH:MM", s.id)))
        }
    };
    match clave.trim() {
        "Fuente" => s.fuente = valor.to_string(),
        "Puntos clave" => {
            s.puntos_clave = valor.split(';').map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect()
        }
        "Lectura" => s.lectura = Some(valor.to_string()),
        "Inicio" => s.inicio = fecha_hora("el inicio")?,
        "Pausa" => s.pausa = fecha_hora("la pausa")?,
        "Pausado" => {
            let min = valor.strip_suffix(" min").and_then(|m| m.parse().ok());
            s.pausado_min = Some(min.ok_or_else(|| ErrorFormato::en(n, format!("el tiempo pausado del subtema {} tiene que ser \"N min\"", s.id)))?);
        }
        "Resultado" => {
            s.resultado = Some(leer_resultado(valor).ok_or_else(|| {
                ErrorFormato::en(n, format!(
                    "el resultado del subtema {} tiene que ser \"[pretest 1/3 · ][quiz 4/5 (80%) · ]AAAA-MM-DD · tiempo N min (est. M) · r = 1,23\" o terminar en \"tiempo no medido\"",
                    s.id
                ))
            })?)
        }
        otra => return Err(ErrorFormato::en(n, format!("dato desconocido en el subtema {}: \"{otra}\"", s.id))),
    }
    Ok(())
}

fn leer_resultado(texto: &str) -> Option<Resultado> {
    let partes: Vec<&str> = texto.split(" · ").collect();
    let i_fecha = partes.iter().position(|p| es_fecha(p))?;
    let (antes, despues) = (&partes[..i_fecha], &partes[i_fecha + 1..]);

    let (pretest, quiz) = match antes.split_first() {
        Some((p, resto)) if p.starts_with("pretest ") => (Some(p["pretest ".len()..].to_string()), resto),
        _ => (None, antes),
    };
    let quiz = match quiz.split_first() {
        None => None,
        Some((primero, resto)) => {
            let primero = primero.strip_prefix("quiz ")?;
            Some(std::iter::once(primero).chain(resto.iter().copied()).collect::<Vec<_>>().join(" · "))
        }
    };

    let tiempo = match despues {
        ["tiempo no medido"] => None,
        [tiempo, r] => {
            let (minutos, estimado) = tiempo.strip_prefix("tiempo ")?.strip_suffix(')')?.split_once(" min (est. ")?;
            Some(TiempoMedido {
                minutos: minutos.parse().ok()?,
                estimado: estimado.parse().ok()?,
                r: leer_decimal(r.strip_prefix("r = ")?)?,
            })
        }
        _ => return None,
    };
    Some(Resultado { pretest, quiz, fecha: partes[i_fecha].to_string(), tiempo })
}

/// `2026-12-01 · 10/12 (83%)`.
fn leer_registro(n: usize, texto: &str) -> Result<Registro, ErrorFormato> {
    texto
        .split_once(" · ")
        .filter(|(fecha, r)| es_fecha(fecha) && !r.trim().is_empty())
        .map(|(fecha, r)| Registro { fecha: fecha.to_string(), resultado: r.trim().to_string() })
        .ok_or_else(|| ErrorFormato::en(n, format!("el resultado tiene que ser \"AAAA-MM-DD · <resultado>\": \"{texto}\"")))
}

fn validar(temas: &[Tema], lineas: &[usize]) -> Result<(), ErrorFormato> {
    if temas.is_empty() {
        return Err(ErrorFormato::general("el plan no tiene temas"));
    }
    let mut vistos = std::collections::HashSet::new();
    let mut en_curso = None;
    let mut i = 0;
    for tema in temas {
        if !vistos.insert(tema.id.as_str()) {
            return Err(ErrorFormato::general(format!("el tema {} está dos veces", tema.id)));
        }
        if tema.subtemas.is_empty() {
            return Err(ErrorFormato::general(format!("el tema {} no tiene subtemas", tema.id)));
        }
        let prefijo = format!("{}.", &tema.id[1..]);
        for s in &tema.subtemas {
            let n = lineas[i];
            i += 1;
            if !vistos.insert(s.id.as_str()) {
                return Err(ErrorFormato::en(n, format!("el subtema {} está dos veces", s.id)));
            }
            if !s.id.starts_with(&prefijo) {
                return Err(ErrorFormato::en(n, format!("el subtema {} está en el tema {}: su número tiene que empezar con {prefijo}", s.id, tema.id)));
            }
            if s.minutos == 0 {
                return Err(ErrorFormato::en(n, format!("el subtema {} no tiene tiempo estimado", s.id)));
            }
            if s.fuente.is_empty() {
                return Err(ErrorFormato::en(n, format!("el subtema {} no tiene fuente", s.id)));
            }
            if !(3..=5).contains(&s.puntos_clave.len()) {
                return Err(ErrorFormato::en(n, format!("el subtema {} tiene {} puntos clave (van de 3 a 5)", s.id, s.puntos_clave.len())));
            }
            if s.estado == EstadoSubtema::EnCurso {
                if let Some(otro) = en_curso.replace(&s.id) {
                    return Err(ErrorFormato::en(n, format!("los subtemas {otro} y {} están en curso a la vez", s.id)));
                }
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

/// `plan.md` en el formato canónico.
pub fn escribir_plan(plan: &Plan) -> String {
    let mut out = vec!["# Plan".to_string(), String::new()];
    let e = &plan.encabezado;
    let encabezado: Vec<String> = [
        e.tiempo_total.as_ref().map(|t| format!("{TIEMPO_TOTAL} {t}")),
        e.factor.as_ref().map(|f| {
            let mediciones = if f.mediciones == 1 { "1 medición".to_string() } else { format!("{} mediciones", f.mediciones) };
            format!("{FACTOR} {} (inicial {} · {mediciones})", decimal(f.actual), decimal(f.inicial))
        }),
        e.progreso.as_ref().map(|p| format!("{PROGRESO} {p}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !encabezado.is_empty() {
        out.extend(encabezado);
        out.push(String::new());
    }

    for t in &plan.temas {
        let estado = match t.estado {
            EstadoTema::Pendiente => "pendiente",
            EstadoTema::EnCurso => "en curso",
            EstadoTema::Completo => "completo",
        };
        out.push(format!("## {}. {} — [{estado}]", t.id, t.titulo));
        out.push(format!("{QUIZ_INTERMEDIO} {}", t.quiz_intermedio.as_ref().map_or(SIN_DATO.to_string(), registro)));
        out.push(String::new());
        for s in &t.subtemas {
            let marca = match s.estado {
                EstadoSubtema::Pendiente => ' ',
                EstadoSubtema::EnCurso => '~',
                EstadoSubtema::Aprobado => 'x',
                EstadoSubtema::ConDeuda => '!',
            };
            out.push(format!("- [{marca}] {} {} (~{} min)", s.id, s.titulo, s.minutos));
            out.push(format!("  - Fuente: {}", s.fuente));
            out.push(format!("  - Puntos clave: {}", s.puntos_clave.join("; ")));
            let datos = [
                s.lectura.as_ref().map(|l| format!("Lectura: {l}")),
                s.inicio.as_ref().map(|i| format!("Inicio: {i}")),
                s.pausa.as_ref().map(|p| format!("Pausa: {p}")),
                s.pausado_min.map(|m| format!("Pausado: {m} min")),
                s.resultado.as_ref().map(|r| format!("Resultado: {}", resultado(r))),
            ];
            out.extend(datos.into_iter().flatten().map(|d| format!("  - {d}")));
        }
        out.push(String::new());
    }

    out.push(EXAMEN_FINAL.to_string());
    out.push(format!("{ESTADO_EXAMEN} {}", plan.examen_final.as_ref().map_or("pendiente".to_string(), registro)));
    out.join("\n") + "\n"
}

fn registro(r: &Registro) -> String {
    format!("{} · {}", r.fecha, r.resultado)
}

fn resultado(r: &Resultado) -> String {
    let mut partes = vec![];
    if let Some(p) = &r.pretest {
        partes.push(format!("pretest {p}"));
    }
    if let Some(q) = &r.quiz {
        partes.push(format!("quiz {q}"));
    }
    partes.push(r.fecha.clone());
    match &r.tiempo {
        Some(t) => {
            partes.push(format!("tiempo {} min (est. {})", t.minutos, t.estimado));
            partes.push(format!("r = {}", decimal(t.r)));
        }
        None => partes.push("tiempo no medido".to_string()),
    }
    partes.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un plan a mitad de camino, en el formato canónico: tiene que volver idéntico.
    const PLAN: &str = "# Plan

Tiempo total estimado: 6 h 30 min (lectura 4 h 10 min × factor + quizzes intermedios y examen)
Factor de ritmo: 1,82 (inicial 1,67 · 4 mediciones)
Progreso: ██████░░░░░░░░░░░░░░ 32% · 2 h 05 min de 6 h 30 min · quedan ~4 h 25 min

## T1. Procesos — [completo]
Quiz intermedio: 2026-12-01 · 10/12 (83%)

- [x] 1.1 Qué es un proceso (~12 min)
  - Fuente: `teoria/procesos.pdf` p. 1–6
  - Puntos clave: un proceso es un programa en ejecución; tiene su espacio de memoria; el SO lo representa con un PCB
  - Lectura: `study/lecturas/1.1 - Qué es un proceso.md`
  - Inicio: 2026-11-30 18:42
  - Resultado: pretest 1/3 · quiz 5/5 (100%) · 2026-11-30 · tiempo 26 min (est. 22) · r = 2,17
- [!] 1.2 Estados (~10 min)
  - Fuente: `teoria/procesos.pdf` p. 7–10
  - Puntos clave: nuevo, listo, ejecutando, bloqueado y terminado; el planificador pasa de listo a ejecutando; una E/S bloquea
  - Resultado: quiz 3/5 (60%) · revancha 2/3 · 2026-11-30 · tiempo no medido

## T2. Memoria — [en curso]
Quiz intermedio: —

- [~] 2.1 Paginación (~15 min)
  - Fuente: `slides/memoria.pptx` diapositivas 1–12
  - Puntos clave: la memoria se divide en marcos; la tabla de páginas traduce direcciones; hay fragmentación interna; el TLB cachea traducciones
  - Inicio: 2026-12-02 10:00
  - Pausa: 2026-12-02 10:20
  - Pausado: 5 min
- [ ] 2.2 Segmentación (~8 min)
  - Fuente: `slides/memoria.pptx` diapositivas 13–20
  - Puntos clave: los segmentos tienen tamaño variable; hay fragmentación externa; cada segmento tiene base y límite

## Examen final
Estado: pendiente
";

    #[test]
    fn lee_todo_el_plan() {
        let plan = leer_plan(PLAN).unwrap();
        assert_eq!(plan.encabezado.factor, Some(Factor { actual: 1.82, inicial: 1.67, mediciones: 4 }));
        assert_eq!(plan.temas.len(), 2);
        let t1 = &plan.temas[0];
        assert_eq!((t1.id.as_str(), t1.titulo.as_str(), t1.estado), ("T1", "Procesos", EstadoTema::Completo));
        assert_eq!(t1.quiz_intermedio, Some(Registro { fecha: "2026-12-01".into(), resultado: "10/12 (83%)".into() }));
        let s = &t1.subtemas[0];
        assert_eq!((s.id.as_str(), s.titulo.as_str(), s.minutos, s.estado), ("1.1", "Qué es un proceso", 12, EstadoSubtema::Aprobado));
        assert_eq!(s.puntos_clave.len(), 3);
        assert_eq!(s.inicio.as_deref(), Some("2026-11-30 18:42"));
        assert_eq!(
            s.resultado,
            Some(Resultado {
                pretest: Some("1/3".into()),
                quiz: Some("5/5 (100%)".into()),
                fecha: "2026-11-30".into(),
                tiempo: Some(TiempoMedido { minutos: 26, estimado: 22, r: 2.17 }),
            })
        );
        let deuda = t1.subtemas[1].resultado.as_ref().unwrap();
        assert_eq!((deuda.quiz.as_deref(), &deuda.tiempo), (Some("3/5 (60%) · revancha 2/3"), &None));
        let s = &plan.temas[1].subtemas[0];
        assert_eq!((s.estado, s.pausa.as_deref(), s.pausado_min), (EstadoSubtema::EnCurso, Some("2026-12-02 10:20"), Some(5)));
        assert_eq!(plan.examen_final, None);
        assert_eq!(plan.lectura_min, 45);
        // 45 de lectura + 4 × 8 de actividades + 2 × 10 de quizzes intermedios + 30 de examen.
        assert_eq!(plan.total_min, 45 + 32 + 20 + 30);
    }

    #[test]
    fn escribir_y_leer_devuelve_el_mismo_archivo() {
        assert_eq!(escribir_plan(&leer_plan(PLAN).unwrap()), PLAN);
    }

    #[test]
    fn los_cambios_del_motor_quedan_escritos() {
        let mut plan = leer_plan(PLAN).unwrap();
        let s = plan.subtema_mut("2.2").unwrap();
        s.estado = EstadoSubtema::EnCurso;
        s.inicio = Some("2026-12-03 09:15".into());
        plan.subtema_mut("2.1").unwrap().estado = EstadoSubtema::Aprobado;
        plan.examen_final = Some(Registro { fecha: "2026-12-10".into(), resultado: "16/20 · 8,0".into() });
        let texto = escribir_plan(&plan);
        assert!(texto.contains("- [~] 2.2 Segmentación (~8 min)\n  - Fuente: `slides/memoria.pptx` diapositivas 13–20\n  - Puntos clave: los segmentos tienen tamaño variable; hay fragmentación externa; cada segmento tiene base y límite\n  - Inicio: 2026-12-03 09:15\n"));
        assert!(texto.ends_with("## Examen final\nEstado: 2026-12-10 · 16/20 · 8,0\n"));
        assert_eq!(leer_plan(&texto).unwrap().temas, plan.temas);
    }

    #[test]
    fn un_plan_recien_generado_no_tiene_encabezado() {
        let nuevo = "# Plan\n\n## T1. Procesos — [pendiente]\nQuiz intermedio: —\n\n- [ ] 1.1 Qué es (~12 min)\n  - Fuente: `a.pdf`\n  - Puntos clave: a; b; c\n\n## Examen final\nEstado: pendiente\n";
        let plan = leer_plan(nuevo).unwrap();
        assert_eq!(plan.encabezado, Encabezado::default());
        assert_eq!(escribir_plan(&plan), nuevo);
    }

    fn error(texto: &str) -> String {
        leer_plan(texto).unwrap_err().to_string()
    }

    #[test]
    fn rechaza_planes_incompletos() {
        assert_eq!(error("# Plan\n\n## Examen final\nEstado: pendiente\n"), "el plan no tiene temas");
        assert!(error("# Plan\n\n## T1. Vacío — [pendiente]\n\n## Examen final\nEstado: pendiente\n").contains("no tiene subtemas"));
        assert!(error(&PLAN.replace(" (~12 min)", "")).starts_with("línea 10: el subtema 1.1 no tiene \"(~N min)\""));
        assert!(error(&PLAN.replace("  - Fuente: `teoria/procesos.pdf` p. 7–10\n", "")).contains("1.2 no tiene fuente"));
        assert!(error(&PLAN.replace("; el SO lo representa con un PCB", "")).contains("2 puntos clave"));
        assert!(error(&PLAN.replace("## Examen final\nEstado: pendiente\n", "")).contains("falta la sección"));
    }

    #[test]
    fn rechaza_lo_que_no_sigue_el_formato() {
        assert!(error(&PLAN.replace("# Plan\n", "# Mi plan\n")).contains("# Plan"));
        assert!(error(&PLAN.replace("— [completo]", "— [hecho]")).contains("estado de tema desconocido: \"hecho\""));
        assert!(error(&PLAN.replace("  - Inicio: 2026-11-30 18:42", "  - Inicio: ayer")).starts_with("línea 14: el inicio del subtema 1.1"));
        assert!(error(&PLAN.replace("  - Inicio: 2026-11-30 18:42", "  - Nota: repasar")).contains("dato desconocido en el subtema 1.1: \"Nota\""));
        assert!(error(&PLAN.replace("· r = 2,17", "· r = mucho")).contains("el resultado del subtema 1.1"));
        assert!(error(&PLAN.replace("Quiz intermedio: —", "Quiz intermedio: bien")).contains("AAAA-MM-DD · <resultado>"));
        assert!(error(&PLAN.replace("Factor de ritmo: 1,82 (inicial 1,67 · 4 mediciones)", "Factor de ritmo: 1,82")).contains("factor de ritmo"));
        assert!(error(&PLAN.replace("\n## T2.", "\nUna nota suelta.\n\n## T2.")).contains("\"Una nota suelta.\""));
    }

    #[test]
    fn rechaza_planes_inconsistentes() {
        assert!(error(&PLAN.replace("- [ ] 2.2", "- [ ] 2.1")).contains("el subtema 2.1 está dos veces"));
        assert!(error(&PLAN.replace("- [ ] 2.2", "- [ ] 3.2")).contains("su número tiene que empezar con 2."));
        assert!(error(&PLAN.replace("- [ ] 2.2", "- [~] 2.2")).contains("2.1 y 2.2 están en curso a la vez"));
    }
}
