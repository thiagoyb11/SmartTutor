# Casos de uso — SmartTutor

Marcá cada caso cuando esté diseñado.

## Actores

- **Estudiante** — principal
- **Agente (Claude Code)** — secundario (decidir si es actor o parte del sistema)
- **Campus UTN (MCP)** — futuro

## v1 — Unidades de estudio

- [ ] 1. Crear unidad de estudio (materia/parcial)
- [ ] 2. Inicializar plan de estudio (cargar material, dividir en temas/subtemas)
- [ ] 3. Navegar materias y lecturas (sidebar, búsqueda)
- [ ] 4. Registrar fecha de examen

## v1 — Ciclo de estudio

- [ ] 5. Iniciar siguiente paso de estudio (`study:next`)
- [ ] 6. Retomar paso interrumpido
- [ ] 7. Realizar repasos espaciados
- [ ] 8. Rendir pretest
- [ ] 9. Leer lectura
- [ ] 10. Hacer recuerdo libre
- [ ] 11. Responder cuestionario de subtema (con confianza)
- [ ] 12. Recibir reexplicación
- [ ] 13. Rendir revancha
- [ ] 14. Decidir ante deuda (seguir con `[!]` / releer)
- [ ] 15. Rendir quiz intermedio de tema
- [ ] 16. Rendir examen final
- [ ] 17. Revisar corrección del examen
- [ ] 18. Ver resumen del paso
- [ ] 19. Pausar / reanudar sesión

## v1 — Tutor

- [ ] 20. Chatear con el tutor
- [ ] 21. Pedir pista durante un quiz (limita la confianza a 1)

## v1 — Seguimiento

- [ ] 22. Consultar resumen de la materia (stat cards, gráfico de tiempo)
- [ ] 23. Ver progreso y tiempo restante
- [ ] 24. Ver repasos de hoy
- [ ] 25. Consultar calendario

## Futuro

- [ ] 26. Elegir agente (Codex, modelos locales)
- [ ] 27. Importar material desde el campus (fechas, contenidos, descarga)
- [ ] 28. Iniciar sesión con cuenta de SmartTutor
- [ ] 29. Sincronizar material en la nube
- [ ] 30. Gestionar suscripción

## Pendientes de decidir

- [ ] ¿Casos 8–14 separados o como un solo "Estudiar subtema" con `<<include>>` / `<<extend>>`? (13 y 14 encajan como `<<extend>>`)
- [ ] Punto de entrada en la UI para el caso 5 (se quitó el botón "Siguiente paso")
- [ ] ¿Agregar casos no documentados? (renombrar/eliminar materia, configuración, etc.)
