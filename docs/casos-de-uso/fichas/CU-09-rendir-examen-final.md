# CU-09 · Rendir examen final

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-09</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Rendir examen final</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Simula el examen real con todos los temas, sin feedback hasta el final, y entrega nota, desempeño por tema y calibración.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- Hay una sesión de estudio iniciada en la unidad de estudio.<br>- Todos los subtemas del plan están cerrados y el examen final está pendiente.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La nota queda registrada en <code>plan.md</code> y <code>log.md</code>, los errores quedan en la cola de repaso y el progreso llega al 100%.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> El examen no se registra y sigue pendiente.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando todos los subtemas del plan están cerrados y el examen final está pendiente.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema muestra “Examen final: &lt;n&gt; preguntas, ~&lt;m&gt; min por pregunta. Hacelo sin mirar el material y sin cortar” con el botón “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Estudiante presiona “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Agente arma el examen con la cantidad, el formato y la escala de <code>config.md</code> (por defecto, 20 preguntas de opción múltiple con nota sobre 10): proporcional al peso de cada tema, intercalado, con preguntas nuevas y 1 o 2 extra sobre conceptos con falsa seguridad.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- El Sistema deshabilita el panel Tutor.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- include(Responder cuestionario), con confianza y feedback diferido.</td><td valign="top">6- El Estudiante presiona “Entregar” antes de terminar.<br>6.1- El Sistema pide confirmación.<br>6.2- El Estudiante confirma y sigue en el paso 7 con lo respondido hasta ese momento.</td></tr>
<tr><td colspan="2" valign="top">7- El Agente corrige las respuestas de desarrollo y el Sistema calcula la nota en la escala del examen real y la calibración.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">8- El Sistema muestra la corrección:<br>- nota;<br>- tabla con n°, tema · subtema, respuesta, respuesta correcta, confianza y ✅/❌;<br>- explicación de cada error, agrupada por tema, con los de falsa seguridad primero;<br>- desempeño por tema, del peor al mejor;<br>- calibración por nivel de confianza.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">9- El Sistema registra cada respuesta en la cola de repaso, registra el examen en <code>plan.md</code> y <code>log.md</code>, recalcula el progreso y habilita el panel Tutor.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">10- Punto de extensión: “OfrecerRepaso”.<br>11- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si la app se cierra, al volver se repite el examen completo (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>exam</code>; project-map.md (EXAMEN_FINAL → CORRECCION → OFRECER_REPASO; feedback diferido; tutor deshabilitado en el examen final).<br>- [ABIERTO] Modo diagnóstico de study-skills: rendir el examen con subtemas pendientes y registrarlo solo en el log. La máquina de estados solo llega al examen con todo completo, así que no tiene punto de entrada.<br>- Durante el examen no hay pistas ni consultas al tutor.<br>- Reglas de negocio: RN-08, RN-09, RN-12.</td></tr>
</table>
