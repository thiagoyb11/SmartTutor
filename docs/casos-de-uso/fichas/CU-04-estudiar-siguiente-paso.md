# CU-04 · Estudiar siguiente paso

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-04</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Estudiar siguiente paso</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Inicia una sesión de estudio de la unidad en la que el Sistema decide qué toca: primero los repasos vencidos y después el siguiente paso del plan.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- La unidad de estudio tiene plan de estudio.<br>- El agente está configurado y disponible.<br>- No hay otro paso de estudio en curso en la unidad de estudio.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El paso queda registrado en <code>plan.md</code> y <code>log.md</code>; la cola de repaso y el progreso quedan actualizados y el estado persistido apunta al siguiente paso.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> El estado persistido queda en el último estado completado; el paso no se registra.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Estudiar” en una unidad de estudio.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema lanza el proceso del Agente de la unidad de estudio retomando su conversación (<code>--resume</code>) y muestra un indicador de carga.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Sistema recalcula el progreso y actualiza en la TopBar la barra de progreso (tiempo hecho, total y restante) y los repasos de hoy (hechos / total).</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- Punto de extensión: “RepasosVencidos”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- Si se hicieron repasos, el Sistema pregunta “¿Seguís con el plan?” con los botones “Seguir” y “Cortar acá”, y el Estudiante presiona “Seguir”.</td><td valign="top">5- El Estudiante presiona “Cortar acá”.<br>5.1- Sigue en el paso 10.</td></tr>
<tr><td colspan="2" valign="top">6- El Sistema determina el paso según el plan y se queda con el primero que aplique:<br>- hay un estado guardado en curso: lo retoma desde el comienzo de ese estado;<br>- hay un tema con todos sus subtemas aprobados (con o sin deuda) y sin quiz intermedio;<br>- hay un subtema pendiente;<br>- todos los subtemas están cerrados y el examen final está pendiente;<br>- el examen final ya está hecho.</td><td valign="top">6- El examen final ya está hecho.<br>6.1- El Sistema muestra “Terminaste el plan. Podés hacer un repaso dirigido de lo que fallaste”.<br>6.2- Sigue en el paso 10.</td></tr>
<tr><td colspan="2" valign="top">7- Punto de extensión: “PasoDelPlan”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">8- El Sistema muestra el resumen del paso: puntaje, barra de progreso con el avance de este paso, tiempo real y estimado, factor de ritmo y el siguiente paso con su duración estimada.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">9- El Sistema pregunta “¿Seguís?” con los botones “Seguir” y “Terminar por hoy”, y el Estudiante presiona “Terminar por hoy”.</td><td valign="top">9- El Estudiante presiona “Seguir”.<br>9.1- El Sistema termina el proceso del Agente de este paso.<br>9.2- Vuelve al paso 2.</td></tr>
<tr><td colspan="2" valign="top">10- El Sistema termina el proceso del Agente del paso.<br>11- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">- Si la app se cierra durante el paso, el estado persistido es el del final del último estado completado. El próximo “Estudiar” retoma ese estado y lo repite completo (RN-04, RN-05).<br>- Si el proceso del Agente termina con error, el Sistema muestra “Se perdió la conexión con el agente” con el botón “Reintentar”, que relanza el proceso con <code>--resume</code> y repite el estado en curso. Si no se reintenta, finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>next</code>; project-map.md (máquina de estados v2: INICIO, ELEGIR_PASO, RESUMEN).<br>- [ABIERTO] Punto de entrada en la UI: se quitó el botón “Siguiente paso” de la TopBar. “Estudiar” es un nombre propuesto.<br>- Un proceso del Agente por paso, vivo durante todo el paso. El chat del panel Tutor se habilita recién al empezar el paso y va a ese proceso; fuera de un paso no hay chat (RN-03).<br>- El Sistema no sugiere días ni ritmo: cuándo y cuánto estudiar lo decide el Estudiante.<br>- Reglas de negocio: RN-01, RN-03, RN-04, RN-05.</td></tr>
</table>
