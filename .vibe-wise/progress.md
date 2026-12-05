# Learning Progress

## Pending decision
Decision: analysis artifacts before more code (learner request 2026-12-05: wireframes, CU diagram, CU cards, class diagram). Stage: awaiting reasoning.
Awaiting: learner's actors + use-case list (first artifact: CU diagram). Order of artifacts proposed by AI, not yet confirmed.
Parked: agent↔backend contract (awaiting reasoning on instruction location + quiz request/response); to resume after CU cards.

## Architecture: overall shape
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
