# Casos de uso — SmartTutor v1

Modelo de casos de uso derivado de la documentación existente:

| Fuente | Qué aporta |
|---|---|
| `ROADMAP.md` | Alcance v1 (solo Claude Code), funciones de la app, guard rails, futuro (campus MCP, otros agentes, nube) |
| `.vibe-wise/project-map.md` | Máquina de estados v2 del ciclo `next`, modelo de persistencia, ciclo de vida del proceso `claude -p`, decisiones de UI |
| `src/` (shell de UI con mocks) | Vistas Resumen / Lectura / Quiz / Calendario, Sidebar, TopBar, ChatPanel |
| `study-skills` (skills `init`, `next`, `quiz`, `exam`, `review`, `tutor`, `status`, `config`) | Comportamiento de referencia del ciclo de estudio y reglas de negocio (umbral, revancha, confianza, repaso espaciado) |

Archivos:

- `diagrama-casos-de-uso.puml` / `.svg` / `.png` — diagrama de v1.
- `diagrama-casos-de-uso-futuro.puml` / `.svg` / `.png` — casos fuera del alcance de v1.
- `fichas/` — una ficha por caso de uso de v1 (`CU-XX-nombre.md`), con la plantilla de la cátedra (`plantilla-CU.pdf`).
- `../backlog.md` — backlog del producto derivado de estos casos de uso (épicas, historias, spikes y orden de entrega).
- `plantilla-CU.pdf` — plantilla de especificación de casos de uso de Análisis de Sistemas de Información (UTN FRSF).

Para regenerar los diagramas: `java -jar plantuml.jar -tsvg -tpng docs/casos-de-uso/*.puml` (usa el layout ELK incluido en PlantUML, no requiere Graphviz).

## Límite del sistema

El sistema es **SmartTutor**: frontend (React) + backend (Rust/Tauri). Dentro del límite quedan, por lo tanto, la máquina de estados de la sesión y el **motor de estudio** (puerto a Rust de `study.py`): no son actores, son parte del sistema.

## Actores

| Actor | Tipo | Descripción |
|---|---|---|
| **Estudiante** | Principal, humano | Usuario de la app. Carga el material de cada examen (PDFs, slides, apuntes, exámenes viejos), que la app copia a una carpeta propia por unidad de estudio, y tiene Claude Code instalado con su propia sesión iniciada. |
| **Agente IA (Claude Code + smart-tutor-skills)** | Secundario, sistema externo | Proceso `claude -p` lanzado por el backend y comunicado por stdin/stdout (stream-json). Hace todo el trabajo no determinístico: clasificar el material, dividir en temas/subtemas, escribir lecturas, generar y corregir preguntas, re-explicar y hacer de tutor. No llama a `study.py` ni decide transiciones. |

Actores futuros (ver diagrama futuro): campus virtual Moodle (MCP de Moodle), otros agentes/modelos locales, servicio en la nube de SmartTutor.

## Catálogo de casos de uso (v1)

