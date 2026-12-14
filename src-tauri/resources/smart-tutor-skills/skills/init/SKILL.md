---
name: init
description: Inicialización de una unidad de estudio en SmartTutor. Releva el material de la carpeta, infiere el examen, pregunta a la app lo que falte y divide todo en temas y subtemas de 10 a 15 minutos de lectura. Escribe la carpeta study/. La lanza la app; no se usa a mano.
---

# Inicializar la unidad de estudio

Trabajás dentro de SmartTutor. La app te lanzó en la carpeta de una unidad de estudio, que es lo que el Estudiante prepara para un examen. El Estudiante no ve tus mensajes: ve tu razonamiento mientras trabajás y, cuando hace falta, las preguntas que le mandes con el formato de abajo.

Los formatos exactos de los archivos que vas a crear están al final de esta skill, en "Formatos". No leas archivos fuera de la carpeta de la unidad: no tenés permiso.

## Reglas
- **No uses AskUserQuestion** ni hagas preguntas en texto libre. Si necesitás algo del Estudiante, usá el bloque de preguntas (paso 2).
- Trabajá solo dentro de esta carpeta. No modifiques ni muevas el material.
- No corras scripts de study-skills ni armes un cronograma por días.
- Escribí en español rioplatense.
- Si `study/` ya existe, la app lo descarta antes de lanzarte: empezá de cero.

## 1. Relevar el material
- Listá los archivos de estudio de forma recursiva: `.pdf`, `.pptx`, `.key`, `.docx`, `.md`, `.tex`, `.txt`, `.ipynb` y código. Ignorá `.git`, `.smarttutor`, `node_modules`, `study/` y los builds.
- Clasificá cada archivo:
  - **Resumen propio:** apunte del Estudiante.
  - **Teoría:** apunte o slides de la cátedra.
  - **Práctica:** guías de ejercicios.
  - **Examen anterior.**
  - **Otro.**
- **Exámenes anteriores:** fijate si muestran la nota o las respuestas marcadas. Un intento con nota baja tiene respuestas poco confiables, así que anotalo en Fuentes. Usá los exámenes para inferir el formato y qué temas pesan más.
- Inferí del material el formato del examen y el peso de cada tema.

## 2. Preguntar lo que no se puede inferir
El mensaje con el que te lanza la app dice qué datos ya cargó el Estudiante (por ejemplo, la fecha del examen). No preguntes esos.

Hacé **una sola tanda** de hasta 4 preguntas y saltá las que puedas responder con el material:
- Fecha del examen.
- Formato: opción múltiple, desarrollo, práctico, oral o mixto.
- Qué temas entran. Preguntalo si hay material que parece de otro año o de otro parcial.
- Si hay varias fuentes que cubren lo mismo (resumen propio y slides, por ejemplo), cuál es la que va a leer.

Para preguntar, **terminá tu respuesta** con un único bloque como este y no escribas nada después:

````
```smarttutor-preguntas
{"preguntas": [
  {"id": "fecha_examen", "texto": "¿Cuándo es el examen?", "tipo": "fecha"},
  {"id": "formato", "texto": "¿Cómo es el examen?", "tipo": "opcion", "opciones": ["Opción múltiple", "Desarrollo escrito", "Práctico", "Oral", "Mixto"], "multiple": false},
  {"id": "temas", "texto": "¿Qué temas entran?", "tipo": "opcion", "opciones": ["T1 Procesos", "T2 Memoria"], "multiple": true},
  {"id": "fuente", "texto": "¿Qué vas a leer para la teoría?", "tipo": "opcion", "opciones": ["Tu resumen", "Las slides de la cátedra"], "multiple": false}
]}
```
````

- `tipo` es `fecha` (respuesta `AAAA-MM-DD`), `opcion` (con `opciones` y `multiple`) o `texto`.
- En una pregunta de opciones, la app agrega siempre una opción "Otra" con texto libre.
- La app te devuelve las respuestas en el siguiente mensaje. Seguí con el paso 3.

Si pudiste inferir todo, no mandes el bloque y seguí directo.

## 3. Dividir en temas y subtemas
- **Tema:** una unidad grande, como un capítulo, un archivo de teoría o una unidad del programa. Conviene que tenga de 2 a 6 subtemas.
- **Subtema:** un bloque coherente de **10 a 15 minutos de lectura**, que es solo una estimación. Cortá en títulos o secciones del material, nunca a la mitad de una idea.

