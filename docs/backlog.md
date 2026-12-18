# Backlog del producto — SmartTutor v1

Backlog derivado de los casos de uso de `docs/casos-de-uso/` (fichas CU-01 a CU-19), de las decisiones de diseño de `.vibe-wise/project-map.md` y del alcance de `ROADMAP.md`.

Es una **propuesta para revisar**: el orden, las estimaciones y la división de historias son sugerencias, no decisiones tomadas.

## Convenciones

| Elemento | Formato | Origen |
|---|---|---|
| Épica | `EP-xx` | Un paquete del diagrama de casos de uso, más una épica técnica |
| Historia de usuario | `HU-xx` | Uno o más pasos o flujos de una ficha de caso de uso |
| Habilitador técnico | `TEC-xx` | Componentes del backend definidos en `project-map.md` que necesitan varias historias |
| Spike | `SPK-xx` | Una decisión marcada `[ABIERTO]` en el README de casos de uso |

- **Prioridad:** Alta / Media / Baja, la misma de la ficha del caso de uso.
- **Estimación:** puntos de historia (Fibonacci: 1, 2, 3, 5, 8, 13). Son una estimación inicial basada en la complejidad de la ficha; recalibrar después de la primera iteración.
- **Criterios de aceptación:** salen de los flujos de la ficha; entre paréntesis se cita el paso (por ejemplo, `CU-06 p.13`). Las reglas de negocio `RN-xx` son las del README de casos de uso.
- Los nombres de botones que no existen en el shell de UI ("Agregar unidad de estudio", "Estudiar", "Pausar", "Practicar", etc.) son propuestas, igual que en las fichas.
- Una historia está **terminada** cuando cumple sus criterios de aceptación, `npm run build` pasa, el comportamiento se probó en la app de escritorio y el estado persistido sobrevive a cerrar y reabrir la app (cuando aplica RN-04 / RN-05).

## Resumen

| Épica | Nombre | Casos de uso | Historias | Puntos |
|---|---|---|---|---|
| EP-00 | Plataforma y motor de estudio | — (habilitadores) | TEC-01 a TEC-09 | 52 |
| EP-01 | Configuración | CU-03 | HU-01 a HU-02 | 4 |
| EP-02 | Unidades de estudio | CU-01, CU-02, CU-16 | HU-03 a HU-09 | 23 |
| EP-03 | Estudio | CU-04 a CU-13 | HU-10 a HU-31 | 75 |
| EP-04 | Tutor | CU-14, CU-15 | HU-32 a HU-34 | 10 |
| EP-05 | Seguimiento | CU-17, CU-18, CU-19 | HU-35 a HU-40 | 15 |
| — | Spikes de decisiones abiertas | — | SPK-01 a SPK-13 | timebox |
| **Total** | | **19 CU** | **9 TEC + 40 HU** | **179** |

## Orden sugerido de entrega

El criterio es tener lo antes posible **un subtema estudiable de punta a punta**, que es el núcleo del producto, y después sumar el resto del ciclo.

| Iteración | Objetivo | Contenido | Puntos |
|---|---|---|---|
| 1 | Hablar con el agente y tener una unidad de estudio | SPK-02, SPK-11, TEC-01, TEC-02, TEC-05, HU-01, HU-02, HU-03, HU-04, HU-05 | 26 |
| 2 | Plan de estudio y lectura | SPK-10, SPK-12, SPK-13, TEC-03, HU-06, HU-07, HU-08, HU-09 | 22 |
| 3 | Motor, máquina de estados y cuestionarios | SPK-01, SPK-04, TEC-04, TEC-06, TEC-07, HU-22 | 31 |
| 4 | Un subtema completo | SPK-03, HU-10, HU-13, HU-14, HU-15, HU-16, HU-17, HU-23, HU-24, HU-25 | 29 |
| 5 | Ciclo de estudio diario | SPK-08, HU-11, HU-12, HU-18, HU-19, HU-20, HU-21, HU-26 | 23 |
| 6 | Tutor y seguimiento | SPK-05, SPK-09, TEC-08, HU-32, HU-33, HU-34, HU-35, HU-36, HU-37, HU-38 | 24 |
| 7 | Cierre del plan | SPK-06, SPK-07, HU-27, HU-28, HU-29, HU-30, HU-31, HU-39, HU-40 | 22 |

Cada spike está en la misma iteración que lo que bloquea, o antes. Los puntos no incluyen los spikes (van por timebox). La iteración 3 no entrega nada visible por sí sola: es el costo de tener el motor y la máquina de estados en Rust antes del primer subtema.

## Matriz de trazabilidad: casos de uso → historias

| Caso de uso | Historias |
|---|---|
| CU-01 Crear unidad de estudio | HU-03, HU-04, HU-05 |
| CU-02 Inicializar plan de estudio | HU-06, HU-07 |
| CU-03 Configurar agente | HU-01, HU-02 |
| CU-04 Estudiar siguiente paso | HU-10, HU-11, HU-12 |
| CU-05 Realizar repasos espaciados | HU-18 |
| CU-06 Estudiar subtema | HU-13, HU-14, HU-15, HU-16, HU-17 |
| CU-07 Rendir revancha | HU-19, HU-20 |
| CU-08 Rendir quiz intermedio | HU-21 |
| CU-09 Rendir examen final | HU-27, HU-28 |
| CU-10 Realizar repaso dirigido | HU-29, HU-30 |
| CU-11 Responder cuestionario | HU-22, HU-23, HU-24, HU-25 |
| CU-12 Practicar con quiz suelto | HU-31 |
| CU-13 Pausar y reanudar estudio | HU-26 |
| CU-14 Consultar al tutor | HU-32, HU-33 |
| CU-15 Pedir pista | HU-34 |
| CU-16 Consultar lectura | HU-08, HU-09 |
| CU-17 Consultar resumen de la unidad de estudio | HU-35, HU-36, HU-37 |
| CU-18 Consultar calendario | HU-38, HU-39 |
| CU-19 Registrar fecha de examen | HU-40 |

---

## EP-00 Plataforma y motor de estudio

Habilitadores del backend en Rust que usan varias historias. Salen de "Components" en `project-map.md`. No tienen caso de uso propio porque quedan dentro del límite del sistema.

### TEC-01 Gestión del proceso del agente
**Prioridad:** Alta · **Estimación:** 8 · **Depende de:** SPK-02

Lanzar y administrar `claude -p` desde el backend.

