# smart-tutor-skills

Fork de [study-skills](https://github.com/thiagoyb11/study-skills) adaptado a SmartTutor (SPK-11).

- La app lo carga con `--plugin-dir` en cada instancia del agente; no se instala en el Claude Code del Estudiante.
- Tiene nombre propio para no chocar con el plugin `study` si el Estudiante lo tiene instalado.
- Diferencias con el original:
  - El agente no conduce el ciclo de estudio ni corre `study.py`: eso lo hace la app.
  - No hay integración con Obsidian: la app es el entorno donde se lee y se estudia.
  - El agente no usa AskUserQuestion. Cuando necesita algo del Estudiante, devuelve un bloque con el formato de cada skill y la app lo muestra.
- Los archivos de `study/` mantienen el formato de study-skills (`references/state-files.md`), así una carpeta sigue siendo compatible con el plugin original.
