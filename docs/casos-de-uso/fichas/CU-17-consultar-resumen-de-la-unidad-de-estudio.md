# CU-17 · Consultar resumen de la unidad de estudio

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-17</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Consultar resumen de la unidad de estudio</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Muestra de un vistazo cómo va el estudio de una unidad de estudio: progreso, tiempo restante, repasos vencidos, fecha de examen y tiempo de estudio por día.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">La unidad de estudio tiene plan de estudio.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> Se muestran los indicadores de la unidad de estudio, calculados con los datos actuales.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> Si el plan no se puede leer, no se muestran indicadores y el Sistema informa el error.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona el nombre de una unidad de estudio en el Sidebar o “Hoy”. El Sistema abre el panel de la unidad en la pestaña Inicio; las otras pestañas son Plan e Historial.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema recalcula el progreso a partir del plan, la cola de repaso y el log, sin usar al Agente.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Sistema muestra cuatro tarjetas:<br>- Progreso: porcentaje y tiempo hecho del total.<br>- Tiempo restante: estimado, con el factor de ritmo.<br>- Repasos vencidos: cantidad, y cuántos con falsa seguridad.<br>- Examen: fecha y días que faltan.</td><td valign="top">3- La unidad de estudio no tiene fecha de examen.<br>3.1- La tarjeta Examen muestra “Sin fecha”.<br>3.2- Sigue en el paso 4.</td></tr>
<tr><td colspan="2" valign="top">4- El Sistema muestra el gráfico “Tiempo de estudio”: barras por día apiladas en lectura, cuestionarios y repasos, con el total de sesiones y horas, y el control Rango con las opciones 7D, 2S, 1M y Todo (por defecto 2S).</td><td valign="top">4- El Estudiante elige otro rango.<br>4.1- El Sistema recalcula el gráfico y los totales para ese rango.<br>4.2- Sigue en el paso 5.</td></tr>
<tr><td colspan="2" valign="top">5- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">—</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (barras de progreso, objetivos diarios, tiempo estimado, total y transcurrido); study-skills <code>status</code>; UI <code>PanelUnidad</code>, <code>StudyTimeChart</code>, <code>TopBar</code>.<br>- La TopBar no muestra la barra de progreso (decisión del Estudiante, 2026-12-15): el progreso está en la pestaña Inicio. La TopBar muestra los repasos de hoy (hechos / total).<br>- La pestaña Inicio muestra las cuatro tarjetas del paso 3, el siguiente paso, el factor de ritmo (con la tendencia y el tiempo de la última lección) y el avance y el puntaje de cada tema, leídos de <code>study/</code>; los valores definitivos llegan con el motor (TEC-04, HU-35). El gráfico del paso 4 se muestra en la pestaña Historial (decisión del Estudiante, 2026-12-16).<br>- study-skills no tiene objetivos diarios: el “objetivo de hoy” son los repasos que vencen hoy, calculados por el motor (RN-01).<br>- Lo único que escribe es el encabezado de progreso de <code>plan.md</code> al recalcular.</td></tr>
</table>
