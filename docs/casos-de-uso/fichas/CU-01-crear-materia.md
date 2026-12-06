# CU-01 · Crear materia

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-01</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Crear materia</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite al Estudiante dar de alta una materia (o parcial) vinculada a la carpeta que contiene su material de estudio, y deja su plan de estudio inicializado.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">El agente está configurado y disponible.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La materia queda registrada, vinculada a su carpeta, con su plan de estudio inicializado y visible en el Sidebar.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se registra la materia, o queda registrada como “sin plan” si la inicialización del plan no se completó.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona “Agregar materia” en el Sidebar.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema muestra el selector de carpetas del sistema operativo con el campo:<br>- Carpeta de la materia: selección de carpeta, obligatoria. Solo permite carpetas locales con permiso de lectura y escritura.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Estudiante selecciona la carpeta y presiona “Abrir”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Sistema valida que:<br>- la carpeta no esté registrada como otra materia;<br>- la carpeta contenga al menos un archivo de estudio (<code>.pdf</code>, <code>.pptx</code>, <code>.key</code>, <code>.docx</code>, <code>.md</code>, <code>.tex</code>, <code>.txt</code>, <code>.ipynb</code> o código).</td><td valign="top">4- La carpeta ya está registrada como materia.<br>4.1- El Sistema muestra el mensaje “Esta carpeta ya es la materia &lt;nombre&gt;”.<br>4.2- El Estudiante presiona “Aceptar”.<br>4.3- El Sistema abre el Resumen de esa materia.<br>4.4- Finaliza el CU.<br><br>4- La carpeta no tiene archivos de estudio.<br>4.1- El Sistema muestra el mensaje “No se encontró material de estudio en la carpeta. ¿Continuar igual?” con los botones “Continuar” y “Cancelar”.<br>4.2- Si el Estudiante presiona “Continuar”, sigue en el paso 5. Si presiona “Cancelar”, finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">5- El Sistema muestra el campo:<br>- Nombre de la materia: campo de texto, obligatorio, máximo 80 caracteres, precargado con el nombre de la carpeta.<br>Debajo se muestra el botón “Crear”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- El Estudiante confirma o modifica el nombre y presiona “Crear”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">7- El Sistema valida que el nombre no esté vacío y que no lo use otra materia registrada.</td><td valign="top">7- El nombre está vacío o repetido.<br>7.1- El Sistema muestra debajo del campo “Ingresá un nombre que no use otra materia”.<br>7.2- Vuelve al paso 5.</td></tr>
<tr><td colspan="2" valign="top">8- El Sistema registra la materia vinculada a la carpeta.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">9- include(Inicializar plan de estudio)</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">10- El Sistema muestra la materia en el Sidebar, dentro de “Materias”, con su entrada “Resumen” y sus lecturas, y abre el Resumen de la materia.<br>11- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">- El Estudiante puede presionar “Cancelar” entre los pasos 2 y 6. El Sistema no registra la materia y finaliza el CU.<br>- Si la inicialización del plan no se completa, la materia queda registrada como “sin plan” y su Resumen muestra el botón “Inicializar plan”. Finaliza el CU.</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (división por materia o parcial, como las carpetas de Claude Desktop); project-map.md (Folder model).<br>- Cada materia tiene una sola conversación con el Agente, que se crea con la primera solicitud y se reutiliza siempre (RN-02).<br>- Si la carpeta ya contiene <code>study/</code> de un uso previo de study-skills, la inicialización detecta el plan existente y no lo pisa.<br>- El botón “Agregar materia” no existe en el shell de UI actual: el nombre es una propuesta.</td></tr>
</table>
