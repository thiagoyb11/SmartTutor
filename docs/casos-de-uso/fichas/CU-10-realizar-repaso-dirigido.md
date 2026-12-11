# CU-10 · Realizar repaso dirigido

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-10</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Realizar repaso dirigido</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Refuerza los conceptos fallados, agrupados por subtema, con diagnóstico del error, re-explicación enfocada y re-test.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- La unidad de estudio tiene plan de estudio.<br>- La cola de repaso tiene al menos un concepto.<br>- El agente está configurado y disponible.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La cola de repaso queda actualizada con la primera respuesta de cada concepto y el log tiene la fila del repaso.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> La cola de repaso no cambia.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Repasar ahora” al terminar un examen, o “Repaso dirigido” en el Resumen de la unidad de estudio.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema muestra el campo:<br>- Alcance: selección de una opción entre “Lo que fallé” y cada tema y subtema del plan (se muestra id y título); obligatorio, por defecto “Lo que fallé”.<br>Debajo se muestra el botón “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Estudiante elige el alcance y presiona “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Sistema obtiene los conceptos:<br>- con un tema o subtema: los conceptos de la cola de ese alcance, estén vencidos o no;<br>- con “Lo que fallé”: si el último registro del log es un examen, los fallados en ese examen; si no, hasta 10, primero los vencidos y después los de mayor prioridad.</td><td valign="top">4- No hay conceptos en la cola para ese alcance.<br>4.1- El Sistema muestra “No hay nada para repasar acá” y sugiere practicar con un quiz.<br>4.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema agrupa los conceptos por subtema y muestra el plan del repaso; por ejemplo, “3 subtemas, 8 conceptos, ~15 min”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- Para cada subtema del plan del repaso:<br>a. el Agente diagnostica el error en una línea;<br>b. el Agente re-explica en 3 a 6 líneas exactamente ese error (con falsa seguridad, empezando por “¿Por qué pensabas que era X?”) e indica dónde releer: sección de la lectura y fuente original;<br>c. el Agente genera 2 preguntas por concepto desde ángulos distintos;<br>d. include(Responder cuestionario), en modo repaso; el Sistema registra en la cola solo la primera pregunta de cada concepto.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">7- El Sistema muestra el cierre (conceptos repasados, aciertos, aprendidos y cuándo vuelve cada grupo) y registra el puntaje, la calibración y la fila de repaso en el log.</td><td valign="top">7- Un subtema tiene 3 o más conceptos en la cola.<br>7.1- El Sistema agrega “Conviene releer &lt;subtema&gt; entero: el problema parece ser el subtema completo, no un detalle”.<br>7.2- Sigue en el paso 8.</td></tr>
<tr><td colspan="2" valign="top">8- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">- El Estudiante puede presionar “Terminar repaso” en cualquier momento. Las respuestas ya registradas se conservan, el Sistema registra el log con lo hecho y finaliza el CU.<br>- Si la app se cierra, al volver se repite el subtema del repaso en curso (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>review</code>; project-map.md (OFRECER_REPASO; “examen hecho → sugerir review”).<br>- Si un concepto ya se repasó hoy, no avanza de nuevo en la cola (RN-11).<br>- “Repasar ahora” y “Repaso dirigido” no existen en el shell de UI actual: los nombres son una propuesta.</td></tr>
</table>
