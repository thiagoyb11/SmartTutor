# CU-14 · Consultar al tutor

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-14</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Consultar al tutor</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite al Estudiante resolver dudas de teoría en el panel Tutor; el Agente responde a partir del material de la unidad de estudio.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- El Estudiante está dentro de una unidad de estudio (el panel Tutor no se muestra en el Calendario).<br>- No hay un examen final en curso.<br>- El agente está configurado y disponible.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El Estudiante recibe la respuesta y el intercambio queda en la conversación de la unidad de estudio.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se obtiene respuesta; el mensaje queda en el panel marcado como no enviado.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante escribe su duda en el campo “Preguntale al tutor…” del panel Tutor (campo de texto, obligatorio) y presiona “Enviar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema valida que el mensaje no esté vacío y lo muestra en el panel.</td><td valign="top">2- El mensaje está vacío.<br>2.1- El Sistema no envía el mensaje.<br>2.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">3- El Sistema envía el mensaje al proceso del chat de la unidad de estudio, que corre sobre una copia de la conversación (<code>--fork-session</code>) y en paralelo al paso en curso, si lo hay.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Agente ubica el tema en el plan y responde a partir del material, con explicación, ejemplos o comparaciones y la cita a la fuente. Si el concepto está en la cola de repaso, enfoca la explicación en lo que se confundía.</td><td valign="top">4- El tema todavía no se estudió en el plan.<br>4.1- El Agente lo explica igual y avisa en qué subtema está (“esto es el 3.2, lo vas a ver en detalle ahí”).<br>4.2- Sigue en el paso 5.<br><br>4- La consulta está fuera de los contenidos de la unidad de estudio.<br>4.1- El Agente responde que solo puede ayudar con los contenidos de esta unidad de estudio.<br>4.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema muestra la respuesta a medida que llega, con el botón “Detener”.</td><td valign="top">5- El Estudiante presiona “Detener”.<br>5.1- El Sistema interrumpe la respuesta sin terminar el proceso del paso y deja visible lo recibido hasta ese momento.<br>5.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">6- El Agente cierra con una pregunta de chequeo y ofrece practicar el subtema con un quiz.<br>7- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si el Agente no responde o termina con error, el Sistema marca el mensaje como no enviado y muestra el botón “Reintentar”, que vuelve al paso 3. Si no se reintenta, finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>tutor</code> y <code>references/tutor.md</code>; project-map.md (tutor ortogonal, disponible en cualquier estado salvo el examen final; chat ligado a la conversación <code>--resume</code> de la unidad de estudio); UI <code>ChatPanel</code>.<br>- Si la pregunta de chequeo sale bien y el concepto estaba en la cola, no se actualiza la racha: eso solo pasa en los repasos.<br>- Las preguntas se limitan a los contenidos de la unidad de estudio entera, no solo del paso en curso (decisión del 2026-12-14).<br>- [ABIERTO] Mecanismo de guard rails (RN-07).<br>- Si el Estudiante pide algo que afecta el estudio (por ejemplo, repasar un tema en el que no se siente seguro), el Agente emite una operación estandarizada. El Sistema la acepta solo si no hay un paso en curso, y el repaso pedido se hace en el próximo paso; si no, la rechaza y el Agente le explica al Estudiante que puede pedirlo al terminar el paso (RN-14).<br>- Reglas de negocio: RN-02, RN-03, RN-07, RN-14.</td></tr>
</table>
