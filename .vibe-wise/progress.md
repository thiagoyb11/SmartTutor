# Learning Progress

## Pending decision
Done: chat ↔ study operations (Design checkpoint confirmed 2026-12-14). Learner: chat anytime (fork-session); standardized operations; only accepted between steps, agent checks backend state. Demonstrated: chose to restrict operations to step boundaries, avoiding mid-state interruption and quiz leakage. Introduced: backend-as-mediator, history state (AI explained). Not implemented; docs committed.
Introduced: --fork-session (copy of conversation with new id; changes don't flow back) (AI explained, verified).
Decision: TEC-01 (started 2026-12-14). Learner product decisions: chat only once the lesson (study step) starts, limited to the study session's contents; student can stop responses. Step 1 (process module) implemented after Implementation checkpoint: src-tauri/src/agente.rs, 15 tests (1 #[ignore] e2e against real CLI, passed with learner's login). Verified live: interrupt via control_request works and process stays alive; reasoning arrives only as a summary with showThinkingSummaries, in English. Open (subjective, to ask): English reasoning summary in Spanish UI; chat scope = whole unit vs current step. Learner decision: Adapter pattern for agents (implemented same day after Implementation checkpoint: agente/{mod,proceso,claude_code}.rs; 14 tests + real-CLI e2e pass). Step 1 committed fb4f14b. Step 2 implemented 2026-12-14 after Implementation checkpoint (GestorAgentes, 11 tests; 25 total + real e2e pass; app launch blocked by permission, not verified at runtime). All TEC-01 criteria checked; pending: bundling smart-tutor-skills as resource. Learner closed TEC-01 (SMARTT-9) 2026-12-14: committed and pushed; Jira transition left to learner (connector not authorized).
Done: TEC-05 session state persistence module (2026-12-14). Learner: write to a copy, never touch the original directly; copy replaces original by rename; on restart the original is the reference. Learner delegated edge cases (rename timing, leftover copy, missing/corrupt file, fsync) to AI judgment, and then all objective technical choices (2026-12-14: "solo preguntame cosas subjetivas"). AI-decided standard options recorded in project-map.md (TEC-05). Implementation checkpoint confirmed and implemented 2026-12-14: src-tauri/src/persistencia.rs (generic guardar/cargar, 6 unit tests, tempfile dev-dep); cargo test 6/6, cargo check, npm run build OK. Criteria "save at end of each state" and "repeat state on restart" complete when TEC-06 calls the module. Committed 15dda6d (Refs SMARTT-11, not pushed); SMARTT-11 left open until TEC-06 (learner decision).
Done: TEC-02 typed IPC layer (2026-12-14). All choices AI-decided as standard (learner preference); Implementation checkpoint confirmed. src-tauri/src/ipc.rs (tauri-specta builder, ErrorApp, bindings export + test), src/api/bindings.ts generated, src/api/index.ts wraps it. cargo test 7/7, cargo check, npm run build OK; app not launched (mount_events untested at runtime). Learner closed SMARTT-10 (2026-12-14); committed and pushed to develop. Learner moved SMARTT-10 to Done in Jira manually (2026-12-14).
Introduced: atomic rename vs copy; atomic vs durable (fsync / F_FULLFSYNC) (AI explained).
Decision: class diagram (single view, PNG) — learner request 2026-12-06. Stage: Build checkpoint, awaiting learner's approach (abstraction level, classes/responsibilities, relationships).
Done 2026-12-05/06 (AI proposals delivered on request): CU diagram + 19 fichas, backlog + Jira, architecture diagram (docs/arquitectura/, drawn from confirmed 2026-12-04 design; open items shown, not decided).
Parked: agent↔backend contract (awaiting reasoning on instruction location + quiz request/response); to resume after CU cards.

Sprint 1 walkthrough started 2026-12-08: SPK-02, study unit storage and SPK-11 confirmed (affect HU-02/03/04/05; SMARTT-7/8 Done, commit 1940837). AGENTS.md rules (Jira close → commit+push to develop; Conventional Commits; README in English; work on develop, main reserved for first working version) committed 2026-12-10. README (English) + updated architecture diagram (ID folders, smart-tutor-skills/--plugin-dir, SPK-02 resolved) committed 2026-12-10. Next: TEC-02 / TEC-05 (no deps), TEC-01. 2026-12-10: fichas (CU-01/02/03 rewritten, rename materia → unidad de estudio across docs), backlog (HU-02..07, TEC-01, SPK-12/13) and Jira (17 issues edited, SMARTT-69/70 created) updated; Archify updated to 3.3.5. Class diagram checkpoint above: deferred by learner 2026-12-10 — to be drawn after backend code exists, as a map for the learner's own understanding (not for a professor).

