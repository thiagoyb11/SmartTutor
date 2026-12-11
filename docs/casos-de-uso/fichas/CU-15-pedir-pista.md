# CU-15 · Pedir pista

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-15</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Pedir pista</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite pedir al tutor una pista durante una pregunta de cuestionario, sin recibir la respuesta, a cambio de que la pregunta cuente con confianza 1.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">Hay una pregunta en pantalla en un cuestionario que no es el examen final.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El Estudiante recibe una pista que no revela la respuesta y la pregunta queda con confianza máxima 1.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se entrega la pista; la pregunta conserva la confianza que elija el Estudiante.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante, con una pregunta en pantalla, pide una pista en el panel Tutor, donde se muestra el aviso “Durante el quiz el tutor da pistas sin la respuesta. Si pedís una, esa pregunta cuenta con confianza 1”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema envía el pedido al Agente junto con la pregunta actual, indicando que no debe revelar la respuesta.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Agente responde con una pista.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Sistema muestra la pista, fija la confianza de la pregunta actual en 1 y deshabilita los niveles 2 a 4 del selector de confianza.<br>5- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si el Agente no responde, el Sistema muestra “No se pudo obtener la pista”, no modifica la confianza y finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: project-map.md (“pista en quiz ⇒ confianza máx 1”); UI <code>ChatPanel</code> (aviso durante el quiz).<br>- Consecuencia: la pregunta no cuenta para el umbral (RN-08) y, si es correcta, entra a la cola como acierto frágil (RN-09).<br>- [ABIERTO] Cómo distingue el Sistema un pedido de pista de una consulta de teoría durante el quiz: un botón “Pedir pista” o tratar cualquier mensaje como pista.</td></tr>
</table>