| ID | Caso de uso | Actor principal | Agente | Paquete | Prioridad | Complejidad |
|---|---|---|---|---|---|---|
| CU-01 | [Crear unidad de estudio](fichas/CU-01-crear-unidad-de-estudio.md) | Estudiante | (vía CU-02) | Unidades de estudio | Alta | Baja |
| CU-02 | [Inicializar plan de estudio](fichas/CU-02-inicializar-plan-de-estudio.md) | Estudiante | Sí | Unidades de estudio | Alta | Alta |
| CU-03 | [Configurar agente](fichas/CU-03-configurar-agente.md) | Estudiante | Sí | Configuración | Alta | Media |
| CU-04 | [Estudiar siguiente paso](fichas/CU-04-estudiar-siguiente-paso.md) | Estudiante | Sí | Estudio | Alta | Alta |
| CU-05 | [Realizar repasos espaciados](fichas/CU-05-realizar-repasos-espaciados.md) | Estudiante | Sí | Estudio | Alta | Media |
| CU-06 | [Estudiar subtema](fichas/CU-06-estudiar-subtema.md) | Estudiante | Sí | Estudio | Alta | Alta |
| CU-07 | [Rendir revancha](fichas/CU-07-rendir-revancha.md) | Estudiante | Sí | Estudio | Alta | Media |
| CU-08 | [Rendir quiz intermedio](fichas/CU-08-rendir-quiz-intermedio.md) | Estudiante | Sí | Estudio | Media | Media |
| CU-09 | [Rendir examen final](fichas/CU-09-rendir-examen-final.md) | Estudiante | Sí | Estudio | Media | Alta |
| CU-10 | [Realizar repaso dirigido](fichas/CU-10-realizar-repaso-dirigido.md) | Estudiante | Sí | Estudio | Media | Media |
| CU-11 | [Responder cuestionario](fichas/CU-11-responder-cuestionario.md) | — (incluido) | Sí | Estudio | Alta | Alta |
| CU-12 | [Practicar con quiz suelto](fichas/CU-12-practicar-con-quiz-suelto.md) | Estudiante | Sí | Estudio | Baja | Baja |
| CU-13 | [Pausar y reanudar estudio](fichas/CU-13-pausar-y-reanudar-estudio.md) | Estudiante | No | Estudio | Alta | Media |
| CU-14 | [Consultar al tutor](fichas/CU-14-consultar-al-tutor.md) | Estudiante | Sí | Tutor | Alta | Media |
| CU-15 | [Pedir pista](fichas/CU-15-pedir-pista.md) | Estudiante | Sí | Tutor | Media | Baja |
| CU-16 | [Consultar lectura](fichas/CU-16-consultar-lectura.md) | Estudiante | No | Unidades de estudio | Alta | Baja |
| CU-17 | [Consultar resumen de la unidad de estudio](fichas/CU-17-consultar-resumen-de-la-unidad-de-estudio.md) | Estudiante | No | Seguimiento | Alta | Media |
| CU-18 | [Consultar calendario](fichas/CU-18-consultar-calendario.md) | Estudiante | No | Seguimiento | Media | Baja |
| CU-19 | [Registrar fecha de examen](fichas/CU-19-registrar-fecha-de-examen.md) | Estudiante | No | Seguimiento | Media | Baja |

## Reglas de negocio

Reglas compartidas por todas las fichas; las fichas las citan como RN-xx en Observaciones.