- [x] Lanza `claude -p` en la carpeta de la unidad de estudio (`~/SmartTutor/<id>/`, RN-13) y se comunica por stdin/stdout con stream-json, sin HTTP.
- [x] Cada instancia se lanza con `--plugin-dir` apuntando a `smart-tutor-skills`, empaquetado como recurso de la app (SPK-11). La invocación de las skills por su nombre completo (`smart-tutor-skills:<skill>`) se hace en cada historia que las usa; empaquetar el fork como recurso queda pendiente.
- [x] La inicialización corre en una instancia propia que crea la conversación de la unidad de estudio con un ID nuevo y termina con la inicialización. Si falla o se cancela, el ID no se guarda y la conversación queda descartada: nunca se retoma y no se borra nada del almacenamiento del agente (SPK-02, RN-02).
- [x] Después reutiliza siempre esa conversación con `--resume` (RN-02). Guardar el ID en los metadatos es parte de HU-03 y HU-05.
- [x] Un proceso por paso de estudio, vivo durante todo el paso. Las tareas fuera de un paso (inicialización, rehacer planificación) corren cada una en un proceso propio que termina con la tarea; no hay proceso general (RN-03). Una unidad de estudio tiene como máximo un agente activo (`ErrorApp::Ocupado`).
- [x] Permite detener una respuesta en curso sin terminar el proceso del paso (CU-14 p.5 alt.). Verificado con el CLI real: `control_request` de tipo `interrupt`; el proceso sigue respondiendo.
- [x] Reenvía al frontend la salida a medida que llega: la traza de razonamiento durante la inicialización y las respuestas en vivo. Verificado con Claude Code 2.1.346: el razonamiento llega **resumido** solo si se lanza con `--settings '{"showThinkingSummaries":true}'`; sin ese ajuste llega vacío. El resumen llega en inglés.
- [x] Se prueba si `--setting-sources` sin `user` oculta los plugins instalados por el Estudiante sin romper su login; si funciona, se pasa a SPK-05. Verificado el 2026-12-14 con `--setting-sources project,local`: el login funciona y se ocultan los plugins, los servidores MCP y la mayoría de las skills del usuario. Pasa a SPK-05.
- [x] Detecta si el proceso termina con error y lo informa al frontend para ofrecer "Reintentar" (`ErrorApp::SinSesion`, `Agente`, `NoEncontrado`).

Implementado en `src-tauri/src/agente/` con el patrón Adapter, para sumar otros agentes (agy, Codex, opencode) sin tocar el resto del backend:

- `mod.rs` define la interfaz común: `AdaptadorAgente::lanzar`, `Agente` (enviar, detener, terminar), `EventoAgente` y `TipoAgente`.
- `proceso.rs` es la base reutilizable para los CLI que hablan por stdin/stdout. El proceso corre en su propio grupo y se termina con SIGTERM y, si hace falta, SIGKILL, para no dejar subprocesos huérfanos.
- `claude_code.rs` es el adaptador de Claude Code.
- `gestor.rs` (`GestorAgentes`) aplica la política de procesos con cualquier adaptador. Se registra como estado de Tauri y cierra todos los agentes al salir de la app.

### TEC-02 Capa de IPC entre el frontend y el backend
**Prioridad:** Alta · **Estimación:** 3

- [x] Los componentes acceden al backend solo a través de `src/api/`, sin llamar a `invoke` directamente (convención de `src/api/index.ts`).
- [x] Se usan commands para pedidos, channels para el streaming del agente y events para los cambios de estado.
- [ ] Los mocks de `src/mocks/studyData.ts` se reemplazan por datos del backend a medida que cada historia los necesita.

Implementado con `tauri-specta`, con las versiones fijadas porque todavía está en RC. Genera `src/api/bindings.ts` a partir de los commands y events de Rust (`src-tauri/src/ipc.rs`). El archivo se regenera con `cargo test` y al arrancar en desarrollo. Los commands que pueden fallar devuelven `Result<T, ErrorApp>`, que en TS llega como `{ status: "ok" | "error" }`. Los componentes importan solo `src/api/index.ts`, nunca `bindings.ts`. El tercer criterio queda abierto: los mocks se reemplazan en cada historia.

### TEC-03 Lectura y escritura de los archivos de `study/`
**Prioridad:** Alta · **Estimación:** 5

- [x] Lee y escribe `config.md`, `plan.md`, `reviews.md` y `log.md` con el formato de study-skills, para que las carpetas sigan siendo compatibles. Se mantiene Markdown y no JSON porque gasta menos tokens del agente (decisión del Estudiante, 2026-12-15).
- [x] Interpreta los estados de subtema `[ ]`, `[~]`, `[x]` y `[!]`, y los resultados y tiempos anotados en `plan.md`.
- [x] Los archivos los escriben solo el agente y la app: se leen enteros, se validan estricto y se reescriben enteros en el formato canónico, con escritura atómica. No se vigila la carpeta ni se guardan copias de respaldo (decisión del Estudiante, 2026-12-15).
- [x] Después de cada paso de `study:next`, la app relee y valida los cuatro archivos; cada error dice archivo, línea y qué está mal (decisión del Estudiante, 2026-12-15). Qué hacer si falla (un reintento del agente y después avisar) se implementa en HU-10.
- [ ] Ante un conflicto con el JSON de estado, gana el JSON (RN-06). Pasa a TEC-06: el JSON de estado de la sesión todavía no existe.

### TEC-04 Motor de estudio en Rust
**Prioridad:** Alta · **Estimación:** 13 · **Depende de:** TEC-03

Puerto de `scripts/study.py` de study-skills. El agente no lo llama (RN-01).

- [ ] Reloj por subtema: start, pause, resume y close, con inicio, minutos pausados y momento de inicio de la pausa.
- [ ] Factor de ritmo y tiempo restante estimado.
- [ ] Puntaje del quiz con RN-08 (una correcta con confianza 1 no cuenta) y calibración por nivel de confianza.
- [ ] Cola de repaso: alta por clasificación (RN-09), review-update, intervalos de 1, 3 y 7 días, aprendido con 3 aciertos seguidos y un avance por día como máximo (RN-11).
- [ ] Conceptos vencidos (due), ordenados por prioridad, y cantidad de repasos que vencen por día.
- [ ] Progreso de la unidad de estudio y filas del log.
- [ ] Tests unitarios que comparan sus resultados con los de `study.py` para las mismas entradas.

### TEC-05 Persistencia del estado de la sesión
**Prioridad:** Alta · **Estimación:** 5

- [ ] El estado se guarda como JSON al **final** de cada estado, cuando ya se conoce la transición; nunca a mitad de un estado (RN-04).
- [x] La escritura es atómica: archivo temporal y rename.
- [ ] Si la app se cierra a mitad de un estado, al volver ese estado se repite completo (RN-05).

Módulo implementado en `src-tauri/src/persistencia.rs`: es genérico y no conoce los estados. Lo llama la máquina de estados (TEC-06), que define la estructura del estado. El archivo es `<unidad>/.smarttutor/estado.json` y lleva un campo `version`. La copia se fuerza a disco antes del rename. Al cargar, una copia sobrante se borra, si no hay archivo se empieza en INICIO y un archivo corrupto o de una versión desconocida se conserva con otro nombre y también se empieza en INICIO. El primer y el tercer criterio se completan cuando TEC-06 llame al módulo.

### TEC-06 Máquina de estados de la sesión
**Prioridad:** Alta · **Estimación:** 8 · **Depende de:** TEC-04, TEC-05

Modela el ciclo `next` de la máquina de estados v2 de `project-map.md`.

