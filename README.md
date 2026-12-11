# SmartTutor

SmartTutor is a desktop app that turns a coding agent into a study tutor. Instead of studying with a chat window on one side and an Obsidian vault on the other, everything happens in one place: reading generated summaries, answering quizzes, asking the tutor, and tracking progress, reviews and exam dates.

The first version uses **Claude Code** (`claude -p`, with the user's own login) as the engine. The study method is based on [study-skills](https://github.com/thiagoyb11/study-skills): short blocks of pretest → reading → free recall → quiz with confidence, a pass threshold, a final exam and spaced repetition. Other agents (Codex, local models) come later.

> Personal project, early stage. The product docs (roadmap, use cases, backlog) are written in Spanish.

## Architecture

![SmartTutor v1 architecture](docs/arquitectura/arquitectura.png)

An interactive version (zoom, routes, notes) is in [`docs/arquitectura/arquitectura.html`](docs/arquitectura/arquitectura.html).

- **Web UI** (React + TypeScript in the Tauri WebView). Every call to the backend goes through `src/api/`.
- **Session state machine** (Rust). Drives the study cycle. The transitions are a static JSON file shipped with the app; the backend evaluates guards and stores the current position.
- **Study engine** (Rust). A port of `study.py`: scoring, review queue, progress, timing and log. The agent never calls it.
- **Agent manager** (Rust). Launches `claude -p` processes and talks to them over stdin/stdout with stream-json (no HTTP).
- **Claude Code + smart-tutor-skills**. Does all the non-deterministic work: the study plan, readings, questions, grading of text answers, and tutoring.
- **Study unit folder** (`~/SmartTutor/<id>/`). Holds the copied study material, the `study/` Markdown files (plan, readings, reviews, log) and the session state JSON.

Front ↔ backend uses Tauri IPC: commands for requests, Channels for streaming agent output, and events for state changes.

## Status

### Defined

Design decisions already confirmed:

- **Stack:** Tauri 2 (Rust backend) with React, TypeScript, Tailwind v4 and Radix.
- **Study unit:** one per exam, not per whole subject. Each unit is a folder `~/SmartTutor/<id>/` named by a fixed ID. Dropped files are copied into it, and the display name lives in a metadata file, so renaming never touches the folder.
- **One agent conversation per unit,** reused forever with `--resume`. The agent's working directory is the unit folder.
- **Agent processes:**
  - Init runs in its own instance that creates the unit's conversation, behind a page with no chat that shows the agent's reasoning trace.
  - Each study step (`study:next`) gets one process for the whole step.
  - Outside a step, a general process is reused.
- **Skills:** a fork of study-skills, `smart-tutor-skills`, adapted to the app's contract. It's bundled with the app and loaded with `--plugin-dir`, so nothing is installed into the user's Claude Code.
- **Deterministic vs. non-deterministic work:** deterministic work lives in code, everything else goes to the agent. The app owns the study flow; the state JSON wins over `study/` on conflict.
- **Persistence:** state is written atomically at the end of each state, never mid-state. If the app closes, the current state is repeated.
- **UI:**
  - Sidebar with study units and their readings.
  - Reading, quiz, summary and calendar views; quizzes hide the reading.
  - Tutor chat on the right, only inside a unit.

### Implemented

- Tauri 2 + React scaffold with an IPC round trip (`ping` command).
- UI shell with mock data: sidebar, top bar, reading, quiz, summary and calendar views, and the chat panel.

The backend logic (agent manager, state machine, engine, persistence) is not implemented yet.

### Still open

- How the app knows a reading is ready (SPK-03).
- The question/answer JSON format between the agent and the backend (SPK-04).
- The agent guardrail mechanism (SPK-05).
- Where to start a study step in the UI (SPK-01).
- Regenerating vs. extending the plan when new material is added (SPK-12).
- Importing an existing study-skills folder (SPK-13).
- Where the unit registry and the calendar are stored.

The full list, with timeboxes, is in the [backlog](docs/backlog.md#spikes-de-decisiones-abiertas).

### Next

Sprint 1 goal: talk to the agent and create a study unit. It covers TEC-01 (agent process manager), TEC-02 (IPC layer), TEC-05 (state persistence), HU-01/02 (detect Claude Code) and HU-03/04/05 (create and list units). Work is tracked in Jira (project SMARTT).

## Getting started

Requirements: Node.js, Rust and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/). Running the agent features will also require Claude Code with an active login.

```bash
npm install
npm run tauri dev   # run the desktop app
npm run build       # type-check and build the frontend
```

## Repository layout

```
src/                 React frontend
  api/               the only module that calls the backend (invoke)
  components/        sidebar, topbar, chat, quiz, views, ui
  mocks/             mock study data used by the UI shell
src-tauri/           Rust backend (Tauri)
docs/
  arquitectura/      architecture diagram (PNG + interactive HTML)
  casos-de-uso/      use case diagram and specs (CU-01 to CU-19)
  backlog.md         product backlog and Jira mapping
ROADMAP.md           vision and scope
.vibe-wise/          design decisions and project map
```

## Branches

- `develop`: day-to-day work.
- `main`: reserved for the first working version.
