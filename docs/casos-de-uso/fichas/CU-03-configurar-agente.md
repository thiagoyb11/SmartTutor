# CU-03 · Configurar agente

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-03</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Configurar agente</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Deja a SmartTutor en condiciones de lanzar el Agente (Claude Code) con la sesión iniciada del propio Estudiante.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">Ninguna.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El Sistema puede lanzar el Agente; los casos de uso que lo requieren quedan habilitados.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> Los casos de uso que requieren al Agente quedan deshabilitados. Lectura, resumen y calendario siguen disponibles.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante abre la app por primera vez, o cuando presiona “Configuración” y luego “Agente”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema busca el ejecutable de Claude Code en las rutas habituales del sistema operativo.</td><td valign="top">2- No se encuentra Claude Code.<br>2.1- El Sistema muestra “No se encontró Claude Code”, un enlace a las instrucciones de instalación y el campo:<br>- Ruta del ejecutable: selección de archivo, opcional.<br>2.2- Si el Estudiante indica una ruta, vuelve al paso 2 con esa ruta. Si no, finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">3- El Sistema lanza una invocación de prueba del Agente.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Agente responde con su sesión iniciada.</td><td valign="top">4- No hay sesión iniciada en Claude Code.<br>4.1- El Sistema muestra “Iniciá sesión en Claude Code desde la terminal y volvé a intentar” con el botón “Reintentar”.<br>4.2- Si el Estudiante presiona “Reintentar”, vuelve al paso 3. Si no, finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema guarda la ruta del ejecutable y muestra “Agente listo: Claude Code”.<br>6- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si la invocación de prueba termina con un error inesperado, el Sistema muestra el error devuelto con el botón “Reintentar”, que vuelve al paso 3. Si no se reintenta, finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (v1: solo Claude Code; la app lanza <code>claude -p</code> con el login del usuario); project-map.md (decisión de SPK-11 del 2026-12-08).<br>- La app nunca pide ni guarda credenciales: la sesión es la de Claude Code del Estudiante.<br>- Es precondición de todos los casos de uso que usan al Agente.<br>- Las skills (<code>smart-tutor-skills</code>, un fork de study-skills) vienen empaquetadas con la app y se cargan con <code>--plugin-dir</code> en cada instancia: no hay nada que instalar ni que verificar en el Claude Code del Estudiante.<br>- Si el Estudiante tiene instalado el plugin <code>study</code> original, no interfiere: las skills tienen otro nombre y la app las invoca por su nombre completo.<br>- Elegir otro agente o un modelo local queda para una versión futura (CU-F3).<br>- “Configuración” no existe en el shell de UI actual: el nombre es una propuesta.</td></tr>
</table>