- [ ] Estados INICIO, REPASO, ELEGIR_PASO, SUBTEMA (PRETEST, LECTURA, RECUERDO_LIBRE, QUIZ), REEXPLICACION, REVANCHA, DECISION_DEUDA, QUIZ_INTERMEDIO, EXAMEN_FINAL, CORRECCION, OFRECER_REPASO, REPASO_PEDIDO, RESUMEN y el estado global PAUSADO.
- [ ] ELEGIR_PASO ejecuta primero los repasos pedidos desde el chat que estén pendientes, en orden y uno por `study:next`. Las operaciones del chat solo se aceptan si no hay un paso en curso (RN-14).
- [ ] Las transiciones salen de un archivo de transiciones estático; el agente no las genera ni las modifica.
- [ ] Las guardas (umbral, revancha 2/3, repasos vencidos > 0, tema completo, todo cerrado) las evalúa el backend con datos del motor.
- [ ] Tests de transición para cada rama de ELEGIR_PASO y del subtema.

### TEC-07 Protocolo de preguntas entre el agente y el backend
**Prioridad:** Alta · **Estimación:** 5 · **Depende de:** SPK-04

- [ ] Las preguntas llegan del agente con tipo (opción múltiple, respuesta corta, desarrollo), opciones, respuesta correcta, concepto, subtema y explicación de cada distractor.
- [ ] El backend valida el formato y, si es inválido, vuelve a pedir la tanda.
- [ ] Las respuestas de texto se envían al agente para corregir y vuelven con un puntaje y una explicación.

### TEC-08 Guard rails del agente
**Prioridad:** Alta · **Estimación:** 3 · **Depende de:** SPK-05

- [ ] El agente solo puede actuar dentro de la carpeta de la unidad de estudio y con las herramientas que la app habilita (RN-07).
- [ ] Una consulta fuera del alcance recibe un rechazo (CU-14 p.4).

### TEC-09 Transiciones y animaciones de la interfaz
**Prioridad:** Baja · **Estimación:** 2 · **Depende de:** —

Pedido del Estudiante (2026-12-14): animaciones simples en toda la app, que no sean invasivas pero hagan más suaves las transiciones.

- [x] Los cambios de vista, la apertura y el cierre de modales, los grupos del Sidebar y los estados hover y activo tienen transiciones cortas y sutiles.
- [x] Las acciones que abren un modal hacen un morph del botón al modal, y al cerrarlo vuelve al botón (decisión del Estudiante, 2026-12-15).
- [x] Las animaciones usan Motion (decisión del Estudiante, 2026-12-15).
- [x] Con "Reducir movimiento" activado en el sistema, las animaciones se desactivan.

### TEC-10 Modo oscuro
**Prioridad:** Media · **Estimación:** 3 · **Depende de:** —

Pedido del Estudiante (2026-12-15): la interfaz clara cansa la vista de noche.

- [ ] Toda la interfaz tiene una versión oscura: Sidebar, TopBar, paneles, modales, chat y calendario.
- [ ] Las lecturas también: código (tema oscuro de Shiki), diagramas Mermaid, fórmulas KaTeX, callouts y tablas.
- [ ] Se respeta el contraste mínimo de lectura en los dos temas.
- [ ] A definir con el Estudiante: si sigue la apariencia del sistema, si tiene un selector manual en Configuración, o ambos.

---

## EP-01 Configuración

### HU-01 Detectar Claude Code y verificar la sesión
**CU:** CU-03 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** TEC-01

Como Estudiante, quiero que la app detecte mi Claude Code y mi sesión iniciada, para usar mi propia cuenta sin cargar credenciales.

- [x] Al primer inicio, la app busca el ejecutable en las rutas habituales (CU-03 p.2).
- [x] Si no lo encuentra, muestra "No se encontró Claude Code" con instrucciones y permite indicar la ruta (CU-03 p.2 alt.).
- [x] Una invocación de prueba verifica la sesión; sin sesión, pide iniciarla desde la terminal y ofrece "Reintentar" (CU-03 p.4 alt.).
- [x] La app nunca pide ni guarda credenciales.
- [x] La ruta válida queda guardada y se muestra "Agente listo: Claude Code".

> **Notas de implementación (2026-12-14):**
> - Al abrir la app se ve una pantalla de carga con el logo animado y "Preparando entorno...". Mientras tanto se carga la configuración y se verifica el agente guardado. En el primer arranque, si encuentra Claude Code con la sesión iniciada, lo conecta solo.
> - Configuración se abre con el engranaje abajo a la izquierda del Sidebar. Lista los agentes soportados en filas `[LOGO, NOMBRE … [CONECTAR]]`; ya conectado, la fila muestra `[modelo ▾] [DESCONECTAR]`. El modelo se pasa al agente con `--model`.
> - La verificación usa `claude auth status --json` y solo lee `loggedIn`: no consume uso de la cuenta. La detección consulta la shell de login del usuario y después las rutas de instalación conocidas.
> - Detectar y verificar son parte del adaptador (`AdaptadorAgente::detectar` y `verificar`), así cada agente futuro trae su propia forma de hacerlo.
> - La configuración se guarda en `config.json`, en la carpeta de configuración de la app, con la escritura atómica de TEC-05. Contiene el agente, la ruta y el modelo; nunca credenciales.

### HU-02 Degradar sin agente
**CU:** CU-03 · **Prioridad:** Alta · **Estimación:** 1 · **Depende de:** HU-01

Como Estudiante, quiero poder seguir usando la app aunque el agente no esté disponible.

- [x] Sin agente, se deshabilitan las acciones que lo requieren; lectura, resumen y calendario siguen disponibles (CU-03 postcondición de fracaso).

> **Cierre (2026-12-15):** el chat y el quiz se ven en gris, con un modal chico que lleva a Configuración para conectar un proveedor (componente `RequiereAgente`). "Agregar unidad" e "Inicializar plan" abren ese mismo modal. Lectura, panel de la unidad y Calendario siguen disponibles.
- [x] No se verifica study-skills: `smart-tutor-skills` viene empaquetado con la app (SPK-11).

---

## EP-02 Unidades de estudio

### HU-03 Agregar una unidad de estudio con su material
**CU:** CU-01 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** TEC-02

Como Estudiante, quiero agregar una unidad de estudio cargando mi material, para preparar cada examen por separado.

- [x] "Agregar unidad de estudio" abre un formulario con Nombre, Tipo (Materia, Tema, Unidad temática, Otro; opcional y solo descriptivo), Fecha del examen (opcional, desde hoy) y un área para arrastrar y soltar archivos con "Elegir archivos" (CU-01 p.1–2).
- [x] Hace falta al menos un archivo y solo se aceptan tipos de estudio (`.pdf`, `.pptx`, `.key`, `.docx`, `.md`, `.tex`, `.txt`, `.ipynb` o código); los rechazados se listan con "Quitar y continuar" y "Volver" (CU-01 p.4 alt.).
- [x] "Cargar material" crea `~/SmartTutor/<id>/` con un ID fijo, copia los archivos tal como se soltaron y guarda nombre, tipo y fecha en el archivo de metadatos (CU-01 p.5, RN-13).
- [x] Si la copia falla, se borra la carpeta creada y se muestra "No se pudo copiar el material" (CU-01 p.5 alt.).
- [x] Al terminar la copia arranca la inicialización del plan (CU-01 p.6). Se implementó con HU-06.

