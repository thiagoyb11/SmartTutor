# CU-16 · Consultar lectura

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-16</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Consultar lectura</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Permite releer en cualquier momento una lectura ya generada de una unidad de estudio, eligiéndola desde el Sidebar, desde el Plan de la unidad o con la búsqueda.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Baja</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">—</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- La unidad de estudio tiene plan de estudio.<br>- No hay un cuestionario en curso.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> La lectura se muestra en la vista central.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se muestra la lectura.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el Estudiante presiona una lectura de una unidad de estudio en el Sidebar. Debajo de la unidad, los temas son rótulos y cada lectura generada se muestra con su id, título y un ícono de estado: check verde (aprobado), x roja (con deuda) o “…” azul (en curso). Las lecturas no generadas y los temas sin lecturas no aparecen.</td><td valign="top">1- El Estudiante presiona “Buscar” (⌘K).<br>1.1- El Sistema muestra el campo Búsqueda: campo de texto, obligatorio.<br>1.2- El Estudiante escribe y el Sistema lista las unidades de estudio y lecturas cuyo título contiene el texto (se muestra id y título).<br>1.3- El Estudiante elige una lectura y sigue en el paso 2.<br><br>1- El Estudiante abre el panel de la unidad, va a la pestaña Plan y presiona una lectura generada.<br>1.1- Sigue en el paso 2.</td></tr>
<tr><td colspan="2" valign="top">2- El Sistema lee el archivo Markdown de la lectura.</td><td valign="top">2- El archivo no existe o no se puede leer.<br>2.1- El Sistema muestra “No se pudo abrir la lectura” con el motivo.<br>2.2- Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">3- El Sistema renderiza el Markdown de la lectura en la vista central y actualiza el breadcrumb con la unidad de estudio y la lectura. Entre el título y el texto muestra una tarjeta con las propiedades del subtema, cada una con su ícono: estado, tema, tiempo estimado, pretest, quiz, inicio, cierre, tiempo, pausa y fuente (solo las que tienen dato).<br>4- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">—</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: ROADMAP.md (motor de Markdown para el resumen); project-map.md (Sidebar tipo Obsidian, con una carpeta por unidad de estudio y sus lecturas); UI <code>Sidebar</code>, <code>ArbolLecturas</code>, <code>SidebarSearch</code>, <code>PanelUnidad</code>, <code>LecturaView</code>.<br>- Diseño del árbol, del panel y de la lectura: decisión del Estudiante (2026-12-15, HU-08).<br>- Las lecturas pendientes solo se ven en la pestaña Plan, con “-” azul, y no se pueden abrir: la lectura se genera al empezar el subtema.<br>- El render admite Markdown con GFM, LaTeX (con química), Mermaid, código con colores, callouts de Obsidian y resaltado <code>==…==</code>.<br>- Es una consulta: no cambia el estado del plan.<br>- [ABIERTO] Alcance de la búsqueda: solo títulos o también el contenido de las lecturas.<br>- Reglas de negocio: RN-12 (durante un cuestionario el Sidebar está bloqueado).</td></tr>
</table>
