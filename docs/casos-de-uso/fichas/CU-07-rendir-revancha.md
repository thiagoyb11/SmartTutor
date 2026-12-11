# CU-07 · Rendir revancha

<table>
<colgroup><col width="22%"><col width="39%"><col width="39%"></colgroup>
<tr><th align="left">ID</th><td colspan="2">CU-07</td></tr>
<tr><th align="left">Nombre</th><td colspan="2">Rendir revancha</td></tr>
<tr><th align="left">Breve descripción</th><td colspan="2">Da al Estudiante una segunda oportunidad sobre los conceptos fallados en el quiz de un subtema, con re-explicación y 3 preguntas nuevas, y resuelve si el subtema queda aprobado, con deuda o para releer.</td></tr>
<tr><th align="left">Prioridad</th><td colspan="2">Alta</td></tr>
<tr><th align="left">Complejidad</th><td colspan="2">Media</td></tr>
<tr><th align="left">Actor principal</th><td colspan="2">Estudiante</td></tr>
<tr><th align="left">Actores secundarios</th><td colspan="2">Agente IA (Claude Code + smart-tutor-skills)</td></tr>
<tr><th align="left">Precondiciones</th><td colspan="2">- El quiz del subtema en curso terminó por debajo del umbral.<br>- Ese quiz todavía no tuvo revancha.</td></tr>
<tr><th align="left" rowspan="2">Postcondiciones</th><td colspan="2"><b>Éxito:</b> Queda registrado el resultado de la revancha y el subtema queda aprobado [x], aprobado con deuda [!] o marcado para releer.</td></tr>
<tr><td colspan="2"><b>Fracaso:</b> No se registra resultado de revancha; el subtema queda en el estado previo a la revancha.</td></tr>
<tr><th align="left" colspan="2">Flujo Principal</th><th align="left">Flujo Alternativo</th></tr>
<tr><td colspan="2" valign="top">1- El caso de uso comienza cuando el quiz de un subtema termina con un puntaje menor al umbral.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">2- El Sistema pasa al estado de re-explicación con los conceptos fallados en el contexto del paso.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">3- El Agente re-explica solo los conceptos fallados, empezando por “¿Por qué elegiste esa?”.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">4- El Agente genera 3 preguntas nuevas sobre esos conceptos, desde ángulos distintos a los del quiz.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">5- include(Responder cuestionario), con confianza y feedback inmediato.</td><td valign="top"></td></tr>
<tr><td colspan="2" valign="top">6- El Sistema valida que el Estudiante haya acertado al menos 2 de las 3 preguntas.</td><td valign="top">6- Acertó menos de 2.<br>6.1- El Sistema muestra “No llegaste en la revancha. ¿Releés ahora o seguís?” con los botones “Releer” y “Seguir”.<br>6.2- Si el Estudiante presiona “Seguir”, el Sistema marca el subtema como aprobado con deuda [!]. Sus conceptos ya están en la cola de repaso. Finaliza el CU.<br>6.3- Si presiona “Releer”, el Sistema marca el subtema para releer. Finaliza el CU.</td></tr>
<tr><td colspan="2" valign="top">7- El Sistema marca el subtema como aprobado [x] y anota el resultado; por ejemplo, “3/5 (60%) · revancha 2/3”.<br>8- Finaliza el CU.</td><td valign="top"></td></tr>
<tr><th align="left">Flujos de excepción</th><td colspan="2">Si la app se cierra, al volver se repite completo el estado en curso: re-explicación, revancha o decisión (RN-05).</td></tr>
<tr><th align="left">Observaciones</th><td colspan="2">- Fuente: study-skills <code>next</code> (Umbral para avanzar); project-map.md (REEXPLICACION → REVANCHA → DECISION_DEUDA; decisión del alumno: “releer” vuelve a la lectura y repite el quiz con preguntas nuevas).<br>- Las transiciones salen del archivo de transiciones estático (modelo de persistencia confirmado el 2026-12-04): el Agente no modifica la máquina de estados.<br>- [ABIERTO] Si el quiz que se repite después de releer vuelve a tener revancha.<br>- Reglas de negocio: RN-08, RN-09.</td></tr>
</table>
