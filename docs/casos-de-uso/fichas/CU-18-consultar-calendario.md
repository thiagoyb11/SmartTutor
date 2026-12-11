# CU-18 · Consultar calendario

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-18</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Consultar calendario</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Muestra en un calendario mensual los repasos que vencen cada día y las fechas de examen de todas las unidades de estudio.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">Ninguna.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> Se muestra el mes con los repasos por día y los exámenes.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No aplica: es una consulta sin validaciones.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Calendario” en el Sidebar.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema calcula, para el mes actual, los repasos que vencen cada día y las fechas de examen de todas las unidades de estudio.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Sistema muestra la grilla mensual (de lunes a domingo) con el título del mes, el día actual resaltado, en cada día la cantidad de repasos que vencen y los exámenes con su nombre, y la leyenda “Repasos que vencen” / “Examen”. El panel Tutor se oculta.<br>Punto de extensión: “EditarFecha”.</td><td valign="top">3- El Estudiante cambia de mes.<br>3.1- Vuelve al paso 2 con el mes elegido.<br><br>3- El Estudiante presiona un examen.<br>3.1- El Sistema abre el Resumen de la unidad de estudio de ese examen.<br>3.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">4- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">—</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (calendario con fechas de examen por unidad de estudio, vinculadas a su carpeta); project-map.md (repasos por día calculados por el motor; chat oculto en Calendario); UI <code>CalendarView</code>.<br>- El control para cambiar de mes no existe en el shell de UI actual: es una propuesta.</td></tr>
</table>
