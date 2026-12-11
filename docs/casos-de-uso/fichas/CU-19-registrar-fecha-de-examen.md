# CU-19 · Registrar fecha de examen

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-19</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Registrar fecha de examen</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite cargar o corregir la fecha de examen de una unidad de estudio sin volver a inicializar su plan.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">Hay al menos una unidad de estudio registrada.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La unidad de estudio tiene la fecha de examen nueva; el calendario y la tarjeta Examen del Resumen quedan actualizados.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> La fecha de examen no cambia.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Editar fecha de examen” en el calendario, sobre un examen o sobre un día.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema muestra los campos:<br>- Unidad de estudio: selección de una opción entre las unidades de estudio registradas; se muestra el nombre, en orden alfabético. Obligatorio; precargado si se eligió un examen.<br>- Fecha del examen: campo tipo calendario, obligatorio; precargado con la fecha actual de la unidad de estudio, si existe, o con el día elegido.<br>Debajo se muestran los botones “Guardar” y “Cancelar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Estudiante completa los campos y presiona “Guardar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Sistema valida que la fecha sea de hoy en adelante.</td><td valign="top">4- La fecha es anterior a hoy.<br>4.1- El Sistema muestra “La fecha ya pasó. ¿Guardarla igual?” con los botones “Guardar igual” y “Cambiar”.<br>4.2- Si el Estudiante presiona “Cambiar”, vuelve al paso 2. Si presiona “Guardar igual”, sigue en el paso 5.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema guarda la fecha en la configuración de la unidad de estudio y actualiza el calendario.<br>6- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">El Estudiante puede presionar “Cancelar” en cualquier momento. La fecha no cambia y finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (en el calendario se anotan las fechas de examen junto con la unidad de estudio); study-skills (<code>config.md</code> guarda la fecha; la escribe <code>init</code>).<br>- [ABIERTO] Dónde se guarda: editando <code>config.md</code> directamente o en el estado de la app.<br>- Reglas de negocio: RN-06.</td></tr>
</table>