| ID | Regla | Fuente |
|---|---|---|
| RN-01 | Todo lo determinístico (tiempos, factor de ritmo, progreso, puntajes, calibración, cola de repaso, fechas) lo calcula el Sistema; el Agente solo hace el trabajo no determinístico. | project-map: principio "deterministic work in code" |
| RN-02 | Cada unidad de estudio (carpeta) tiene exactamente una conversación con el Agente, reutilizada siempre (`--resume`). La crea la instancia de inicialización (CU-02); si la inicialización falla o se cancela, esa conversación se descarta. | project-map: Folder model; SPK-02 |
| RN-03 | Un proceso del Agente por `study:next`, vivo durante todo el paso. Las tareas del Agente fuera de un paso (inicialización, rehacer planificación) corren cada una en un proceso propio que termina con la tarea. El chat está disponible siempre dentro de una unidad de estudio y corre en un proceso propio sobre una copia de la conversación (`--fork-session`), en paralelo al paso: lo que se habla en el chat no vuelve a la conversación principal. Lo que el Estudiante pide en el chat que afecta el estudio llega al Sistema como una operación estandarizada (ver RN-14). | project-map: Agent process lifecycle (actualizado 2026-12-14) |
| RN-04 | El estado de la sesión se persiste al **final** de cada estado, cuando ya se conoce la transición (escritura atómica: temporal + rename). No se guarda nada dentro de un estado. | project-map: Persistence model |
| RN-05 | Si la app se cierra en medio de un estado, al volver se repite el estado completo. | project-map: State persistence rule |
| RN-06 | El JSON de estado tiene prioridad sobre los archivos de `study/` ante un conflicto. | project-map |
| RN-07 | El Agente no puede actuar fuera del alcance de la app (guard rails). [ABIERTO] mecanismo. | ROADMAP: Guard rails |
| RN-08 | Confianza de 4 niveles: 1 Adiviné, 2 Dudaba, 3 Bastante seguro, 4 Totalmente seguro. Una correcta con confianza 1 no cuenta para el umbral. | study-skills: quiz-protocol |
| RN-09 | Clasificación de respuestas: correcta 3–4 = sabido/dominado; correcta 1–2 = acierto frágil (a la cola); incorrecta 1–2 = error (a la cola); incorrecta 3–4 = error con falsa seguridad (a la cola, prioridad máxima). | study-skills: quiz-protocol |
| RN-10 | Umbral de aprobación del subtema: el de `config.md`, 80% por defecto, calculado solo con las preguntas del subtema actual. | study-skills: next |
| RN-11 | Repaso espaciado por concepto a 1 → 3 → 7 días, hasta acertarlo 3 veces seguidas. Un concepto avanza como máximo una vez por día. | study-skills: README, review |
| RN-12 | Mientras se responde un cuestionario la lectura no es visible y la navegación del Sidebar está bloqueada. | project-map: UI Design; `Sidebar.tsx` |
| RN-13 | Cada unidad de estudio vive en `~/SmartTutor/<id>/`, con un ID fijo. El material se copia ahí y el nombre visible se guarda en un archivo de metadatos: renombrar nunca cambia la carpeta ni la conversación. Esa carpeta es el directorio de trabajo del Agente. | project-map: Study unit storage |
| RN-14 | El chat se comunica con el estudio solo mediante operaciones estandarizadas que el Sistema valida y aplica; el agente del chat nunca actúa sobre la conversación principal. Primera operación: repasar un tema en el que el Estudiante no se siente seguro. Otras posibles: quiz suelto, marcar un tema como sabido, avisar un error en una respuesta. El catálogo crece con el uso. Las operaciones solo se aceptan cuando no hay un paso de estudio en curso; el Sistema las valida contra el estado de la máquina y rechaza las inválidas con un motivo (el Agente consulta el estado antes, para responder bien). Un repaso aceptado queda pendiente en el JSON de estado y el próximo `study:next` lo ejecuta antes que cualquier otra cosa; si hay varios, se ejecutan en orden, uno por `study:next`. Un pedido rechazado no se guarda. | Decisión del 2026-12-14 |

## Relaciones

- **include** (siempre ocurre): CU-01 → CU-02; CU-05, 06, 07, 08, 09, 10 y 12 → CU-11 (todos los cuestionarios comparten el protocolo pregunta + confianza + registro).
- **extend** (condicional, con la condición del punto de extensión):
  - CU-05, 06, 08 y 09 extienden CU-04: son las ramas de `INICIO` y `ELEGIR_PASO` de la máquina de estados.
  - CU-07 extiende CU-06 `[puntaje < umbral]`.
  - CU-13 extiende CU-06 `[el estudiante pausa]` (la pausa global aplica a los estados del subtema).
  - CU-10 extiende CU-09 `[acepta repaso]` (`OFRECER_REPASO`).
  - CU-15 extiende CU-11 `[no es examen final]`.
  - CU-19 extiende CU-18 `[edita fecha]`.

## Trazabilidad: máquina de estados v2 → casos de uso

