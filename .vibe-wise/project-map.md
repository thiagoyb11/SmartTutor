# Project Map

## Purpose
SmartTutor: an app that acts as a shell around a coding agent, turning it into a tutor for any subject using the study-skills skills, in one environment without switching between chat and Obsidian.

## Requirements
(From ROADMAP.md; these don't settle technical choices.)
- v1: Claude Code only. App launches `claude -p` with the user's own login and communicates via study files and the `study.py` engine from study-skills.
- Single environment: summary reading (Markdown rendering), quizzes, chat, per-subtopic progress and score markers.
- Organization by subject / exam (inspired by Claude Desktop folders / agent multiplexers).
- Progress bars, daily goals, estimated / total / elapsed study time.
- Calendar with exam dates linked to subject and study-material folder.
- Study-cycle behavior follows study-skills as the reference (learner decision): one revancha; if failed, learner chooses reread or continue with `[!]`.
- Agent guardrails: agent must stay within app scope; minimize jailbreak risk.
- Later: other agents (Codex, local models), app MCP, optional UTN FRSF campus MCP integration.
- Long term: subscription-hosted model, cloud storage (10 GB), mobile apps.

## Components
(chosen by learner and confirmed at Design checkpoint 2026-12-04; not implemented)
- Desktop shell: Tauri (learner's reasons: lower RAM than Electron, easier later port to web).
- Frontend: updates live while the agent works; shows a loading indicator per agent task; renders lecturas from Markdown.
- App measures study time (learner decision; principle: delegate as much as possible to code over agent).
- Backend: owns communication with Claude Code and forwards results to the frontend.
- Session state machine (Rust backend): models the study-skills next-cycle; app drives the flow (learner decision, supersedes agent-orchestrated cycle).
- Agent (Claude Code + study-skills): does all non-deterministic work (learner principle). AI-extracted inventory from the skills: init (classify material, infer exam format/weights, split topics/subtopics, key points); question generation (pretest, subtopic quiz, revancha, intermedio, repaso, examen, review re-test) incl. concept labels and distractor explanations; lectura Markdown; grading free recall / short answers / desarrollo; re-explanation, elaborative interrogation, error diagnosis; tutor (incl. hints during quiz). Pending learner review.
- study.py engine ported to Rust as part of the backend (learner decision); agent must not call study.py in SmartTutor.
- State JSON has priority over study/ files on conflict (learner decision; learner believes conflicts can't occur — AI raised crash/agent-edit/manual-edit cases).
- Backend (deterministic, AI-extracted): step selection, timing/pauses, quiz presentation & confidence, score, review queue, due, progress, calibration, log, status view.
- Folder model: one folder per study unit (subject / exam / session); each folder has exactly one agent conversation, reused forever; new one only if none exists; conversation must be resumable (not necessarily a live process); context growth accepted — auto-compaction, durable state lives in study/ Markdown (learner decision).
- Agent process lifecycle: one `claude -p` process per study:next, alive for that whole step (multiple turns via stdin/stdout stream-json), resumed with --resume on the folder's session (learner decision). Requests outside a study step start a general process that lives until the next study step starts or the app exits; if one is alive and no step is active, it is reused (learner decision; confirmed: refers to study:next). Chat during an active step goes to that step's process (learner decision). Open: which process runs init.
- Session state machine: agent generates the state machine definition as JSON (typed states: post-subtopic quiz, post-topic quiz, revancha, etc.); backend only reads it, executes transitions using guard conditions and transition events determined by each state's type, and persists the last position. Runtime-dependent states (e.g. revancha): when activated, backend requests the agent to modify the state machine JSON, then re-reads it. Stored per study folder (learner decision; file name/location unknown).
- Frontend stack: React + Tailwind + Radix (learner decision); TypeScript, Vite, npm, src/api/ layer wrapping invoke (AI proposals, approved). Implemented as scaffold.
- Front ↔ Rust: Tauri IPC — commands, channels, events (learner decision).
- Backend ↔ agent: stdin (stream-json input) / stdout (stream-json output) pipes; HTTP dropped (learner decision).

## Main Flow
State machine v2 (derived by AI from study-skills `next`/`exam` at learner's request; confirmed 2026-12-04; modeling choices — choice node, actions on transitions, global pause, orthogonal tutor — are AI proposals approved by learner; 'releer' after deuda: reread then repeat quiz with new questions, cycle — learner decision):
Persistence model (confirmed 2026-12-04): static transitions JSON shipped with the app, same for all sessions (learner). Per-folder state JSON written at the end of each state once the transition target is known; next state reads it on entry (learner). AI proposals approved: context accumulates per step and resets at next step; key `paso: {tipo: subtema|quiz_intermedio|repaso|examen, id}`; clock `inicio` (at pretest), `pausado_min`, `pausa_desde`; atomic write (temp + rename); effectful actions (close, quiz-tema, examen, log) idempotent by step.
State persistence rule (learner decision): no data saved within a state (no substates); on app close the whole current state is repeated.
INICIO [progress] -> repasos>0 ? REPASO (per concept: pregunta -> respuesta+confianza -> feedback [review-update repaso]) [score, log] : ELEGIR_PASO
ELEGIR_PASO (choice): posición guardada -> retomar | tema completo sin intermedio -> QUIZ_INTERMEDIO | subtema [ ] -> SUBTEMA | todo completo -> EXAMEN_FINAL | examen hecho -> sugerir review
SUBTEMA: [start] PRETEST -> [score] LECTURA -> RECUERDO_LIBRE -> QUIZ [review-update quiz; score]
  aprobado -> [close x] RESUMEN
  no aprobado -> REEXPLICACION -> REVANCHA (>=2/3) -> pasa: [close x] RESUMEN | no pasa: DECISION_DEUDA -> seguir: [close !] RESUMEN | releer: LECTURA -> QUIZ (new questions; cycle) (learner decision)
QUIZ_INTERMEDIO [review-update; score; quiz-tema] -> RESUMEN
EXAMEN_FINAL (feedback diferido) -> CORRECCION [review-update; score; examen] -> OFRECER_REPASO
RESUMEN -> ¿seguir? sí: nuevo next | no: FIN
Global: pausa desde cualquier estado del subtema [pause] -> PAUSADO -> [resume] estado previo. Tutor: ortogonal (chat en cualquier estado salvo examen final; pista en quiz => confianza máx 1).

study-skills reference (verified in repo thiagoyb11/study-skills): state in `study/` (config.md, plan.md, lecturas/, reviews.md, log.md); `scripts/study.py` does all math and returns JSON (start/pause/resume/close/score/review-update/due/progress/...).

## UI Design
Reference: look.webp (Dribbble shot downloaded by learner). Goal: replicate its minimal, sober style with maximum fidelity, using reusable components with names that map instantly to UI parts (learner decision, 2026-12-05). Design before code.
AI-extracted visual inventory: macOS window with traffic lights inside a translucent light-gray sidebar; sidebar: Search + ⌘K badge, top nav items (outline icon + label), muted section label, collapsible groups (chevron down/left), active sub-item as white pill w/ soft shadow, indented sub-items without icons; main: breadcrumb top bar + hairline divider; bold dark-navy section titles; white stat cards (radius ~16px, soft shadow, muted label, big number, caption or red/pink badge); full-width dividers between sections; stacked bar chart in pastel blue/yellow/pink with dashed gridlines; segmented range control (1D/7D/1M/6M/1Y, active = dark outline); legend with square dots; right-aligned meta text. Thin outline icons, grotesque sans typeface.
Learner layout (2026-12-05): sidebar like an AI chat app — folders (study units) containing the agent-generated lecturas instead of chats; lectura in center; chat on the right; top progress bar with remaining study time and maybe a daily-lessons-completed indicator.
Naming: learner delegated to a standard convention; AI proposed PascalCase by UI role with compound prefixes (Sidebar*, TopBar, StudyProgressBar, ReadingView, ChatPanel, StatCard, SegmentedControl…) — pending confirmation.
Quizzes render in the center, replacing the lectura view; the lectura must not be visible while answering (learner decision). Learner: sidebar like Obsidian — folder per materia/topic with the .md lecturas inside (flat); daily goals tied to spaced repetition; calendar visible in UI. Learner asked AI for a coherent structure + sketch.
UI sketch v1 CONFIRMED by learner 2026-12-05 (design + component names; AI proposals approved; change: 'Hoy' badge shows only the number). Learner expects to refine after using it. Refinements 2026-12-05: StatCards 2×2 at window ≤1400px; TopBar single line, removed 'Siguiente paso' button, DailyGoalIndicator hides first then StudyProgressBar as width shrinks (container queries). ChatPanel only shown inside a materia (bound to that folder's --resume conversation); hidden in Calendario (learner decision). UI milestone closed by learner 2026-12-05 as starting point; deferred polish: animations/smooth transitions, visual bugs on window resize. Open: UI entry point to start a study:next now that the button is gone.
AI sketch: https://claude.ai/artifact/LpqUZhAWgiVhXN3duow4ia — views Resumen / Lectura / Quiz / Calendario; Sidebar (search, Hoy, Calendario, Materias groups with lecturas + status dots, 'Resumen' entry per materia; locked during quiz); TopBar (Breadcrumb, StudyProgressBar, DailyGoalIndicator = repasos de hoy x/y, 'Siguiente paso'); Resumen = 4 StatCards + stacked bar chart of study time (lectura/cuestionarios/repasos); QuizView with ConfidenceSelector; CalendarView = due reviews per day + exam date; ChatPanel right with hint-rule banner during quiz. Toggle shows component names.
AI correction: study-skills has no daily goals; due reviews per day are computed by the engine (deterministic), not created by the agent.

## Data and Trust Boundaries
Unknown. Known external dependency: Claude Code CLI with user's login; study-skills (`study.py`).

## Build and Deployment
Scaffold implemented 2026-12-05 (Tauri 2 react-ts template + Tailwind v4 via @tailwindcss/vite + radix-ui). Verified: `npm run build` (tsc + vite) OK, `cargo check` in src-tauri OK. App not launched interactively.
- Dev: `npm run tauri dev`
- Front: src/ (src/api/index.ts = only module calling invoke; src/App.tsx placeholder with ping)
- Backend: src-tauri/src/lib.rs (`ping` command), src-tauri/tauri.conf.json (window: titleBarStyle Overlay, hiddenTitle, trafficLightPosition; capability core:window:allow-start-dragging)
- UI shell implemented 2026-12-05 with mock data (src/mocks/studyData.ts, src/types.ts): src/components/{sidebar,topbar,chat,quiz,ui,views}; App.tsx holds view state (no router). Tokens in src/index.css @theme; Inter via @fontsource. Build + cargo check OK; not visually verified by AI.

## Unknowns
- App platform/stack (desktop framework, language, UI tech)
- Who calls study.py (agent vs backend) and who measures time (clock/pauses)
- Lectura-ready notification mechanism (file watcher vs event from agent output)
- Agent-facing prompts / JSON quiz format: modify study-skills (its roadmap stage 2) or SmartTutor-specific?
- Lectura-ready signal under the new design (stdout tool events? not decided)
- Which process runs init
- How app-measured time reaches study.py (close computes from plan.md timestamps)
- How the app talks to `claude -p` (process management, streaming, sessions)
- Study file format/location and how the app reads/watches it
- Storage of progress, calendar, subjects
- Guardrail mechanism
- How study-skills is installed/bundled
