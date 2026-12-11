# CU-06 · Estudiar subtema

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-06</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Estudiar subtema</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Guía al Estudiante por un subtema del plan (pretest, lectura, recuerdo libre y quiz) y lo cierra según el umbral de aprobación.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- Hay una sesión de estudio iniciada en la unidad de estudio.<br>- El subtema es el siguiente pendiente del plan o el estado guardado en curso.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> El subtema queda aprobado [x] o aprobado con deuda [!]; su lectura queda guardada; la cola de repaso tiene las respuestas del quiz; el tiempo medido, el factor de ritmo y el progreso quedan actualizados.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> El subtema queda en curso [~] y puede retomarse desde el último estado completado.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el siguiente paso de la sesión de estudio es un subtema pendiente.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema marca el subtema como en curso [~] y empieza a medir el tiempo.</td><td valign="top">2- El subtema ya estaba en curso desde una sesión anterior.<br>2.1- Si estaba en pausa, el Sistema reanuda el reloj sin contar la pausa.<br>2.2- Si no estaba en pausa, el Sistema marca la medición del tiempo como descartada (“retomado de otra sesión”).<br>2.3- Sigue en el paso 3.</td></tr>
<tr><td colspan="2" valign="top">3- Pretest: el Agente genera 2 o 3 preguntas de opción múltiple sobre los puntos clave del subtema.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- include(Responder cuestionario), sin confianza, con feedback solo ✅/❌ y sin registrar en la cola de repaso.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- Si la lectura del subtema no existe, el Agente la escribe en Markdown (teoría y ejemplos con citas a la fuente) en <code>study/lecturas/&lt;id&gt; - &lt;título&gt;.md</code>, mientras el Sistema muestra un indicador de carga.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- El Sistema muestra la lectura en la vista central, encabezada por “Mientras leés, buscá:” con las preguntas del pretest reformuladas, y la agrega al Sidebar con estado “en curso”.</td><td valign="top">6- El Estudiante elige estudiar del material original.<br>6.1- El Sistema muestra el archivo y el rango de páginas de la fuente del subtema.<br>6.2- Sigue en el paso 7.</td></tr>
<tr><td colspan="2" valign="top">7- El Estudiante lee y presiona “Terminé de leer”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">8- Recuerdo libre: el Sistema oculta la lectura y muestra el campo:<br>- Lo que recordás: área de texto, obligatoria, máximo 4096 caracteres.<br>Debajo se muestra el botón “Enviar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">9- El Estudiante escribe, sin mirar la lectura, las ideas principales y presiona “Enviar”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">10- El Agente compara lo escrito con los puntos clave y el Sistema muestra lo cubierto (✅), lo impreciso corregido (⚠️) y lo que faltó (❌).</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">11- Quiz: el Agente genera 5 preguntas: 3 o 4 del subtema, 1 o 2 acumulativas de subtemas anteriores y al menos 1 de respuesta corta.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">12- include(Responder cuestionario), con confianza y feedback inmediato.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">13- El Sistema calcula el puntaje solo con las preguntas del subtema y lo compara con el umbral. Si no lo alcanza: Punto de extensión: “QuizNoAprobado”.</td><td valign="top">13- El subtema quedó marcado para releer.<br>13.1- Vuelve al paso 6 y, al terminar la lectura, sigue en el paso 11 con preguntas nuevas.</td></tr>
<tr><td colspan="2" valign="top">14- El Sistema cierra el subtema: mide el tiempo, ajusta el factor de ritmo, marca el estado ([x] o [!]), escribe el resultado en <code>plan.md</code> y <code>log.md</code> y recalcula el progreso.<br>15- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">- Entre los pasos 3 y 13 el Estudiante puede pausar el estudio. Punto de extensión: “Pausa”.<br>- Si la app se cierra, al volver se repite completo el estado en curso: pretest, lectura, recuerdo libre o quiz (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>next</code> (Ciclo de subtema); project-map.md (SUBTEMA: PRETEST → LECTURA → RECUERDO_LIBRE → QUIZ).<br>- [ABIERTO] Señal de “lectura lista”: eventos de herramientas en stdout o file watcher.<br>- Mientras lee, el Estudiante puede usar el panel Tutor, que es ortogonal al ciclo.<br>- El recuerdo libre no cuenta para el umbral. Las preguntas acumulativas se registran con su subtema original y no cuentan para el umbral.<br>- Reglas de negocio: RN-01, RN-04, RN-08, RN-09, RN-10, RN-12.</td></tr>
</table>
