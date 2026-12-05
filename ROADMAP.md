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
- A futuro se puede incorporar el MCP del campus de https://github.com/thiagoyb11/UTNFRSF-Campus-MCP para descargar los contenidos directamente y que el agente tenga las herramientas para todo el ciclo de planeacion y ejecucion del plan de estudio: 
Chequea fechas de parciales (campus MCP) -> contenidos del parcial (campus MCP) -> Descarga contenidos (campus MCP) -> Crea plan de estudio (study-skills) -> Ejecuta el plan (SmartTutor)
De esta forma queda fuertemente integrado con el campus que también tiene sus pros y sus contras. Mucho más cómodo para estudiantes de la UTN, pero mucho menos reutilizable para otros estudiantes. Para solucionar ese problema se pueden planificar integraciones a futuro y MCPs para otras facultades, o simplemente hacer la conexion con el MCP opcional.
## A largo plazo
- A largo plazo se buscará tener integrado algún modelo de IA accesible mediante suscripción mensual. Algún modelo barato es mas que suficiente ya que el agente sólo necesita poder resumir material, formular preguntas a partir del material, seguir las instrucciones de las skills, y poder ejecutar funciones basicas y escribir Markdown. 5 a 10 dólares mensuales quizás.
- También se dispondrá de almacenamiento en la nube para los usuarios, que puedan cargar material en sus computadoras y tenerlo accesible en todos sus dispositivos, siempre que sea bajo la misma cuenta. Límite de 10GB total.
- Aplicación móvil. Android y iOS.
