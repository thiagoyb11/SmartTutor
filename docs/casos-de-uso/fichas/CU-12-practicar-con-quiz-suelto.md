# CU-12 · Practicar con quiz suelto

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-12</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Practicar con quiz suelto</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite practicar un tema o subtema puntual con un quiz fuera del orden del plan, sin umbral ni cambio de estado de los subtemas.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- La unidad de estudio tiene plan de estudio.<br>- No hay un paso de estudio en curso en la unidad de estudio.<br>- El agente está configurado y disponible.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La cola de repaso queda actualizada y el log tiene la fila del quiz; ningún subtema cambia de estado.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se registra nada.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Practicar” en el Resumen de una unidad de estudio.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema muestra los campos:<br>- Alcance: selección de una opción entre “Todo lo estudiado” y cada tema y subtema del plan (se muestra id y título); obligatorio, por defecto “Todo lo estudiado”.<br>- Cantidad de preguntas: campo numérico, obligatorio, solo enteros positivos, por defecto 8.<br>Debajo se muestra el botón “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Estudiante completa los campos y presiona “Empezar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Agente genera las preguntas a partir de los puntos clave del alcance, dando más peso a los conceptos de la cola de ese alcance. Con “Todo lo estudiado”, mezcla los subtemas ya estudiados, intercalados y ponderados por peso.</td><td valign="top">4- El alcance es “Todo lo estudiado” y todavía no hay subtemas estudiados.<br>4.1- El Sistema muestra “Todavía no estudiaste ningún subtema; elegí un tema o subtema”.<br>4.2- Vuelve al paso 2.</td></tr>
<tr><td colspan="2" valign="top">5- include(Responder cuestionario), con confianza y feedback inmediato.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- El Sistema calcula el puntaje y la calibración, agrega la fila del quiz al log y muestra el resumen con una sugerencia de próximo paso.<br>7- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">- El Estudiante puede presionar “Cancelar” antes de empezar. No se registra nada y finaliza el CU.<br>- Si la app se cierra durante el quiz, no se registra el log del quiz y las respuestas ya registradas en la cola se conservan.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>quiz</code>.<br>- [ABIERTO] Punto de entrada en la UI: “Practicar” es un nombre propuesto.<br>- No hay umbral ni cambio de estado de los subtemas.</td></tr>
</table>
