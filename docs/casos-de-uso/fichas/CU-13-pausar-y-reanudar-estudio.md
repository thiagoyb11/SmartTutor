# CU-13 · Pausar y reanudar estudio

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-13</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Pausar y reanudar estudio</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite cortar en medio de un subtema y retomarlo después sin que el tiempo de pausa cuente como tiempo de estudio.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">Hay un subtema en curso.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El tiempo de la pausa no se suma a la medición del subtema y el estudio continúa desde el estado previo.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No aplica: el caso de uso no tiene validaciones que impidan su objetivo.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Pausar” durante un subtema.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema detiene el reloj, registra el inicio de la pausa, guarda el estado previo y persiste el estado de la sesión como pausado.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Sistema muestra “Estudio en pausa” sobre la vista central con el botón “Reanudar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Estudiante presiona “Reanudar”.</td><td valign="top">4- El Estudiante cierra la app con el estudio en pausa.<br>4.1- El estado queda pausado.<br>4.2- Al iniciar la próxima sesión de estudio, el subtema se retoma y el reloj se reanuda sin contar la pausa.<br>4.3- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema suma la duración de la pausa al tiempo pausado, reanuda el reloj y vuelve al estado previo.</td><td valign="top">5- La pausa se pidió durante un cuestionario.<br>5.1- El Sistema vuelve al comienzo de ese cuestionario, que se repite completo (RN-05).<br>5.2- Sigue en el paso 6.</td></tr>
<tr><td colspan="2" valign="top">6- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">—</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: project-map.md (estado global PAUSADO; reloj con inicio, pausado_min y pausa_desde; el tiempo lo mide la app); study-skills <code>next</code> (pause/resume).<br>- El tiempo lo mide el Sistema, no el Agente (RN-01). El estado se persiste al pausar (RN-04).<br>- “Pausar” y “Reanudar” no existen en el shell de UI actual: los nombres son una propuesta.</td></tr>
</table>
