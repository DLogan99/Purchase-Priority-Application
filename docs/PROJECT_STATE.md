# Purchase Priority Application: Current State

Last updated: 2026-08-31

## Objective

Develop a deterministic purchase-priority scoring engine. It accepts supplied item data and user answers, assigns each candidate a stable method score, and compares all candidates globally using a separate collection-relative score and rank. Income and personal goals are outside the initial model.

## Current phase

Alpha 1: core decision-engine implementation, verification, and baseline preservation. The Rust evaluator, strict validation boundary, schemas, canonical fixtures, diagnostics, integrity hashes, and formal tests are implemented and pass the current offline verification suite. UI and UX are outside Alpha 1. The remaining Alpha 1 work is to preserve a recoverable baseline, prove the restoration/comparison workflow, reconcile provisional package metadata, perform the final acceptance audit, and obtain the user's explicit completion declaration.

The repository still has no GitHub remote or commits, so local work is tracked in `docs/TASKS.md`. `docs/VARIABLES.md` is the authoritative variable catalog, and `docs/SCORING_ENGINE_SPEC.md` is the normative contract/schema-v1 formula and engine contract.

## Standing user-defined release framework and gate

- D-019 records Alpha 1 as the core engine, Alpha 2 as the functional terminal application, and Alpha 3 as the functional Rust GUI.
- Beta uses tested improvement revisions in the user-defined `0.x.x` and later `X.x.0` families; per-milestone scope and validation bars are backlog work.
- A complete numeric `X.X.X` identifier is a product revision and may be fully published. A product Version is a completed major overhaul at `X.0.0`.
- Technical contract/schema versions and rule-set revisions remain separate from product revisions and Versions.
- PP-003 is complete. The recurring release-definition reminder is retired.
- GitHub setup must not begin until the user explicitly declares Alpha 1 complete.
- Passing technical checks does not itself declare Alpha 1 complete or lift PP-004.

## Standing external-code approval gate

- The user must explicitly approve every future crate or dependency change and every introduction of vendored, copied, adapted, generated, or otherwise external code before it is added.
- Approval requests identify the exact source, version or revision, purpose, license when applicable, and expected direct or transitive impact.
- The dependency declarations already in `Cargo.toml` when D-018 was accepted remain the current baseline; changes to that baseline are gated.
- This gate is recorded in D-018, `AGENTS.md`, and `docs/TASKS.md`.

## Completed specification milestone

- Confirmed the provisional input definitions for a versioned initial prototype without reopening requirements discovery.
- Fixed list-entry age at inclusive 7/30/240-day tiers using supplied calendar dates.
- Fixed ordinary factor encodings and weights at 30% age, 30% urgency, 20% perceived value, 10% price comparison, and 10% owned-item effect.
- Reserved method scores 1.00-8.00 for non-urgent items and 9.00-10.00 for urgent items. Urgent scoring excludes age and uses the remaining factors at 50%/25%/25%.
- Selected exact rational or fixed-point arithmetic with round-half-up to hundredths.
- Defined competition-style merit rank, deterministic presentation order, and a separate tie-aware 0-10000 midpoint percentile.
- Defined a strict, pure, all-or-nothing JSON request/result/error contract with a complete inline rule snapshot and full diagnostics.
- Added declared owned-item references so a medium/high aggregate effect cannot score without an ownership basis; reference count does not compound the score.
- Kept justification metadata-only and explicitly disabled its adjustment stage for version 1.
- Separated pure evaluation from append-only persistence, historical immutability, record identity, timestamps, and cross-record date enforcement.

The engine implementation, all three machine-readable schemas, canonical success/failure/record fixtures, and the current test suites are present. Alpha 1 remains open for preservation, restoration, revision-label reconciliation, and user acceptance rather than missing evaluator behavior.

## Initial scoring summary

- Candidate age tiers use formula points 0, 1, 3, and 4 at 0, 7, 30, and 240 days.
- Ordinary urgency uses `convenience = 0`, `request = 2`, and `priority = 4`; `urgent` selects the protected path.
- Perceived value and owned-item effect use `low = 0`, `medium = 2`, and `high = 4` formula points.
- Price comparison uses rating 1-5 mapped to points 0-4 and records whether the basis is an exact product, close substitute, or category-typical price.
- Every active input is required. Missing or invalid data fails the complete evaluation; there are no defaults or partial results.
- Stable method score means collection-independent for the same candidate data, evaluation date, and rules. Age can legitimately change it in a later run.

## Contract and reproducibility summary

- The engine receives only supplied JSON state and reads no ambient clock, randomness, IDs, files, network, or environment.
- The complete effective rule body is required inline and is returned inside the validated request snapshot.
- Output separates headline calculation from the diagnostic trace.
- The request, rule body, calculation, and diagnostic trace use canonical SHA-256 fingerprints.
- A host persists complete request/result pairs as new append-only records and never resolves historical state through mutable current files.
- Candidate IDs are the final presentation tie-breaker only; equal scores retain equal merit ranks and relative scores.

## Project workflow

- `docs/TASKS.md` is the authoritative pre-GitHub work queue.
- GitHub Issues and pull requests will be the durable task records.
- GitHub Projects will provide the Kanban view only after the user declares Alpha 1 complete and GitHub is configured.
- `docs/PROJECT_STATE.md` is the concise handoff state; `docs/DECISIONS.md` is the append-only decision history.
- The agent proactively announces `HANDOFF RECOMMENDED` instead of waiting for the user to detect context fatigue.
- New tasks begin at natural outcome boundaries or earlier context-risk signals, normally after 10-20 substantive decision questions. The agent should warn by 20 and must hand off no later than 25.
- Every handoff ends at a safe checkpoint, updates the repository records and GitHub tracking when available, reports unfinished state, and supplies an exact next-task starter prompt.