> **Notas de implementación (2026-12-14, junto con HU-04 y HU-05):**
> - "Agregar unidad de estudio" es un "+" al lado del título de la sección en el Sidebar y abre un modal centrado. Sin agente conectado, el "+" muestra el modal "Conectá un proveedor".
> - El ID tiene la forma `u-xxxxxxxx` (8 caracteres hexadecimales al azar); la carpeta se crea con `create_dir`, que falla si ya existe, así que dos unidades nunca la comparten.
> - Los metadatos van en `<unidad>/.smarttutor/unidad.json` (nombre, tipo, fecha del examen, fecha de creación e `id_conversacion`, vacío hasta HU-06), con la escritura atómica de TEC-05.
> - Se pueden soltar archivos y carpetas: las carpetas conservan su estructura y se omiten los archivos ocultos y los enlaces. Si dos archivos sueltos tienen el mismo nombre, el segundo queda como `nombre (2).ext`.
> - El backend vuelve a validar nombre, fecha, tipos y rutas: la UI solo avisa antes.

### HU-04 Nombrar la unidad de estudio
**CU:** CU-01 · **Prioridad:** Alta · **Estimación:** 1 · **Depende de:** HU-03

- [x] El nombre es obligatorio, de hasta 80 caracteres y no puede repetirse (CU-01 p.2 y p.4).
- [x] El nombre se guarda en el archivo de metadatos, no en el nombre de la carpeta (RN-13).
- [x] Un nombre inválido muestra "Ingresá un nombre que no use otra unidad de estudio".

### HU-05 Ver las unidades de estudio en el Sidebar
**CU:** CU-01 · **Prioridad:** Alta · **Estimación:** 2 · **Depende de:** HU-03

- [x] Cada unidad de estudio aparece dentro de "Unidades de estudio" con su "Resumen" y sus lecturas (CU-01 p.7).
- [x] La app muestra el ID de cada unidad de estudio para poder ubicar su carpeta (RN-13).
- [x] Una unidad de estudio sin plan muestra en su Resumen el botón "Inicializar plan".
- [x] Las unidades de estudio persisten entre sesiones de la app, a partir de los metadatos de cada carpeta de `~/SmartTutor/`.

### HU-06 Generar el plan de estudio con el agente
**CU:** CU-02 · **Prioridad:** Alta · **Estimación:** 8 · **Depende de:** TEC-01, TEC-03, SPK-02

Como Estudiante, quiero que el agente arme un plan de temas y subtemas con mi material, para no tener que organizarlo a mano.

- [x] La inicialización corre en una instancia propia del agente, que crea la conversación de la unidad de estudio (CU-02 p.2).
- [x] Durante la inicialización se ve una página propia, sin panel Tutor, con la traza de razonamiento del agente; si no llega razonamiento, se muestra "El agente está trabajando…" (CU-02 p.3).
- [x] El Estudiante responde, como un cuestionario de la app y en una sola tanda, lo que el agente no pudo inferir: fecha del examen (solo si no se cargó al crear la unidad de estudio), formato, temas que entran y fuente principal si hay varias (CU-02 p.6).
- [x] Se generan `study/config.md` y `study/plan.md`, con subtemas de 10 a 15 min y fuente, tiempo y 3 a 5 puntos clave cada uno (CU-02 p.8–9).
- [x] Si el plan es inválido, se descarta la conversación y se muestra "No se pudo generar el plan" con "Reintentar" (CU-02 p.10 alt.).
- [x] "Cancelar" termina la instancia sin escribir el plan y descarta la conversación creada.
- [x] Al terminar se abre el Resumen con el plan y la fecha aparece en el calendario.

