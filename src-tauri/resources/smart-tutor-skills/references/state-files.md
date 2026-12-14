# Archivos de estado (`study/`)

Todo el estado de una unidad de estudio vive en `study/`, dentro de su carpeta. Son archivos Markdown con el formato de study-skills, para que la carpeta siga siendo compatible con el plugin original. Fechas en formato `AAAA-MM-DD`.

Los números (tiempos, factor de ritmo, progreso, puntajes y repasos) los calcula SmartTutor. Vos escribís el contenido.

---

## `study/config.md`: la materia y el examen

```markdown
# <Materia> — <Examen>

## Examen
- Fecha: 2026-12-15
- Formato: opción múltiple en Moodle / desarrollo escrito / práctico / oral / mixto
- Cantidad de preguntas y duración: 20 preguntas, 30 min
- Escala: nota sobre 10, aprueba con 6
- Umbral para avanzar: 80%

## Obsidian
- obsidian: no

## Temas (peso en el examen)
- T1 <Tema>: alto
- T2 <Tema>: medio

## Fuera de alcance
- <tema>: <por qué>

## Fuentes
- `<ruta>`: <tipo: resumen propio / teoría / práctica / examen anterior> — <notas, p. ej. "intento con 40%: respuestas no confiables">

## Notas
- <idioma, notación de la cátedra, qué le importa al profe…>
```

---

## `study/plan.md`: temas, subtemas y su estado

```markdown
# Plan

Tiempo total estimado: 6 h 30 min (lectura 4 h 10 min × factor + quizzes intermedios y examen)
Factor de ritmo: 1,82 (inicial 1,67 · 4 mediciones)
Progreso: ██████░░░░░░░░░░░░░░ 32% · 2 h 05 min de 6 h 30 min · quedan ~4 h 25 min

## T1. <Tema> — [en curso]
Quiz intermedio: — (o "2026-12-01 · 10/12 (83%)")

- [x] 1.1 <Subtema> (~12 min)
  - Fuente: `teoria/01-git.pdf` p. 3–8
  - Puntos clave: <idea 1>; <idea 2>; <idea 3>
  - Lectura: `study/lecturas/1.1 - <Subtema>.md`
  - Inicio: 2026-11-30 18:42
  - Resultado: pretest 1/3 · quiz 5/5 (100%) · 2026-11-30 · tiempo 26 min (est. 22) · r = 2,17
- [~] 1.2 <Subtema> (~10 min)
  - Fuente: `slides/git.pptx` diapositivas 12–20
  - Puntos clave: …
- [ ] 1.3 <Subtema> (~15 min)
  - …

## T2. <Tema> — [pendiente]
…

## Examen final
Estado: pendiente (o "2026-12-10 · 16/20 · 8,0")
```

Estados de un subtema:
- `[ ]` pendiente
- `[~]` en curso
- `[x]` aprobado (llegó al umbral)
- `[!]` aprobado con deuda: no llegó al umbral después de la revancha. Sus conceptos quedan en la cola de repaso.

Los **puntos clave** (3 a 5 por subtema) son el estándar con el que se evalúan el recuerdo libre y las preguntas. Cada uno tiene que ser una afirmación concreta, no un título.

---

## `study/reviews.md`: cola de repaso espaciado

Una fila por **concepto** (no por pregunta). Un concepto es una idea evaluable, como "diferencia entre fetch y pull" o "201 vs 200".

```markdown
# Repasos

| id | concepto | subtema | prioridad | racha | próximo | último resultado |
|---|---|---|---|---|---|---|
| r12 | fetch vs pull | 1.4 | ⚠ falsa seguridad | 0 | 2026-12-01 | ❌ conf 4 · 2026-11-30 |
| r13 | código 201 | 3.2 | normal | 1 | 2026-12-03 | ✅ conf 3 · 2026-11-30 |

## Aprendidos
| id | concepto | subtema | aprendido el |
|---|---|---|---|
```

---

## `study/log.md`: historial

```markdown
# Historial

| fecha | actividad | alcance | resultado | calibración | tiempo |
|---|---|---|---|---|---|
| 2026-11-30 | subtema | 1.2 | 4/5 (80%) | conf 4: 2/2 · conf 3: 1/2 | 26 min (est. 22) · r 2,17 · f 1,67 → 1,92 |
| 2026-11-30 | repaso | 6 conceptos | 5/6 | conf 4: 4/4 · conf 2: 1/2 | — |
```

