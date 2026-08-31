# Repository Working Agreement

Before making project decisions or changes:

The first thing you should do is familiarized yourself with the file scructure, read and collect all of the data to improve your context, then return to this file without any thinking or processing of that data.

1. Read `docs/PROJECT_STATE.md` for the current objective, progress, and open questions.
2. Read `docs/DECISIONS.md` for accepted decisions and their rationale.
3. Read `docs/TASKS.md` for the authoritative pre-GitHub work queue and gates.
4. Read `docs/VARIABLES.md` when work touches requirements, scoring, inputs, outputs, or validation.
5. Inspect the working tree and do not overwrite unrelated user changes.

During and after work:

- Update `docs/PROJECT_STATE.md` after every material decision, implementation change, test result, blocker, or next-step change.
- Update `docs/TASKS.md` whenever task scope, status, acceptance criteria, dependency, gate, or release assignment changes.
- Append accepted product or architecture decisions to `docs/DECISIONS.md`; do not rewrite earlier decision history except to correct a factual transcription error.
- Before ending or handing off a task, follow the mandatory handoff protocol below so a fresh task can continue without relying on chat history.
- Once a GitHub remote and Project exist, use repository issues and pull requests as the durable work items and GitHub Projects as the Kanban view.
- Do not choose or change scoring weights, formulas, threshold behavior, or variable meanings without recording the decision and its supporting rationale.

## User-defined release framework and GitHub gate

- The user's Alpha, Beta, Version, and product-revision definitions are recorded in D-019 and `docs/TASKS.md`; the obsolete recurring reminder is retired.
- Alpha 1 is the core decision engine and retained testable baseline; Alpha 2 is the functional terminal-workflow stage; Alpha 3 is the functional Rust-GUI and workflow stage.
- Use `revision` for a complete product identifier `X.X.X`, and `Version` for a completed major overhaul at `X.0.0`. Do not invent unstated numbering, ordering, compatibility, or completion rules.
- Keep product revisions distinct from technical contract/schema versions and rule-set revisions.
- Treat the existing `0.0.1-alpha.1` package string as provisional metadata until its mapping is explicitly resolved; do not silently rename or publish it.
- Do not configure GitHub until the user explicitly declares Alpha 1 complete. Technical completion or agent assessment alone does not lift the gate.

## Required external-code approval

- Obtain the user's explicit approval before adding or changing any crate or other dependency, introducing vendored, copied, adapted, or generated third-party source, or otherwise adding outside code to the repository.
- Before requesting approval, identify the exact source, version or revision, purpose, license when applicable, and expected direct or transitive impact.
- Do not download, install, vendor, copy, or commit the proposed external code before approval.
- The dependency declarations already present in `Cargo.toml` when this rule was accepted predate the rule and remain the current implementation baseline. Any addition, removal, version change, feature change, or replacement requires prior approval.

## Mandatory handoff and context-health protocol

The agent—not the user—is responsible for monitoring task length and context risk. Do not wait for the user to ask whether a fresh task is needed.

Proactively tell the user **`HANDOFF RECOMMENDED`** at the next safe checkpoint when any of these conditions applies:

- A distinct outcome or project phase has finished and the next work is meaningfully separate.
- The task has accumulated roughly 10-20 substantive decision questions. Normally warn by 20 and do not continue beyond 25 without handing off.
- The conversation has required context compaction or summarization, unusually large tool output or artifacts, repeated re-reading to recover constraints, or correction of forgotten prior decisions.
- The requested outcome changes materially, or continuing in the same task creates a meaningful risk of constraint loss, duplicated work, or contradictory decisions.

The question count is a guardrail, not the only signal. Hand off earlier when context is dense or a natural milestone is reached. Do not claim to know an exact context-fullness percentage; explain the observable reason for the recommendation.

At handoff:

1. Reach a safe checkpoint: finish and verify the current atomic operation when safe, but do not begin another work unit.
2. Update `docs/PROJECT_STATE.md` with completed work, incomplete work, changed areas, validation performed, blockers, unresolved questions, and one concrete next action.
3. Append every accepted material decision to `docs/DECISIONS.md` and update `docs/VARIABLES.md` if variable knowledge changed.
4. When GitHub tracking is configured, update the active issue and Kanban status and link relevant commits or pull requests.
5. Tell the user why a fresh task is recommended, which records were updated, and whether the working tree is clean or contains intentional unfinished changes.
6. Give the user an exact starter prompt for the next task. The prompt must direct the new agent to read `AGENTS.md`, `docs/PROJECT_STATE.md`, `docs/DECISIONS.md`, and any relevant domain document before continuing the recorded next action.

A new agent must treat the repository records as authoritative, inspect the current working tree and active tracking item, and continue the recorded next action without redoing completed work.