## Current handoff status

The evaluator milestone A1-001 through A1-008 and the dependency-aware backlog are complete at a safe, verified checkpoint. `HANDOFF RECOMMENDED` applies before A1-009 because preservation/restoration is a distinct work unit. Alpha 1 remains open for that baseline workflow, revision-label reconciliation, final audit, and the user's explicit completion declaration.

## Deferred questions and non-blockers

- Select and prove the Alpha 1 baseline preservation and restoration mechanism.
- Reconcile `0.0.1-alpha.1` with the user's numeric product-revision terminology before first publication; do not infer the mapping.
- Define exact numeric sequencing and validation bars for each future Beta milestone without importing unstated semantic-versioning rules.
- Scope each future product Version's major overhaul when that Version is planned.
- Confirm the exact governing reference and edition meant by Naval Letter Format before finalizing the Regulations Codex layout.
- Calibrate version-1 encodings and weights with representative collections after the engine can run fixtures.
- Design the perceived-value questionnaire and confirm its scientific basis.
- Decide whether future price comparison uses a stricter standard or automated research.
- Design per-owned-item strengths, overlap, and diminishing returns.
- Design the structured justification/evidence adjustment stage and its precedence.
- Reconsider calendar-month aging or urgent exceptions only in a later accepted rule or contract revision.

None of these blocks the initial engine implementation.

## Changed areas in this task

- Aligned the raw Rust boundary with JSON Schema integer semantics: mathematically integral JSON number spellings such as `1.0` are accepted exactly, canonicalized as integers for hashing, and still preserved verbatim in the deep-copied request snapshot.
- Corrected date-tier evaluation so nullable tier maxima use that same exact-integer path instead of treating accepted spellings such as `7e0` as unbounded; added a public-boundary regression covering both candidate and rule integers.
- Recorded the user-defined Alpha 1, Alpha 2, Alpha 3, Beta, Version, and revision framework in D-019.
- Retired the recurring release-definition reminder while retaining the explicit Alpha 1 GitHub gate.
- Expanded `docs/TASKS.md` into a dependency-aware phased backlog.
- Reconciled the state file with the implemented evaluator, schemas, fixtures, and test suites now present in the working tree.
- Added `docs/TASKS.md` as the pre-GitHub task tracker, including the Regulations Codex, user-owned release definitions, and the GitHub gate.
- Appended D-016 and D-017 to `docs/DECISIONS.md`.
- Added the user-approval gate for future crates and outside code to `AGENTS.md`, `docs/TASKS.md`, and this state; appended D-018.
- Corrected two accidental text-splice transcription errors inside D-015 and D-016 without changing either decision's meaning.
- Recorded the codex's Naval Letter Format, 12-point Courier New, formal hierarchy, completeness, history, and in-app-view requirements.
- Added `docs/SCORING_ENGINE_SPEC.md`.
- Confirmed and refined version-1 behavior in `docs/VARIABLES.md`.
- Appended D-010 through D-014 to `docs/DECISIONS.md`.
- Updated this handoff state.

## Validation status

- On 2026-08-31, debug and optimized-release `cargo test --locked --offline` runs each passed all 42 tests: 18 unit tests, 14 contract-property tests, 4 golden-fixture tests, and 6 validation-matrix tests.
- `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, and `cargo doc --locked --offline --no-deps` passed.
- The append-only decision log now contains sequential D-001 through D-019 identifiers.
- The codex, user-defined lifecycle, reminder retirement, revision terminology, and GitHub-gate requirements agree across `AGENTS.md`, `docs/TASKS.md`, `docs/DECISIONS.md`, and this state file.
- All 119 detailed task identifiers occur exactly once, and the four project epics bring the local tracker to 123 traceable entries.
- Exhaustive formula enumeration covered all 540 non-urgent and 45 urgent input states. The observed ranges were exactly 1.00-8.00 and 9.00-10.00, with strict band precedence and no distinct initial score levels collapsing at hundredths.
- Direct property checks passed for favorable-input monotonicity, urgent age invariance, urgent precedence, worked examples, and singleton/all-equal/best/worst/tied relative-score cases.
- The final independent contract audit identified the integral tier-maximum reader mismatch; the reader and regression were corrected before both 42-test profiles and strict Clippy were rerun successfully.
- All eight JSON examples parse, Markdown table structures are consistent, and `git diff --check` passes.
- Independent formula, contract, and cross-document reviews found no remaining implementation-blocking contradictions.
- No GitHub tracking was updated because no remote or Project is configured.

## Working tree and blockers

The repository has no commits. It intentionally contains staged and unstaged documentation, the complete current Rust engine implementation and tests, schemas, fixtures, the local task tracker, and the normative scoring specification. No GitHub remote or Project is configured. No unrelated user change was overwritten. The remaining Alpha 1 blockers are the preserved-baseline workflow, product-revision reconciliation, final audit, and explicit user acceptance.

## Next action

Begin A1-009 in `docs/TASKS.md`: evaluate and select a recoverable Alpha 1 preservation and restoration mechanism that works without GitHub, uses the current approved dependency baseline, and preserves source, lockfile, schemas, fixtures, rules, and tests. Do not configure GitHub until the user explicitly declares Alpha 1 complete.
