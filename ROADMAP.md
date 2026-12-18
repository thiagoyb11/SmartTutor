# Idea: 
Una aplicacion que funcione como shell, con una instancia de codex, claude code, agy, etc. como núcleo y motor principal.

**Primera versión:** solo Claude Code. La app lanza `claude -p` con el login del usuario y se comunica con él a través de los archivos de estudio y el motor `study.py` de study-skills. El soporte para otros agentes (Codex, modelos locales) y el MCP llegan después, cuando el ciclo completo funcione con Claude.

## Scope 
La aplicación ofrecerá transformar el agente del usuario en un tutor de cualquier tema usando las skills de study-skills. Ahora mismo las skills requieren separar el entorno de chat, y obsidian para funcionar cómodamente. Por eso se propone la siguiente solución:
## Integrar ambas cosas en una sola aplicación
- Provee lectura del resumen, cuestionarios, chats y marcadores de progreso y score por subtema en un mismo entorno, con fácil seguimiento de progreso y 0 necesidad de cambiar de pantallas.
- A futuro, flexibilidad para poder usar cualquier agente, incluso modelos locales. Se provee además de las skills ya existentes un MCP para comunicar el agente con la aplicación y realizar cambios dentro de ella.
## Inspiración y reutilizacion de conceptos existentes
- La aplicación se puede implementar con un chat integrado inspirando el funcionamiento y aspecto visual de agent multiplexers, o entornos cono Claude Desktop. Es decir, division por carpetas de Claude Desktop se convierte en división por materia o parcial dentro de SmartTutor.
- Para el componente de lectura de resumen se puede usar simplemente un motor de Markdown y realizar un formateo adecuado del texto que se muestra en pantalla, ya que la mayoria de los agentes ya saben utilizar de manera excelente Markdown, elimina la necesidad de codificar una solución propia.
- Barras de progreso, objetivos diarios, tiempo estimado, total, y transcurrido de estudio en un componente aparte.
- Calendario: se usa un componente de calendario donde se anotan fechas de examenes, junto con la materia. Tambien se pueden vincular con la carpeta que contiene el material de estudio.
- Guard rails para el agente. Queremos que el agente no haga nada fuera del scope de la aplicación y las funcionalidades que tiene habilitadas, hay que minimizar las probabilidades de un jailbreak. También se pueden limitar las funciones del MCP para paliar este problema.
- A futuro se incorpora el MCP de Moodle (https://github.com/thiagoyb11/moodle-mcp, fork de loyaniu/moodle-mcp), definido el 2026-12-18 como el MCP del campus para la aplicación. Reemplaza al MCP propio de la UTN FRSF, que leía el campus con un navegador. Usa la API oficial de Moodle con el token de la app móvil, así que funciona en cualquier campus Moodle que tenga la app habilitada, y trae la skill `/campus-init`, que arma una guía por año con la ubicación de cada materia y sus fechas. Con él, el agente tiene las herramientas para todo el ciclo de planeación y ejecución del plan de estudio:
Chequea fechas de parciales (MCP de Moodle) -> contenidos del parcial (MCP de Moodle) -> Descarga contenidos (MCP de Moodle) -> Crea plan de estudio (study-skills) -> Ejecuta el plan (SmartTutor)
No incluye entregas de trabajos: para una herramienta de estudio no hacen falta. Pendiente: el repositorio original no tiene licencia; para distribuirlo con la app hay que pedirle una al autor.
## A largo plazo
- A largo plazo se buscará tener integrado algún modelo de IA accesible mediante suscripción mensual. Algún modelo barato es mas que suficiente ya que el agente sólo necesita poder resumir material, formular preguntas a partir del material, seguir las instrucciones de las skills, y poder ejecutar funciones basicas y escribir Markdown. 5 a 10 dólares mensuales quizás.
- También se dispondrá de almacenamiento en la nube para los usuarios, que puedan cargar material en sus computadoras y tenerlo accesible en todos sus dispositivos, siempre que sea bajo la misma cuenta. Límite de 10GB total.
- Aplicación móvil. Android y iOS.

## Planes a futuro con LangChain
Notas de una charla del 2026-12-17. Nada de esto entra en la primera versión: el motor sigue siendo `claude -p`.

### Decidido
- Un adaptador para modelos locales (por ejemplo, Qwen 3.5 9B con Ollama) sería un proyecto de aprendizaje, no una prioridad del producto. Quien tiene una máquina que puede correr un modelo local casi siempre ya paga una suscripción a un modelo mucho mejor.
- La versión web a largo plazo (suscripción de unos 6 USD y almacenamiento en la nube) usaría modelos por API. Ahí ya no se puede lanzar `claude -p` en el servidor, así que hace falta un agente propio, y LangChain/LangGraph es el candidato para construirlo.
- La ganancia es secundaria; el objetivo principal es el proyecto en sí (por ejemplo, presentarlo en CONNEISI).

### Cómo encajaría
- Un proceso aparte (sidecar) que respete el mismo contrato stream-json por stdin/stdout que `claude -p`, de modo que para el backend sea un `AdaptadorAgente` más. En la versión web, ese mismo agente corre en el servidor.
- Cambiar de modelo es cambiar un string (`init_chat_model`): Haiku 5.5, DeepSeek V4.1 Flash, Sonnet 5.5 o un modelo local.
- Lo que hoy da Claude Code y habría que construir con LangChain: el ciclo del agente con herramientas, herramientas de archivos limitadas a la carpeta de la unidad, las skills cargadas como prompts por paso, sesiones persistentes (checkpointer de LangGraph) y el MCP del campus como herramientas (`langchain-mcp-adapters`).

### Técnicas a aplicar
- RAG sobre el material: la búsqueda la hace el código en cada paso, no el modelo. Usar embeddings multilingües y un reranker, y que cada fragmento lleve su fuente para poder citarla.
- Chat sin límite para el estudiante: el prompt se arma de nuevo en cada turno (contexto del paso, fragmentos recuperados, resumen de lo anterior y los últimos mensajes) y queda de tamaño fijo. Reescribir la pregunta antes de buscar. La conversación se reinicia en cada paso de estudio.
- Salida estructurada (`with_structured_output`) para el JSON de preguntas (SPK-04).
- Elegir modelo por tarea: uno barato para el chat y las lecturas, uno más fuerte para corregir y planificar. Sumar respaldos (`with_fallbacks`) por si un proveedor falla.
- Caché de prompts según el proveedor: DeepSeek cachea solo; Anthropic necesita `cache_control`. Es lo que más baja la factura.
- Medir tokens y costo por usuario (LangSmith o callbacks): es lo que decide si la suscripción deja margen.
- Con modelos locales: diseñar para 16k de contexto como mínimo y configurar `num_ctx` en Ollama, porque si no corta el prompt sin avisar.

### Antes de elegir modelo
Armar un banco de pruebas con una unidad de estudio real que compare los modelos en las mismas tareas (cuestionario, corrección de respuestas libres, preguntas al tutor) y registre calidad y costo, con y sin caché.

### Propuestas sin confirmar
- Investigación de mercado antes de invertir en la versión web: entrevistas a estudiantes sobre cómo estudiaron su último parcial, una beta chica y una prueba de precio real. NotebookLM es el competidor principal.
- Identidad: el producto es el método de estudio; la integración con el campus es la forma de entrar. Confirmado el 2026-12-18: con la API oficial de Moodle (token de la app móvil) la integración funciona en cualquier Moodle con la app habilitada, no solo en la UTN FRSF.
