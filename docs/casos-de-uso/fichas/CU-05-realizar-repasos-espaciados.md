# CU-05 · Realizar repasos espaciados

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-05</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Realizar repasos espaciados</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Re-evalúa, con preguntas nuevas, los conceptos cuya fecha de repaso espaciado venció, antes de avanzar en el plan.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- Hay una sesión de estudio iniciada en la unidad de estudio.<br>- Hay al menos un concepto con fecha de repaso vencida.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> Cada concepto repasado tiene actualizadas su racha y su próxima fecha; el log tiene la fila del repaso.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> La cola de repaso no cambia para los conceptos que no se respondieron.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando, al iniciar una sesión de estudio, la unidad de estudio tiene conceptos con repaso vencido.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema obtiene los conceptos vencidos ordenados por prioridad (primero los de falsa seguridad), hasta 10.</td><td valign="top">2- Hay más de 10 conceptos vencidos.<br>2.1- El Sistema muestra “Quedan &lt;n&gt; repasos para la próxima”.<br>2.2- Sigue en el paso 3.</td></tr>
<tr><td colspan="2" valign="top">3- Para cada concepto obtenido en el paso anterior, el Agente genera una pregunta nueva, distinta de la que se falló. Si el concepto tiene falsa seguridad, la pregunta obliga a distinguirlo de lo que se confundía.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- include(Responder cuestionario), en modo repaso, con confianza y feedback inmediato.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- El Sistema actualiza la racha y la próxima fecha de cada concepto (1, 3 y 7 días; aprendido con 3 aciertos seguidos).</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- El Sistema calcula el puntaje y la calibración y agrega la fila del repaso al log.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">7- El Sistema muestra el resumen (aciertos, conceptos que pasaron a aprendidos y cuándo vuelven los demás) y actualiza los repasos de hoy en la TopBar y el contador de “Hoy” en el Sidebar.<br>8- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si la app se cierra, los conceptos ya respondidos quedan registrados y, al volver, se repite el concepto en curso (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>next</code> (sección Repaso espaciado); project-map.md (estado REPASO, con review-update por concepto).<br>- Los conceptos vencidos y sus fechas los calcula el motor del Sistema, no el Agente (RN-01).<br>- Reglas de negocio: RN-08, RN-09, RN-11.</td></tr>
</table>
