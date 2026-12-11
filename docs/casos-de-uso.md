# Casos de uso — SmartTutor

Marcá cada caso cuando esté diseñado.

El modelo completo está en [`casos-de-uso/`](casos-de-uso/README.md): diagrama, una ficha por caso de uso en `casos-de-uso/fichas/` y [`backlog.md`](backlog.md). Esta lista indica en qué caso de uso (CU) quedó cada ítem.

Los ítems marcados se cubrieron con una **propuesta de la IA para revisar**: el diseño está hecho, pero las decisiones siguen siendo tuyas.

## Actores

- **Estudiante** — principal
- **Agente (Claude Code + smart-tutor-skills)** — secundario, *sistema externo*. Decidido en el modelo: es un actor, no parte del sistema, porque es un proceso aparte (`claude -p`) con el que el backend se comunica por stdin/stdout. La máquina de estados y el motor de estudio sí quedan dentro del sistema.
- **Campus UTN (MCP)** — futuro (diagrama futuro)

## v1 — Unidades de estudio

- [x] 1. Crear unidad de estudio (lo que se prepara para un examen) → CU-01 Crear unidad de estudio
- [x] 2. Inicializar plan de estudio (cargar material, dividir en temas/subtemas) → CU-02 Inicializar plan de estudio
- [x] 3. Navegar unidades de estudio y lecturas (sidebar, búsqueda) → CU-16 Consultar lectura
- [x] 4. Registrar fecha de examen → CU-19 Registrar fecha de examen (extiende CU-18)

## v1 — Ciclo de estudio

- [x] 5. Iniciar siguiente paso de estudio (`study:next`) → CU-04 Estudiar siguiente paso
- [x] 6. Retomar paso interrumpido → CU-04, paso 6 (estado guardado) y flujo de excepción
- [x] 7. Realizar repasos espaciados → CU-05 Realizar repasos espaciados (extiende CU-04)
- [x] 8. Rendir pretest → CU-06 Estudiar subtema, pasos 3–4
- [x] 9. Leer lectura → CU-06, pasos 5–7
- [x] 10. Hacer recuerdo libre → CU-06, pasos 8–10
- [x] 11. Responder cuestionario de subtema (con confianza) → CU-11 Responder cuestionario (incluido por CU-06 y los demás cuestionarios)
- [x] 12. Recibir reexplicación → CU-07 Rendir revancha, pasos 2–3
- [x] 13. Rendir revancha → CU-07 (extiende CU-06)
- [x] 14. Decidir ante deuda (seguir con `[!]` / releer) → CU-07, flujo alternativo del paso 6
- [x] 15. Rendir quiz intermedio de tema → CU-08 Rendir quiz intermedio
- [x] 16. Rendir examen final → CU-09 Rendir examen final
- [x] 17. Revisar corrección del examen → CU-09, paso 8
- [x] 18. Ver resumen del paso → CU-04, paso 8
- [x] 19. Pausar / reanudar sesión → CU-13 Pausar y reanudar estudio

## v1 — Tutor

- [x] 20. Chatear con el tutor → CU-14 Consultar al tutor
- [x] 21. Pedir pista durante un quiz (limita la confianza a 1) → CU-15 Pedir pista (extiende CU-11)

## v1 — Seguimiento

- [x] 22. Consultar resumen de la unidad de estudio (stat cards, gráfico de tiempo) → CU-17 Consultar resumen de la unidad de estudio
- [x] 23. Ver progreso y tiempo restante → CU-17 (tarjetas y TopBar)
- [x] 24. Ver repasos de hoy → CU-17 (TopBar e ítem "Hoy")
- [x] 25. Consultar calendario → CU-18 Consultar calendario

## v1 — Agregados al modelar

No estaban en la lista original; salen de la documentación (ROADMAP y study-skills).

- [x] Configurar agente (detectar Claude Code, sesión, study-skills) → CU-03
- [x] Realizar repaso dirigido (`/study:review`) → CU-10
- [x] Practicar con quiz suelto (`/study:quiz`) → CU-12

## Futuro

Están en el diagrama futuro (`casos-de-uso/diagrama-casos-de-uso-futuro`), pero sin ficha: quedan sin marcar hasta que entren al alcance.

- [ ] 26. Elegir agente (Codex, modelos locales) → CU-F3
- [ ] 27. Importar material desde el campus (fechas, contenidos, descarga) → CU-F1 y CU-F2
- [ ] 28. Iniciar sesión con cuenta de SmartTutor → **no modelado todavía**; sería precondición de CU-F4 y CU-F5
- [ ] 29. Sincronizar material en la nube → CU-F4
- [ ] 30. Gestionar suscripción → CU-F5

## Pendientes de decidir

- [x] ¿Casos 8–14 separados o como un solo "Estudiar subtema" con `<<include>>` / `<<extend>>`? → Propuesta aplicada: un solo CU-06 "Estudiar subtema" (8–10 son pasos de su flujo), CU-11 "Responder cuestionario" como `<<include>>` y CU-07 "Rendir revancha" (12–14) como `<<extend>>` de CU-06.
- [ ] Punto de entrada en la UI para el caso 5 (se quitó el botón "Siguiente paso") → sigue abierto; en las fichas figura "Estudiar" como nombre propuesto. Spike SPK-01 ([SMARTT-23](https://thiagoyorisbertschi.atlassian.net/browse/SMARTT-23)).
- [ ] ¿Agregar casos no documentados? (renombrar/eliminar unidad de estudio, configuración, etc.) → Se agregó "Configurar agente" (CU-03). Renombrar y eliminar unidad de estudio siguen sin modelar.