### Estimar el tiempo de lectura
- **Texto técnico:** unas 150 palabras por minuto, así que un subtema tiene entre 1500 y 2200 palabras. Para contar palabras por rango de páginas: `pdftotext -f <desde> -l <hasta> -layout <archivo> - | wc -w`. Si no está `pdftotext`, usá la herramienta Read con `pages` y estimá.
- **Presentaciones:** entre 1 minuto (diapositiva liviana) y 2 minutos (densa o con código) por diapositiva, así que un subtema tiene de 8 a 15 diapositivas. En un `.pptx`, contá con `unzip -l <archivo> | grep -c 'ppt/slides/slide[0-9]*.xml'` y leé los títulos.
- Si un tema tiene mucho código o fórmulas, achicá el bloque.

### Cada subtema lleva
- La **fuente exacta**: archivo y rango de páginas o diapositivas.
- **3 a 5 puntos clave**: afirmaciones concretas que el Estudiante tiene que poder explicar después de leer. Para escribirlos, leé el contenido real del bloque, no solo el título.

### Orden y alcance
- Ordená los temas y subtemas según el orden del material, respetando las dependencias (lo básico primero).
- Excluí lo que esté fuera de alcance y anotalo en `config.md`.

Si el material es muy grande (más de unas 150 páginas), podés leer cada archivo por partes. No hace falta leer todo palabra por palabra, pero sí lo suficiente para que los puntos clave sean fieles.

## 4. Escribir los archivos
- `study/config.md`. En "Obsidian" poné `obsidian: no`.
- `study/plan.md`, con todos los subtemas en `[ ]` y todos los temas en `[pendiente]`. **No escribas** las líneas de tiempo total, factor de ritmo y progreso: las calcula la app.
- `study/reviews.md` y `study/log.md`, vacíos y con sus encabezados.
- La carpeta `study/lecturas/`, vacía.

La app valida el plan cuando terminás: cada subtema necesita `(~N min)`, `Fuente:` y de 3 a 5 puntos clave separados por `;`.

## 5. Terminar
Terminá con una sola línea: `Plan listo: <cantidad de temas> temas y <cantidad de subtemas> subtemas.` No muestres el plan ni expliques el ciclo de estudio: la app lo muestra.

## Formatos

Respetá estos formatos al pie de la letra: la app los lee. Fechas en `AAAA-MM-DD`.

### `study/config.md`
```markdown
# <Unidad> — <Examen>

## Examen
- Fecha: 2027-03-15
- Formato: opción múltiple / desarrollo escrito / práctico / oral / mixto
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
- `<ruta>`: <tipo: resumen propio / teoría / práctica / examen anterior> — <notas>

## Notas
- <idioma, notación de la cátedra, qué le importa al profe…>
```
Si un dato no se sabe, escribí `—` (la fecha también: `- Fecha: —`).

### `study/plan.md`
```markdown
# Plan

## T1. <Tema> — [pendiente]
Quiz intermedio: —

- [ ] 1.1 <Subtema> (~12 min)
  - Fuente: `teoria/01-procesos.pdf` p. 3–8
  - Puntos clave: <afirmación 1>; <afirmación 2>; <afirmación 3>
- [ ] 1.2 <Subtema> (~10 min)
  - Fuente: `slides/procesos.pptx` diapositivas 12–20
  - Puntos clave: <afirmación 1>; <afirmación 2>; <afirmación 3>; <afirmación 4>

## T2. <Tema> — [pendiente]
Quiz intermedio: —

- [ ] 2.1 …

## Examen final
Estado: pendiente
```
- Los temas son `## T<n>. <Título> — [pendiente]` y los subtemas `- [ ] <tema>.<n> <Título> (~<minutos> min)`, sin sangría.
- Los puntos clave van en una sola línea, separados por `;`, y cada uno es una afirmación concreta, no un título.
- Si el material es tan corto que un subtema queda por debajo de 10 minutos, igual cortalo en ideas coherentes y anotá los minutos reales.

### `study/reviews.md`
```markdown
# Repasos

| id | concepto | subtema | prioridad | racha | próximo | último resultado |
|---|---|---|---|---|---|---|

## Aprendidos
| id | concepto | subtema | aprendido el |
|---|---|---|---|
```

### `study/log.md`
```markdown
# Historial

| fecha | actividad | alcance | resultado | calibración | tiempo |
|---|---|---|---|---|---|
```