| Estado / acción (project-map.md) | Caso de uso |
|---|---|
| `INICIO` → `REPASO` | CU-05 |
| `ELEGIR_PASO` (choice), retomar posición guardada | CU-04 |
| `SUBTEMA`: `PRETEST` → `LECTURA` → `RECUERDO_LIBRE` → `QUIZ` | CU-06 (+ CU-11) |
| `REEXPLICACION` → `REVANCHA` → `DECISION_DEUDA` | CU-07 |
| `QUIZ_INTERMEDIO` | CU-08 |
| `EXAMEN_FINAL` → `CORRECCION` → `OFRECER_REPASO` | CU-09 → CU-10 |
| `RESUMEN` → ¿seguir? | CU-04 |
| Global `PAUSADO` | CU-13 |
| Tutor ortogonal / pista en quiz | CU-14 / CU-15 |

## Trazabilidad: comandos de study-skills → casos de uso

| Comando | En SmartTutor |
|---|---|
| `/study:init` | CU-01, CU-02 |
| `/study:next` | CU-04 (y sus extensiones) |
| `/study:tutor` | CU-14 |
| `/study:quiz` | CU-12 |
| `/study:exam` | CU-09 (incluye el modo diagnóstico como flujo alternativo) |
| `/study:review` | CU-10 |
| `/study:status` | CU-17 (lo calcula el backend, no el agente) |
| `/study:config` | No aplica: la integración con Obsidian la reemplaza la propia app. CU-03 configura el agente. |

## Decisiones abiertas que afectan a los casos de uso

Tomadas de "Unknowns" y "Open" en `.vibe-wise/project-map.md`. Las fichas las marcan con **[ABIERTO]**:

1. Punto de entrada en la UI para iniciar `study:next` (se quitó el botón "Siguiente paso" de la TopBar) — CU-04.
2. ~~Qué proceso del agente ejecuta `init`~~ — resuelto el 2026-12-08 (SPK-02): instancia propia que crea la conversación de la unidad de estudio. Ver CU-02.
3. Señal de "lectura lista" (eventos de herramientas en stdout vs. file watcher) — CU-06.
4. Formato JSON de preguntas/respuestas entre agente y backend — CU-11.
5. Mecanismo concreto de guard rails — CU-14 y todos los que usan al agente.
6. Punto de entrada para el quiz suelto y el examen diagnóstico — CU-12, CU-09.
7. Dónde se edita la fecha de examen (hoy vive en `study/config.md`, la escribe `init`) — CU-19.
8. Si el quiz que se repite después de "releer" vuelve a tener revancha — CU-07.
9. Cómo se distingue un pedido de pista de una consulta de teoría durante el quiz — CU-15.
10. Alcance de la búsqueda del Sidebar (solo títulos o también contenido) — CU-16.
11. ~~Cómo se instala o empaqueta study-skills~~ — resuelto el 2026-12-08 (SPK-11): fork `smart-tutor-skills` empaquetado con la app y cargado con `--plugin-dir`. Ver CU-03.
12. Si "Rehacer planificación" regenera el plan entero o agrega el material nuevo sin tocar estados ni resultados — CU-02.
13. Si se puede importar una carpeta que ya tiene `study/` de study-skills — CU-01.

Los nombres de controles que todavía no existen en el shell de UI ("Agregar unidad de estudio", "Estudiar", "Pausar", "Practicar", etc.) son propuestas y están señalados en las Observaciones de cada ficha.

## Casos fuera de alcance (v1)

Ver `diagrama-casos-de-uso-futuro`. Sin ficha completa hasta que entren al alcance:

| ID | Caso de uso | Fuente |
|---|---|---|
| CU-F1 | Importar material desde el campus | ROADMAP: MCP de Moodle (contenidos y descarga) |
| CU-F2 | Consultar fechas de parciales en el campus | ROADMAP: MCP de Moodle (fechas de parciales) |
| CU-F3 | Elegir agente o modelo | ROADMAP: Codex, modelos locales, MCP de la app |
| CU-F4 | Sincronizar unidades de estudio en la nube | ROADMAP largo plazo: 10 GB por cuenta |
| CU-F5 | Gestionar suscripción al modelo hospedado | ROADMAP largo plazo: 5 a 10 USD/mes |
