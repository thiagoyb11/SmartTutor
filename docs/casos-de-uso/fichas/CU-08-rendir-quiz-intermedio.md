# CU-08 · Rendir quiz intermedio

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-08</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Rendir quiz intermedio</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Consolida un tema completo con un quiz de preguntas intercaladas de todos sus subtemas y de temas anteriores.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- Hay una sesión de estudio iniciada en la unidad de estudio.<br>- Todos los subtemas de un tema están aprobados (con o sin deuda) y el tema no tiene quiz intermedio.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El resultado queda registrado en <code>plan.md</code>, el tema queda marcado como completo, se agrega la fila al log y se recalcula el progreso.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> El tema sigue sin quiz intermedio.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando un tema tiene todos sus subtemas aprobados y todavía no tiene quiz intermedio.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Agente genera de 10 a 12 preguntas intercaladas de los subtemas del tema, con más peso en los aprobados con deuda y en los conceptos de la cola, y suma 2 preguntas de temas anteriores si los hay.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- include(Responder cuestionario), con confianza y feedback inmediato.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Sistema calcula el puntaje y la calibración, registra el resultado en <code>plan.md</code>, marca el tema como completo, agrega la fila al log y recalcula el progreso.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- El Sistema muestra la barra de progreso con el avance del quiz.</td><td valign="top">5- Algún subtema quedó por debajo del umbral.<br>5.1- El Sistema muestra qué subtemas conviene releer. No bloquea el avance: sus conceptos ya entraron a la cola de repaso.<br>5.2- Sigue en el paso 6.</td></tr>
<tr><td colspan="2" valign="top">6- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si la app se cierra, al volver se repite el quiz completo (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>next</code> (Quiz intermedio); project-map.md (estado QUIZ_INTERMEDIO).<br>- Reglas de negocio: RN-08, RN-09.</td></tr>
</table>