## Architecture: overall shape
- Confirmed (Design checkpoint, 2026-12-08): SPK-02 init process (see project-map.md). Introduced: instances differ by lifetime and conversation, not by program (AI explained after learner asked what "qué proceso" meant).
- Confirmed (Design checkpoint, 2026-12-08): SPK-11 fork smart-tutor-skills loaded via --plugin-dir (see project-map.md). Demonstrated: chose fork adapted to app contract and distinct plugin name to avoid collision.
- Confirmed (Design checkpoint, 2026-12-08): study unit storage with ID-named folders (see project-map.md).
- Demonstrated: proposed ID-named folders to decouple rename from agent session storage; weighed readability vs coupling and chose IDs; evaluated agent-at-root alternative after AI explained write confinement and rejected it.
- Introduced: Claude Code stores sessions under ~/.claude/projects/<cwd with / → ->/ with cwd per line; writes confined to cwd, reads not (AI verified locally / explained).
- Demonstrated: applied process-per-unit-of-work rule to init (instance ends with init) and avoided concurrent session use by showing a loading-only page without chat.
- Demonstrated: data-driven state machine — agent writes definition with typed states, backend interprets per type (guards/events in code) and stores position. (AI had misread earlier answer as backend-generated JSON; corrected.)
- Implemented (2026-12-05): UI shell components with mock data (AI additions approved: SummaryView, StudyTimeChart names; tokens; local Inter; overlay titlebar; mocks; no router).
- Confirmed (2026-12-05): UI design sketch v1 + component naming (PascalCase by UI role, compound prefixes).
- Implemented (2026-12-05): project scaffold with IPC ping round trip.
- Confirmed (Design checkpoint, 2026-12-04): persistence model.
- Confirmed (Design checkpoint, 2026-12-04): state machine flow v2 (AI-derived from skills, learner approved).
- Confirmed (Design checkpoint, 2026-12-04): communication & lifecycle architecture as recorded in project-map.md.
- Introduced: claude -p invocation modes (one-shot, --resume session, bidirectional stream-json) explained by AI.
- Demonstrated: chose process-per-study:next, tying process lifetime to the domain's unit of work (balances startup cost vs idle RAM).
- Demonstrated: justified accepting context growth because durable state is stored in study/ Markdown, not in the conversation.
- Demonstrated: revised design on own reasoning: modeled skill flow as state machine owned by app to resolve agent-vs-app timing conflict.
- Introduced: Tauri IPC — commands (invoke), Channel streaming, events (emit/listen); mapping to REST/SSE mental model (AI explained with code).
- Introduced: context in extended state machines, explained with revancha example after learner asked.
- Needs reinforcement: who writes reviews.md (believed agent; in skills study.py does, in SmartTutor the Rust backend).
- Demonstrated: reasoned that fixed structure means static transitions file; only context varies per session.
- Demonstrated: designed handoff record written at transition boundaries, consistent with repeat-state-on-crash rule.
- Demonstrated: chose simple crash semantics (repeat whole state, no substates).
- Demonstrated: identified subtema id as the key context and that state type determines requests/expectations.
- Introduced: state vs action (states wait for events; instantaneous work belongs to entry/transition actions) (AI explained).
- Introduced: extended state machines / statecharts — structure (states, guards) vs context data vs generated content (AI explained when learner was stuck).
- Demonstrated: identified that per-state content depends on user's answers and can't be pregenerated.
- Introduced: Claude Code session persistence (--resume/--continue, sessions stored per project dir) and context growth/compaction (AI explained).
- Introduced: Tauri IPC (webview↔Rust) vs OS-level IPC via child-process stdin/stdout pipes; claude -p speaks pipes, not HTTP; pipes vs HTTP tradeoffs; web port needs HTTP/WS on front↔backend (AI explained, after learner asked).
- Introduced: token streaming cost — bandwidth negligible, Markdown re-render per token is the real cost (AI explained).
- Demonstrated: stated principle: deterministic work in code, not agent.
- Demonstrated: chose Tauri over Electron citing memory use and web portability; separated agent-written content (lectura on disk) from structured results (JSON to backend).