> **Notas de implementación (2026-12-14):**
> - Las skills viven en `src-tauri/resources/smart-tutor-skills/` (fork de study-skills, empaquetado como recurso). La skill `init` no usa Obsidian, no corre `study.py` ni AskUserQuestion, y trae los formatos de `study/` adentro, porque en modo `-p` el agente no puede leer fuera de la carpeta de la unidad.
> - El agente pide datos terminando su respuesta con un bloque ` ```smarttutor-preguntas ` en JSON (fecha, opciones con "Otra" o texto). La app las muestra una por pantalla y le manda las respuestas como el siguiente mensaje.
> - El agente se lanza con `--permission-mode acceptEdits`: acepta sin preguntar solo las ediciones dentro de la carpeta de la unidad.
> - La validación exige al menos un tema, y en cada subtema `(~N min)`, `Fuente:` y de 3 a 5 puntos clave. El tiempo total usa la estimación inicial de study-skills (lectura + 8 min por subtema, 10 por quiz intermedio y 30 de examen); TEC-04 la ajusta con el ritmo real.
> - Si no se cargó la fecha al crear la unidad, se toma la de `config.md`. El Calendario muestra las fechas de examen de las unidades, con navegación por meses.
> - La conversación se descarta no guardando su ID. Un `study/` que quedó de una inicialización interrumpida se borra al volver a empezar.
> - El Sidebar se bloquea mientras se arma el plan.

### HU-07 Rehacer la planificación con material nuevo
**CU:** CU-02 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-06, SPK-12, SPK-13

Como Estudiante, quiero sumar material nuevo sin perder lo que ya estudié.

- [ ] "Rehacer planificación" incorpora el material nuevo según lo que se decida en SPK-12: regenerar el plan o agregar temas sin tocar estados ni resultados (CU-02 p.4 alt.).
- [ ] Importar una carpeta con un `study/` previo de study-skills, según lo que se decida en SPK-13 (CU-01 obs.).
- [ ] Se muestran los datos del examen precargados para corregirlos si cambiaron.

### HU-08 Leer una lectura desde el Sidebar
**CU:** CU-16 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** TEC-03

Como Estudiante, quiero releer cualquier lectura ya generada, para repasar cuando quiera.

- [x] Cada lectura generada se lista con id, título y un ícono de estado: check verde (aprobado), x roja (con deuda) o "…" azul (en curso). El ícono va solo, sin círculo, con un resplandor suave de su color (CU-16 p.1; decisión del Estudiante, 2026-12-15).
- [x] Los temas son rótulos, no carpetas: las lecturas van todas en un mismo nivel de sangría y los títulos largos se cortan con un tooltip, para no tener scroll horizontal. Los temas sin lecturas generadas no aparecen (decisión del Estudiante, 2026-12-15).
- [x] Las lecturas no generadas (pendientes) no aparecen en el árbol; solo se ven en el Plan, con "-" azul, y no se pueden abrir (reemplaza CU-16 p.2 alt.; decisión del Estudiante, 2026-12-15).
- [x] Al clickear la unidad se abre su panel con las pestañas Inicio, Plan (todo list) e Historial (decisión del Estudiante, 2026-12-15). Inicio muestra las cuatro tarjetas del boceto (HU-35, con valores provisorios hasta TEC-04), Siguiente paso, Factor de ritmo (flecha de tendencia y tip con el tiempo de la última lección) y Por tema (anillo de avance y puntaje del quiz intermedio sobre 100, verde desde 60 y rojo por debajo). El gráfico de tiempo de estudio va en Historial (decisiones del Estudiante, 2026-12-16).
- [x] La lectura se renderiza desde Markdown y se actualiza el breadcrumb; el estado, el tema, los puntajes, las fechas, el tiempo y la fuente se muestran en una sola tarjeta con íconos, entre el título y el texto (CU-16 p.3; decisión del Estudiante, 2026-12-15).
- [x] La lectura admite Markdown con GFM, LaTeX (KaTeX, con química mhchem), Mermaid, código con colores, callouts de Obsidian y resaltado `==…==` (Streamdown; decisión del Estudiante, 2026-12-15). Tablas, código y diagramas se muestran sin marco ni botones de copiar, descargar o pantalla completa.
- [x] Cerrado, el chat del tutor es una pestaña abajo a la derecha, como las de un navegador; se abre con un clic o ⌘J y se recuerda si quedó abierto. Con la zona de contenido de 1240 px o más, abierto es una columna a la derecha y el contenido se corre para dejarle lugar. Por debajo, es un panel que crece hacia arriba: desde la barra de arriba se arrastra y queda flotante dentro de la app, y el ícono de arrastre pasa a ser una X que lo devuelve a su esquina, cerrado. Al cambiar de unidad o de forma vuelve a su esquina (decisiones del Estudiante, 2026-12-15 y 2026-12-16). La mascota del tutor queda pendiente de diseño.
- [x] Durante un cuestionario el Sidebar está bloqueado (RN-12).

### HU-09 Buscar unidades de estudio y lecturas
**CU:** CU-16 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-08, SPK-10

- [ ] "Buscar" (⌘K) filtra unidades de estudio y lecturas por título (CU-16 p.1 alt.).
- [ ] Al elegir un resultado se abre la lectura.

---

## EP-03 Estudio

### HU-10 Iniciar una sesión de estudio
**CU:** CU-04 · **Prioridad:** Alta · **Estimación:** 5 · **Depende de:** TEC-06, SPK-01

Como Estudiante, quiero presionar un solo botón y que la app sepa qué me toca estudiar.

- [ ] "Estudiar" lanza el proceso del paso con `--resume` y muestra un indicador de carga (CU-04 p.1–2).
- [ ] La TopBar muestra el progreso (hecho, total, restante) y los repasos de hoy (CU-04 p.3).
- [ ] El paso se elige con el orden de la ficha: estado guardado, quiz intermedio, subtema pendiente, examen final, plan terminado (CU-04 p.6).
- [ ] Con el plan terminado se informa y se sugiere un repaso dirigido (CU-04 p.6 alt.).
- [ ] No se puede iniciar un paso si ya hay otro en curso en la unidad de estudio.

### HU-11 Ver el resumen del paso y decidir si sigo
**CU:** CU-04 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-10, TEC-04

- [ ] Al cerrar un paso se muestran el puntaje, el avance de progreso del paso, el tiempo real y el estimado, el factor de ritmo y el siguiente paso con su duración (CU-04 p.8).
- [ ] "Seguir" cierra el proceso del paso y abre uno nuevo; "Terminar por hoy" lo cierra (CU-04 p.9–10).
- [ ] La app no sugiere días ni ritmo de estudio.

### HU-12 Retomar donde dejé después de cerrar la app
**CU:** CU-04 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-10, TEC-05

- [ ] Si la app se cerró a mitad de un paso, el próximo "Estudiar" retoma el último estado y lo repite completo (CU-04 exc., RN-05).
- [ ] Si el agente se cae, se ofrece "Reintentar", que relanza con `--resume` y repite el estado.

### HU-13 Pretest del subtema
**CU:** CU-06 · **Prioridad:** Alta · **Estimación:** 2 · **Depende de:** HU-22

Como Estudiante, quiero responder unas preguntas antes de leer, para saber qué buscar en la lectura.

- [ ] Al empezar, el subtema pasa a `[~]` y arranca el reloj (CU-06 p.2).
- [ ] 2 o 3 preguntas de opción múltiple, sin confianza, con feedback ✅/❌ y sin explicación (CU-06 p.3–4).
- [ ] El pretest no carga nada en la cola de repaso.

### HU-14 Lectura generada del subtema
**CU:** CU-06 · **Prioridad:** Alta · **Estimación:** 5 · **Depende de:** HU-13, SPK-03

- [ ] Si la lectura no existe, el agente la escribe en `study/lecturas/<id> - <título>.md` mientras se ve un indicador de carga (CU-06 p.5).
- [ ] La lectura empieza con "Mientras leés, buscá:" y las preguntas del pretest reformuladas (CU-06 p.6).
- [ ] La lectura aparece en el Sidebar como "en curso".
- [ ] "Terminé de leer" pasa al recuerdo libre (CU-06 p.7).
- [ ] Opción de estudiar del material original: se indica archivo y páginas (CU-06 p.6 alt.).
- [ ] La skill del agente le indica qué sintaxis puede usar en las lecturas, porque la app la muestra (HU-08): Markdown con tablas, tareas y notas al pie; fórmulas LaTeX (`$…$` y `$$…$$`) y química (`\ce{…}`); diagramas Mermaid; código con lenguaje; callouts de Obsidian (`> [!tip] Título`) y resaltado (`==texto==`). Ejemplo en `docs/ejemplos/lectura-de-prueba.md`.

### HU-15 Recuerdo libre
**CU:** CU-06 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-14, TEC-07

Como Estudiante, quiero escribir lo que recuerdo sin mirar, para fijar lo que leí.

- [ ] La lectura se oculta y aparece un área de texto obligatoria de hasta 4096 caracteres (CU-06 p.8).
- [ ] El agente marca lo cubierto (✅), lo impreciso corregido (⚠️) y lo que faltó (❌) (CU-06 p.10).
- [ ] No cuenta para el umbral.

### HU-16 Quiz del subtema con umbral
**CU:** CU-06 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-15, HU-22

- [ ] 5 preguntas: 3 o 4 del subtema, 1 o 2 acumulativas y al menos 1 de respuesta corta (CU-06 p.11).
- [ ] El puntaje se calcula solo con las del subtema y se compara con el umbral de `config.md` (80% por defecto) (CU-06 p.13, RN-10).
- [ ] Las acumulativas se registran con su subtema original y no cuentan para el umbral.

### HU-17 Cerrar el subtema y medir el tiempo
**CU:** CU-06 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-16, TEC-04

- [ ] Al cerrar se mide el tiempo, se ajusta el factor de ritmo, se marca `[x]` o `[!]` y se escribe en `plan.md` y `log.md` (CU-06 p.14).
- [ ] Un subtema retomado de otra sesión sin pausa descarta la medición ("retomado de otra sesión"); uno retomado desde la pausa la conserva (CU-06 p.2 alt.).

### HU-18 Repasos espaciados al empezar
**CU:** CU-05 · **Prioridad:** Alta · **Estimación:** 5 · **Depende de:** HU-10, HU-22, TEC-04

Como Estudiante, quiero repasar primero lo que vence hoy, para no olvidar lo que ya estudié.

- [ ] Si hay conceptos vencidos, el repaso va antes del plan, hasta 10 conceptos y con falsa seguridad primero (CU-05 p.2).
- [ ] Con más de 10, se avisa cuántos quedan (CU-05 p.2 alt.).
- [ ] Cada concepto recibe una pregunta nueva, distinta de la que falló (CU-05 p.3).
- [ ] Se actualizan la racha y la próxima fecha (1, 3 y 7 días; aprendido con 3 aciertos seguidos) (CU-05 p.5, RN-11).
- [ ] Se muestra un resumen y se actualizan los repasos de hoy en la TopBar y el contador de "Hoy".
- [ ] Después del repaso se pregunta si se sigue con el plan (CU-04 p.5).

### HU-19 Revancha del quiz
**CU:** CU-07 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-16, TEC-06

Como Estudiante, quiero una segunda oportunidad cuando no llego al umbral.

- [ ] El agente re-explica solo los conceptos fallados, empezando por "¿Por qué elegiste esa?" (CU-07 p.3).
- [ ] 3 preguntas nuevas desde otros ángulos; con 2 de 3 el subtema queda `[x]` con la revancha anotada (CU-07 p.4–7).
- [ ] Una sola revancha por quiz.

### HU-20 Decidir entre seguir con deuda o releer
**CU:** CU-07 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-19, SPK-08

- [ ] Con menos de 2 de 3 se ofrece "Releer" o "Seguir" (CU-07 p.6 alt.).
- [ ] "Seguir" marca el subtema `[!]` (aprobado con deuda).
- [ ] "Releer" vuelve a la lectura y repite el quiz con preguntas nuevas (CU-06 p.13 alt.).

### HU-21 Quiz intermedio del tema
**CU:** CU-08 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-22, TEC-06

Como Estudiante, quiero consolidar un tema completo antes de pasar al siguiente.

- [ ] Se activa cuando todos los subtemas del tema están `[x]` o `[!]` y el tema no tiene intermedio (CU-08 p.1).
- [ ] 10 a 12 preguntas intercaladas, con más peso en los `[!]` y la cola, y 2 de temas anteriores (CU-08 p.2).
- [ ] Se registra el resultado y el tema queda completo.
- [ ] Se indica qué subtemas conviene releer, sin bloquear el avance (CU-08 p.5 alt.).

### HU-22 Responder preguntas de opción múltiple con confianza
**CU:** CU-11 · **Prioridad:** Alta · **Estimación:** 5 · **Depende de:** TEC-07

Como Estudiante, quiero responder indicando qué tan seguro estoy, para que el repaso se enfoque en lo que realmente no sé.

- [ ] Durante el cuestionario la lectura no se ve y el Sidebar muestra "Navegación bloqueada durante el cuestionario" (CU-11 p.2, RN-12).
- [ ] Se ve "Pregunta i de n", el subtema y el tiempo transcurrido (CU-11 p.3).
- [ ] La confianza tiene 4 niveles (1 Adiviné, 2 Dudaba, 3 Bastante seguro, 4 Totalmente seguro); "Responder" se habilita con respuesta y confianza (RN-08).
- [ ] La corrección de opción múltiple la hace el backend, no el agente.
- [ ] El modo sin confianza (pretest) oculta el selector.

### HU-23 Responder preguntas de texto
**CU:** CU-11 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-22

- [ ] Las preguntas de respuesta corta o desarrollo muestran un área de texto obligatoria de hasta 4096 caracteres (CU-11 p.3 alt.).
- [ ] El agente las corrige, con puntaje parcial en desarrollo (CU-11 p.5 alt.).

### HU-24 Feedback según el tipo de respuesta
**CU:** CU-11 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** HU-22

- [ ] El feedback inmediato muestra ✅/❌, la correcta y por qué cada distractor está mal (CU-11 p.6).
- [ ] Un error con falsa seguridad se destaca como lo más importante a corregir.
- [ ] Ante un error con confianza 1 o 2, una vez por cuestionario se pregunta "¿Por qué elegiste esa?" antes de explicar.
- [ ] Un acierto frágil avisa que se volverá a preguntar.
- [ ] En el modo diferido no se muestra feedback hasta el final.

### HU-25 Registrar las respuestas en la cola de repaso
**CU:** CU-11 · **Prioridad:** Alta · **Estimación:** 2 · **Depende de:** HU-22, TEC-04

- [ ] Cada respuesta se clasifica con RN-09 y entra a la cola según el modo (quiz o repaso) (CU-11 p.7).
- [ ] Al final se calculan el puntaje (una correcta con confianza 1 no cuenta) y la calibración, y se desbloquea el Sidebar (CU-11 p.9).
- [ ] Si la app se cierra, el cuestionario se repite completo.

### HU-26 Pausar y reanudar el estudio
**CU:** CU-13 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** TEC-04, TEC-06

Como Estudiante, quiero pausar un subtema sin que la pausa cuente como tiempo de estudio.

- [ ] "Pausar" detiene el reloj, persiste el estado como pausado y muestra "Estudio en pausa" con "Reanudar" (CU-13 p.1–3).
- [ ] "Reanudar" suma la pausa al tiempo pausado y vuelve al estado previo (CU-13 p.5).
- [ ] Cerrar la app en pausa y volver retoma el subtema sin contar la pausa (CU-13 p.4 alt.).
- [ ] Una pausa durante un cuestionario repite el cuestionario completo al reanudar (CU-13 p.5 alt.).

### HU-27 Rendir el examen final
**CU:** CU-09 · **Prioridad:** Media · **Estimación:** 5 · **Depende de:** HU-22, HU-23, TEC-06

Como Estudiante, quiero simular el examen real antes de rendirlo.

- [ ] Se activa con todos los subtemas cerrados; antes de empezar se muestran la cantidad de preguntas y el tiempo por pregunta (CU-09 p.1–3).
- [ ] El examen sigue `config.md` (por defecto, 20 de opción múltiple con nota sobre 10), proporcional al peso de cada tema e intercalado (CU-09 p.4).
- [ ] Feedback diferido y panel Tutor deshabilitado durante el examen (CU-09 p.5–6).
- [ ] "Entregar" antes de terminar pide confirmación y corrige lo respondido (CU-09 p.6 alt.).

### HU-28 Ver la corrección del examen
**CU:** CU-09 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-27

- [ ] Se muestran la nota en la escala real, la tabla de respuestas, la explicación de los errores (falsa seguridad primero), el desempeño por tema del peor al mejor y la calibración (CU-09 p.8).
- [ ] Las respuestas entran a la cola, el examen se registra y el progreso llega al 100% (CU-09 p.9).
- [ ] Se ofrece "Repasar ahora".

### HU-29 Repaso dirigido de lo que fallé
**CU:** CU-10 · **Prioridad:** Media · **Estimación:** 5 · **Depende de:** HU-22, TEC-04

Como Estudiante, quiero repasar mis errores agrupados por subtema, con una explicación enfocada en cada uno.

- [ ] Se accede desde "Repasar ahora" (después del examen) o desde "Repaso dirigido" en el Resumen (CU-10 p.1).
- [ ] Con "Lo que fallé" se toman los errores del último examen o, si no lo hay, hasta 10 conceptos con los vencidos primero (CU-10 p.4).
- [ ] Se muestra el plan del repaso (subtemas, conceptos, minutos) (CU-10 p.5).
- [ ] Por subtema: diagnóstico en una línea, re-explicación de 3 a 6 líneas con dónde releer, y 2 preguntas por concepto; solo la primera se registra en la cola (CU-10 p.6).
- [ ] Con la cola vacía se informa y se sugiere un quiz (CU-10 p.4 alt.).

### HU-30 Repaso dirigido por tema o subtema
**CU:** CU-10 · **Prioridad:** Baja · **Estimación:** 2 · **Depende de:** HU-29

- [ ] El campo Alcance permite elegir un tema o subtema del plan (CU-10 p.2).
- [ ] Con 3 o más conceptos en cola de un subtema se sugiere releerlo entero (CU-10 p.7 alt.).
- [ ] "Terminar repaso" conserva lo hecho y registra el log.

### HU-31 Practicar con un quiz suelto
**CU:** CU-12 · **Prioridad:** Baja · **Estimación:** 3 · **Depende de:** HU-22, SPK-06

Como Estudiante, quiero practicar un tema puntual sin seguir el orden del plan.

- [ ] "Practicar" permite elegir alcance ("Todo lo estudiado", tema o subtema) y cantidad (8 por defecto) (CU-12 p.2).
- [ ] Sin subtemas estudiados, "Todo lo estudiado" no está disponible (CU-12 p.4 alt.).
- [ ] Se registra el log y la cola, sin umbral ni cambio de estado de los subtemas.
- [ ] Solo disponible si no hay un paso en curso.

---

## EP-04 Tutor

### HU-32 Preguntarle al tutor
**CU:** CU-14 · **Prioridad:** Alta · **Estimación:** 5 · **Depende de:** TEC-01, TEC-08

Como Estudiante, quiero consultar dudas de teoría mientras estudio, basadas en mi material.

- [ ] El panel Tutor aparece solo dentro de una unidad de estudio, no en Calendario (CU-14 pre.).
- [ ] El chat está disponible siempre dentro de una unidad de estudio y corre en un proceso propio sobre una copia de la conversación (`--fork-session`), en paralelo al paso (CU-14 p.3, RN-03).
- [ ] Lo que afecta el estudio llega al Sistema como una operación estandarizada; la primera es repasar un tema (RN-14).
- [ ] Mientras llega la respuesta se muestra “Detener”, que la interrumpe y deja visible lo recibido (CU-14 p.5 alt.).
- [ ] La respuesta se muestra a medida que llega, cita la fuente y cierra con una pregunta de chequeo (CU-14 p.4–6).
- [ ] Un tema todavía no estudiado se explica igual, indicando en qué subtema está (CU-14 p.4 alt.).
- [ ] El chat parte de la conversación de la unidad de estudio (`--resume` con `--fork-session`) y no la modifica (RN-02, RN-03).

### HU-33 Manejar errores y consultas fuera de alcance en el chat
**CU:** CU-14 · **Prioridad:** Media · **Estimación:** 2 · **Depende de:** HU-32

- [ ] Una consulta fuera de los contenidos de la unidad de estudio recibe un rechazo (CU-14 p.4 alt., RN-07).
- [ ] Si el agente no responde, el mensaje queda como no enviado con "Reintentar" (CU-14 exc.).
- [ ] Durante el examen final el panel está deshabilitado.

### HU-34 Pedir una pista durante un cuestionario
**CU:** CU-15 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-32, HU-22, SPK-09

Como Estudiante, quiero pedir una pista cuando estoy trabado, sabiendo que esa pregunta cuenta con confianza 1.

- [ ] Durante el cuestionario el panel muestra el aviso sobre las pistas (CU-15 p.1).
- [ ] La pista no revela la respuesta (CU-15 p.3).
- [ ] La confianza de la pregunta queda fija en 1 y los niveles 2 a 4 se deshabilitan (CU-15 p.4).
- [ ] No disponible en el examen final.

---

## EP-05 Seguimiento

### HU-35 Ver las tarjetas del Resumen de la unidad de estudio
**CU:** CU-17 · **Prioridad:** Alta · **Estimación:** 3 · **Depende de:** TEC-04

Como Estudiante, quiero ver de un vistazo cómo voy en una unidad de estudio.

- [ ] Cuatro tarjetas: Progreso (% y tiempo hecho del total), Tiempo restante (con factor de ritmo), Repasos vencidos (con falsa seguridad) y Examen (fecha y días que faltan; "Sin fecha" si no hay) (CU-17 p.3).
- [ ] Los valores se recalculan con el motor, sin usar al agente (CU-17 p.2, RN-01).

### HU-36 Ver el gráfico de tiempo de estudio
**CU:** CU-17 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-35

- [ ] Barras por día apiladas en lectura, cuestionarios y repasos, con el total de sesiones y horas (CU-17 p.4). Va en la pestaña Historial, arriba de la actividad; sin minutos en el rango muestra "Todavía no hay sesiones registradas en este período" (decisión del Estudiante, 2026-12-16). Hoy dibuja la lectura medida de cada subtema cerrado; cuestionarios y repasos llegan cuando el motor registre sus tiempos.
- [ ] El control Rango (7D, 2S, 1M, Todo; 2S por defecto) recalcula el gráfico.

### HU-37 Progreso y repasos de hoy siempre visibles
**CU:** CU-17 · **Prioridad:** Alta · **Estimación:** 2 · **Depende de:** HU-35

- [ ] La TopBar muestra la barra de progreso con el tiempo restante y los repasos de hoy (hechos / total).
- [ ] "Hoy" en el Sidebar muestra solo el número de repasos del día.
- [ ] Al achicar la ventana se oculta primero el indicador de repasos y después la barra de progreso (decisión de UI del 2026-12-05).

### HU-38 Ver el calendario mensual
**CU:** CU-18 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** TEC-04

Como Estudiante, quiero ver qué repasos vencen cada día y cuándo rindo.

- [ ] Grilla de lunes a domingo con el día actual resaltado, los repasos que vencen por día y los exámenes con su unidad de estudio (CU-18 p.3).
- [ ] Leyenda "Repasos que vencen" / "Examen"; el panel Tutor se oculta.
- [ ] Se puede cambiar de mes (CU-18 p.3 alt.).

### HU-39 Ir a la unidad de estudio desde un examen del calendario
**CU:** CU-18 · **Prioridad:** Baja · **Estimación:** 1 · **Depende de:** HU-38

- [ ] Al presionar un examen se abre el Resumen de su unidad de estudio (CU-18 p.3 alt.).

### HU-40 Cargar o corregir la fecha de examen
**CU:** CU-19 · **Prioridad:** Media · **Estimación:** 3 · **Depende de:** HU-38, SPK-07

Como Estudiante, quiero cargar la fecha de examen sin volver a generar el plan.

- [ ] "Editar fecha de examen" muestra Unidad de estudio (lista de unidades de estudio registradas, por nombre) y Fecha (precargada) (CU-19 p.2).
- [ ] Una fecha pasada pide confirmación (CU-19 p.4 alt.).
- [ ] Se actualizan el calendario y la tarjeta Examen del Resumen.

---

## Spikes de decisiones abiertas

Cada spike tiene un timebox y termina con una decisión registrada en `.vibe-wise/project-map.md`. La numeración sigue la lista de decisiones abiertas del README de casos de uso.

| ID | Pregunta | Bloquea | Timebox |
|---|---|---|---|
| SPK-01 | Punto de entrada en la UI para iniciar un paso de estudio, ahora que se quitó "Siguiente paso" de la TopBar | HU-10 | 2 h |
| SPK-02 | Qué proceso del agente ejecuta la inicialización (`init`). **Resuelto el 2026-12-08:** instancia propia que crea la conversación de la unidad de estudio (CU-02) | TEC-01, HU-06 | 2 h |
| SPK-03 | Señal de "lectura lista": eventos de herramientas en stdout o file watcher | HU-14 | 4 h |
| SPK-04 | Formato JSON de preguntas y respuestas entre el agente y el backend; si se modifica study-skills o es propio de SmartTutor | TEC-07 | 1 día |
| SPK-05 | Mecanismo de guard rails del agente. Candidato verificado en TEC-01: `--setting-sources project,local` oculta los plugins, los servidores MCP y la mayoría de las skills del usuario sin romper el login | TEC-08 | 1 día |
| SPK-06 | Punto de entrada para el quiz suelto y para el examen diagnóstico | HU-31 | 2 h |
| SPK-07 | Dónde se edita la fecha de examen: `config.md` o estado de la app | HU-40 | 2 h |
| SPK-08 | Si el quiz que se repite después de "releer" vuelve a tener revancha | HU-20 | 1 h |
| SPK-09 | Cómo distingue el Sistema un pedido de pista de una consulta de teoría durante el quiz | HU-34 | 1 h |
| SPK-10 | Alcance de la búsqueda del Sidebar: solo títulos o también contenido | HU-09 | 1 h |
| SPK-11 | Cómo se instala o empaqueta study-skills (Observaciones de CU-03). **Resuelto el 2026-12-08:** fork `smart-tutor-skills` empaquetado con la app y cargado con `--plugin-dir` (CU-03) | TEC-01 | 4 h |
| SPK-12 | Si "Rehacer planificación" regenera el plan entero o agrega el material nuevo sin tocar estados ni resultados | HU-07 | 2 h |
| SPK-13 | Si se puede importar una carpeta que ya tiene `study/` de study-skills, y cómo | HU-07 | 2 h |

SPK-01 a SPK-10 siguen el mismo orden que la lista de decisiones abiertas del README de casos de uso; SPK-11 a SPK-13 son los puntos 11 a 13 de esa lista.

---

## Correspondencia con Jira

Cargado en el proyecto SMARTT el 2026-12-05. Las épicas son Epic; las HU son Story; los TEC y los spikes son Task. Cada issue tiene su épica como padre, prioridad (Alta→High, Media→Medium, Baja→Low), Story point estimate (salvo los spikes) y las etiquetas `CU-xx` o `tecnico`/`spike` e `iteracion-N`. Las dependencias están cargadas como vínculos "Blocks" (72).

Si se cambia algo acá, hay que reflejarlo a mano en Jira (o al revés): no hay sincronización.

| Backlog | Jira |
|---|---|
| EP-00 | [SMARTT-1](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-1) |
| EP-01 | [SMARTT-2](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-2) |
| EP-02 | [SMARTT-3](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-3) |
| EP-03 | [SMARTT-4](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-4) |
| EP-04 | [SMARTT-5](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-5) |
| EP-05 | [SMARTT-6](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-6) |
| TEC-01 | [SMARTT-9](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-9) |
| TEC-02 | [SMARTT-10](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-10) |
| TEC-03 | [SMARTT-18](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-18) |
| TEC-04 | [SMARTT-25](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-25) |
| TEC-05 | [SMARTT-11](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-11) |
| TEC-06 | [SMARTT-26](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-26) |
| TEC-07 | [SMARTT-27](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-27) |
| TEC-08 | [SMARTT-49](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-49) |
| TEC-09 | [SMARTT-71](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-71) |
| TEC-10 | [SMARTT-72](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-72) |
| HU-01 | [SMARTT-12](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-12) |
| HU-02 | [SMARTT-13](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-13) |
| HU-03 | [SMARTT-14](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-14) |
| HU-04 | [SMARTT-15](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-15) |
| HU-05 | [SMARTT-16](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-16) |
| HU-06 | [SMARTT-19](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-19) |
| HU-07 | [SMARTT-20](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-20) |
| HU-08 | [SMARTT-21](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-21) |
| HU-09 | [SMARTT-22](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-22) |
| HU-10 | [SMARTT-30](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-30) |
| HU-11 | [SMARTT-40](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-40) |
| HU-12 | [SMARTT-41](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-41) |
| HU-13 | [SMARTT-31](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-31) |
| HU-14 | [SMARTT-32](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-32) |
| HU-15 | [SMARTT-33](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-33) |
| HU-16 | [SMARTT-34](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-34) |
| HU-17 | [SMARTT-35](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-35) |
| HU-18 | [SMARTT-42](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-42) |
| HU-19 | [SMARTT-43](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-43) |
| HU-20 | [SMARTT-44](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-44) |
| HU-21 | [SMARTT-45](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-45) |
| HU-22 | [SMARTT-28](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-28) |
| HU-23 | [SMARTT-36](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-36) |
| HU-24 | [SMARTT-37](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-37) |
| HU-25 | [SMARTT-38](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-38) |
| HU-26 | [SMARTT-46](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-46) |
| HU-27 | [SMARTT-59](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-59) |
| HU-28 | [SMARTT-60](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-60) |
| HU-29 | [SMARTT-61](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-61) |
| HU-30 | [SMARTT-62](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-62) |
| HU-31 | [SMARTT-63](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-63) |
| HU-32 | [SMARTT-50](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-50) |
| HU-33 | [SMARTT-51](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-51) |
| HU-34 | [SMARTT-52](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-52) |
| HU-35 | [SMARTT-53](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-53) |
| HU-36 | [SMARTT-54](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-54) |
| HU-37 | [SMARTT-55](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-55) |
| HU-38 | [SMARTT-56](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-56) |
| HU-39 | [SMARTT-64](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-64) |
| HU-40 | [SMARTT-65](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-65) |
| SPK-01 | [SMARTT-23](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-23) |
| SPK-02 | [SMARTT-7](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-7) |
| SPK-03 | [SMARTT-29](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-29) |
| SPK-04 | [SMARTT-24](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-24) |
| SPK-05 | [SMARTT-47](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-47) |
| SPK-06 | [SMARTT-57](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-57) |
| SPK-07 | [SMARTT-58](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-58) |
| SPK-08 | [SMARTT-39](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-39) |
| SPK-09 | [SMARTT-48](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-48) |
| SPK-10 | [SMARTT-17](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-17) |
| SPK-11 | [SMARTT-8](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-8) |
| SPK-12 | [SMARTT-69](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-69) |
| SPK-13 | [SMARTT-70](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-70) |

---

## Fuera de alcance de v1

No entran en este backlog. Se listan para no perderlos.

| Ítem | Fuente |
|---|---|
| CU-F1 Importar material desde el campus (MCP de Moodle) | ROADMAP, diagrama futuro |
| CU-F2 Consultar fechas de parciales en el campus | ROADMAP, diagrama futuro |
| CU-F3 Elegir agente o modelo (Codex, modelos locales, MCP de la app) | ROADMAP, diagrama futuro |
| CU-F4 Sincronizar unidades de estudio en la nube (10 GB por cuenta) | ROADMAP, a largo plazo |
| CU-F5 Suscripción al modelo hospedado (5 a 10 USD/mes) | ROADMAP, a largo plazo |
| Aplicación móvil (Android e iOS) | ROADMAP, a largo plazo |
| Pulido de UI diferido: animaciones y transiciones, errores visuales al redimensionar | project-map, UI Design |
