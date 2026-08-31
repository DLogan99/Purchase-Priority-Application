# Purchase Priority Application: Pre-GitHub Task Tracker

Last updated: 2026-08-31

This file is the authoritative local work queue until the user explicitly declares Alpha 1 complete. After the gate opens and the GitHub migration is performed, it remains the repository-side roadmap and cross-task index while GitHub Issues and Projects become the operational work queue. `docs/PROJECT_STATE.md` remains the concise handoff record, and `docs/DECISIONS.md` remains the append-only decision history.

## User-defined lifecycle glossary

| Term | Authoritative meaning |
|---|---|
| **Alpha 1** | Core decision engine. Decision algorithms and testing methods work; UI and UX do not affect completion. The stage remains recoverable as a baseline for testing later additions before rebuilding later layers. |
| **Alpha 2** | Functional terminal application for building and exercising user-input workflows. Usability polish is not required. |
| **Alpha 3** | Functional GUI written in Rust with the intended workflows in place for UX and workflow refinement. Visual polish is not required. |
| **Beta** | Improvement-and-testing work that fleshes out primary functions. Initial Beta work uses `0.x.x`; later user-defined families include `1.x.0` for Version 1, `2.x.0` for Version 2, and so forth. Exact ordering and validation are defined per Beta milestone. |
| **Version** | A completed major functional overhaul identified as `X.0.0`. |
| **Revision** | A complete numeric product identifier `X.X.X`. Every revision may be fully published. |

Technical contract/schema versions and rule-set revisions are separate from product revisions and Versions. D-019 is authoritative if this summary and the decision log ever appear to disagree.

## Status terms

- **In progress**: active implementation work.
- **Ready for acceptance**: implementation and current verification are complete, but milestone-specific preservation, audit, or user acceptance remains.
- **Backlog**: accepted work that has not started.
- **Waiting for user**: work whose defining decision belongs to the user.
- **Gated**: work that must not begin until its stated condition is satisfied.
- **Recurring**: a checklist or work unit repeated for each applicable revision or milestone.
- **Done**: completed and verified work.

## Project-wide gates

- **External code approval:** Before adding or changing any crate or other dependency, or introducing vendored, copied, adapted, generated, or otherwise external code, obtain the user's explicit approval using the source/version/purpose/license details required by D-018. The dependency declarations already present in `Cargo.toml` when D-018 was accepted are the current baseline; changes to that baseline are gated.
- **GitHub:** Do not configure GitHub until the user explicitly declares Alpha 1 complete, as tracked by PP-004.

## PP-001 — Implement the initial deterministic scoring engine

- **Status:** Ready for acceptance
- **Release assignment:** Alpha 1
- **Source:** `docs/SCORING_ENGINE_SPEC.md`
- **Dependency gate:** Use only the existing `Cargo.toml` baseline unless the user first approves a change under D-018.
- **Current evidence:** The evaluator, strict validation boundary, schemas, fixtures, diagnostics, hashes, and formal tests are present. On 2026-08-31, all 42 tests passed in both debug and optimized release profiles; formatting, strict Clippy checks, and the no-dependency documentation build also passed offline. No dependency declaration changed after D-018.
- **Next checkpoint:** Complete A1-009 through A1-015. Technical checks alone do not declare Alpha 1 complete.

### Alpha 1 acceptance boundary

- Core decision algorithms are implemented and conform to the accepted contract/schema-v1 specification.
- Repeatable testing methods are retained for formula, validation, ranking, diagnostics, integrity, fixtures, and rule experiments.
- A recoverable Alpha 1 baseline is preserved and can be restored to test later additions before rebuilding terminal or GUI layers.
- UI, terminal workflows, GUI workflows, and visual polish are excluded from Alpha 1 completion.
- Only the user's explicit Alpha 1 completion declaration opens the GitHub gate.

## PP-002 — Create and maintain the Regulations Codex and in-app view

- **Status:** Backlog
- **Release assignment:** Unassigned. Individual access and rendering subtasks may be consumed by Alpha 2 or Alpha 3 without assigning the whole codex epic to either stage.
- **Purpose:** Provide one complete, authoritative, legal-style compilation of every regulation developed for the application and make the complete compilation viewable in the application.

### Acceptance criteria

- The codex contains every accepted regulation and amendment, with no regulation existing only in chat history.
- The content uses a formal hierarchy with chapters, sections, subsections where needed, stable numbering, and unambiguous internal citations.
- The rendered document uses Naval Letter Format and 12-point Courier New throughout.
- The exact governing Naval Letter Format reference and edition are confirmed before the layout is treated as final.
- The application can display the complete codex legibly; the source artifact and the in-app presentation cannot silently diverge.
- Each addition, amendment, repeal, or supersession is traceable to the applicable accepted decision and preserves its history.

### Implementation note

The canonical source format and rendering approach remain open until this task is scheduled. They must support both the required formal document and the in-app view without maintaining two independently edited copies.

## PP-003 — Define Alpha, Beta, and Version stages

- **Status:** Done
- **Owner:** User
- **Completed outcome:** D-019 records Alpha 1, Alpha 2, Alpha 3, Beta, Version, and revision meanings. The recurring definition reminder is retired.
- **Remaining terminology task:** REL-002 must reconcile `0.0.1-alpha.1` before first publication without guessing a numeric product revision.

## PP-004 — Configure GitHub tracking

- **Status:** Gated
- **Gate:** Do not create or configure the GitHub remote, repository issues, pull requests, or GitHub Project until the user explicitly declares Alpha 1 complete.
- **Gate interpretation:** An agent's technical assessment, passing tests, or completion of PP-001 does not substitute for the user's declaration.
- **After the gate:** Migrate the open local tasks to GitHub Issues and use GitHub Projects as the Kanban view while retaining repository records for handoff context and decisions.

## Backlog execution rules

- Work tasks in dependency order within a phase unless a task explicitly allows parallel work.
- Do not silently broaden a task. Record newly discovered work as another task with its dependency and acceptance condition.
- Do not change accepted scoring meanings, formulas, weights, thresholds, or rule behavior through backlog implementation; those require an appended decision first.
- Do not add or change external code or dependencies without the approval package required by D-018.
- A task marked Done means its acceptance condition was verified, not merely implemented.
- A phase is not complete merely because its component tasks pass. Where the lifecycle requires user acceptance, the user's explicit declaration is the final gate.

## Alpha 1 detailed backlog — core decision engine

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| A1-001 | Maintain the normative contract/schema-v1 specification | Done | D-010 through D-014 | The complete engine inputs, outputs, formulas, validation stages, persistence boundary, invariants, and tests are specified without an implementation-blocking contradiction. |
| A1-002 | Implement the raw JSON evaluator boundary | Done | A1-001 | Strict UTF-8, malformed JSON, duplicate-key detection, Unicode-scalar handling, and parsed-value delegation conform to the contract. |
| A1-003 | Implement structural, scalar, relationship, and rule validation | Done | A1-001 | Required fields, closed shapes, types, formats, ranges, identities, references, date ordering, rule constants, conflicts, and deterministic error ordering are enforced. |
| A1-004 | Implement deterministic scoring, ranking, and collection-relative results | Done | A1-003 | Ordinary and urgent paths, exact arithmetic, half-up rounding, competition ranks, stable presentation order, and tie-aware relative scores match the specification. |
| A1-005 | Implement diagnostics, snapshots, and integrity hashes | Done | A1-004 | Full diagnostics, triggered rules, complete request snapshots, and RFC 8785-scoped SHA-256 values match the golden fixtures. |
| A1-006 | Provide machine-readable schemas and canonical fixtures | Done | A1-001, A1-005 | Request, result/failure, and record schemas parse and link; success, failure, and record fixtures are complete evaluator goldens. |
| A1-007 | Provide exhaustive and mutation-based formal tests | Done | A1-002 through A1-006 | Finite scoring domains, monotonicity, urgent precedence, boundaries, order invariance, metadata invariance, validation stages, rule mutations, and cross-document invariants are covered. |
| A1-008 | Pass offline quality verification | Done | A1-007 | Debug and optimized-release `cargo test --locked --offline`, `cargo fmt --check`, strict offline Clippy, and the no-dependency documentation build pass; current evidence is 42 passing tests on 2026-08-31. |
| A1-009 | Select the Alpha 1 preservation and restoration mechanism | Backlog | A1-008 | A documented mechanism can preserve the accepted source, lockfile, schemas, fixtures, rules, and tests without relying on chat history or GitHub. The choice respects the external-code gate. |
| A1-010 | Freeze a content-identifiable Alpha 1 baseline | Backlog | A1-009 | The baseline has a stable identity, includes every required artifact, records hashes/provenance, and can be distinguished from later work. This does not configure GitHub. |
| A1-011 | Add a later-method comparison harness | Backlog | A1-010 | A future rule or method experiment can run against both the restored Alpha 1 behavior and the new behavior, producing deterministic comparable outputs without changing the frozen baseline. |
| A1-012 | Prove restoration and rebuild from the baseline | Backlog | A1-010, A1-011 | A clean restoration reproduces the Alpha 1 build and all expected test/fixture results offline using the locked dependency baseline. |
| A1-013 | Write the Alpha 1 developer regression runbook | Backlog | A1-012 | A fresh task can restore Alpha 1, run its tests, compare a new method, interpret differences, and return to later layers using repository instructions alone. |
| A1-014 | Reconcile provisional package/revision metadata | Backlog | REL-002 | `Cargo.toml`, `Cargo.lock`, fixture provenance, documentation, and baseline records consistently use the user-approved current revision treatment; no identifier is silently converted or published. |
| A1-015 | Perform the Alpha 1 acceptance audit and obtain the user declaration | Gated | A1-009 through A1-014 | The audit maps every Alpha 1 requirement to evidence, reports the working-tree/baseline state, and the user explicitly declares Alpha 1 complete. Only that declaration opens PP-004. |

## Alpha 2 detailed backlog — functional terminal workflows

Alpha 2 favors a complete, testable workflow over terminal polish. The default starting point is a line-oriented Rust terminal host using the existing dependency baseline; any proposed TUI, argument-parser, storage, or other crate requires the D-018 approval package before use.

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| A2-001 | Add a terminal host boundary around the pure engine | Backlog | Alpha 1 completion | A Rust binary accepts terminal interaction while the library evaluator remains free of filesystem, clock, environment, and presentation concerns. |
| A2-002 | Define the local application-data layout | Backlog | A2-001 | Current inventory, candidate state, rules, immutable evaluation records, and exports have explicit paths, ownership, schemas, create/update rules, and recovery behavior. |
| A2-003 | Implement safe startup and data initialization | Backlog | A2-002 | First run creates only expected files; later runs validate existing data; corrupt or unsupported data produces actionable errors without destructive overwrite. |
| A2-004 | Implement owned-item inventory workflows | Backlog | A2-003 | A user can list, add, inspect, edit allowed metadata, and retire owned items while invalid references and identity collisions are prevented. |
| A2-005 | Implement candidate-list workflows | Backlog | A2-003 | A user can list, inspect, add, edit, and retire purchase candidates without mutating historical evaluation records. |
| A2-006 | Preserve candidate identity and `date_added` | Backlog | A2-005 | Editing never resets `date_added`; an identity change creates a new candidate; the host detects cross-record violations before evaluation. |
| A2-007 | Build the complete candidate-input questionnaire | Backlog | A2-004, A2-005 | The terminal collects every required metadata and scoring field using the accepted vocabularies, anchors, ownership references, and nullable-field behavior. |
| A2-008 | Provide field-level validation and correction loops | Backlog | A2-007 | Validation errors identify the affected question, retain valid prior answers, allow correction/cancel, and never produce a partial evaluation. |
| A2-009 | Supply host dates, record IDs, timestamps, and provenance | Backlog | A2-002 | The host supplies evaluation dates, create-only record IDs, UTC millisecond timestamps, and engine provenance without introducing ambient reads into the pure evaluator. |
| A2-010 | Evaluate the complete collection from the terminal | Backlog | A2-008, A2-009 | One command/workflow evaluates all current candidates with a complete rule body and either stores one complete result record or reports validation failure without a partial record. |
| A2-011 | Display the ranked headline results | Backlog | A2-010 | The terminal clearly shows presentation order, title/ID, method score, priority band, global rank, tie information, and collection-relative result. |
| A2-012 | Display candidate details and diagnostics | Backlog | A2-010 | A user can inspect inputs, factor points, contributions, selected path, date tier, triggered rules, ownership resolution, ranks, and integrity values without altering the result. |
| A2-013 | Persist immutable evaluation history | Backlog | A2-009, A2-010 | Success records are atomic and create-only, contain one complete result, preserve request/rules snapshots, and enforce candidate-date and rule-hash bindings across records. |
| A2-014 | Browse, inspect, and replay history | Backlog | A2-013 | A user can list records, inspect one, verify its hashes, and replay its preserved request without resolving mutable current state. |
| A2-015 | Support controlled rule experiments | Backlog | A2-010, A2-014 | A user can copy an existing rule snapshot, change only supported values, assign a distinct ID/revision, validate it, evaluate it, and retain both old and new results. |
| A2-016 | Compare experiments with the Alpha 1 baseline | Backlog | A1-011, A2-015 | The terminal can execute the documented baseline/new-method comparison and present input, calculation, rank, diagnostic, and hash differences. |
| A2-017 | Import and export supported JSON artifacts | Backlog | A2-002, A2-013 | Requests, rules, results, and records can be exported without loss and imported only after strict validation, with conflicts handled non-destructively. |
| A2-018 | Add terminal help, cancellation, and recovery behavior | Backlog | A2-007 through A2-017 | Every workflow has discoverable help, safe cancel/back behavior, EOF/interruption handling, and actionable filesystem/validation errors. |
| A2-019 | Expose the Regulations Codex content in the terminal | Backlog | REG-005, A2-001 | The terminal can display/search the canonical text and citations. Terminal display is an access path, not proof of final Courier New/Naval Letter rendering. |
| A2-020 | Add unit, integration, and end-to-end workflow tests | Backlog | A2-003 through A2-019 | Temporary isolated data roots cover new/existing/corrupt state, CRUD, evaluation, validation correction, history, replay, experiments, import/export, interruption, and baseline comparison. |
| A2-021 | Document and package the terminal application | Backlog | A2-020 | A clean supported environment can build and run the terminal application offline from locked inputs using documented commands and data locations. |
| A2-022 | Perform Alpha 2 workflow acceptance | Gated | A2-001 through A2-021 | Every intended user-input workflow completes end to end in the terminal, known rough edges are recorded, and the user accepts the functional terminal stage. |

## Alpha 3 detailed backlog — functional Rust GUI

Alpha 3 prioritizes functional workflow completeness over visual polish. No GUI framework or asset dependency may be added until the user approves its exact source, revision, purpose, license, and dependency impact under D-018.

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| A3-001 | Select and obtain approval for the Rust GUI stack | Gated | Alpha 2 workflow evidence | Candidate frameworks are evaluated against supported platforms, accessibility, rendering, packaging, maintenance, licenses, and dependency impact; the user explicitly approves the selected external code before it is added. |
| A3-002 | Add the GUI host while preserving engine isolation | Backlog | A3-001 | The GUI calls the same pure engine contract and shared host services; scoring logic is not duplicated in widgets or view models. |
| A3-003 | Implement the functional application shell and navigation | Backlog | A3-002 | A user can reach candidates, owned items, evaluation, results, history, experiments, settings/data paths, and regulations without dead ends. |
| A3-004 | Reuse and adapt Alpha 2 persistence/host services | Backlog | A3-002, A2-013 | Terminal and GUI paths read/write compatible records and enforce the same identity, immutability, validation, and recovery rules. |
| A3-005 | Build the owned-item inventory interface | Backlog | A3-003, A3-004 | List, add, inspect, edit-allowed, and retire flows work and prevent invalid ownership references. |
| A3-006 | Build the candidate list and detail interface | Backlog | A3-003, A3-004 | Candidate summaries and full details are navigable, deterministic, and clearly distinguish current state from historical snapshots. |
| A3-007 | Build candidate add/edit workflows | Backlog | A3-005, A3-006 | Every required input is collectable with anchors/help, ownership selection, nullable metadata, validation feedback, cancellation, and immutable identity/date rules. |
| A3-008 | Build the evaluation workflow | Backlog | A3-007 | A user can review the complete collection/rules/date, run evaluation, see progress/error state, and create exactly one immutable success record. |
| A3-009 | Build the ranked results interface | Backlog | A3-008 | The GUI clearly presents scores, priority bands, merit ranks, ties, presentation order, and relative results without visually implying ID tie-break merit. |
| A3-010 | Build result details and troubleshooting diagnostics | Backlog | A3-008 | A user can inspect formula components, rules, ownership resolution, ranking, snapshots, hashes, and validation failures in a readable hierarchy. |
| A3-011 | Build history, replay, and comparison interfaces | Backlog | A3-004, A3-010 | A user can browse immutable records, verify/replay one, and compare a current or experimental method with Alpha 1 and another stored result. |
| A3-012 | Build controlled rule-experiment interfaces | Backlog | A3-011 | Supported rule edits are constrained and explained, unsupported changes are rejected, identifiers cannot collide with different hashes, and original records remain immutable. |
| A3-013 | Build the in-app Regulations Codex viewer | Backlog | REG-005, REG-008, A3-003 | The complete codex, hierarchy, citations, status, and amendment history are viewable from canonical content without a second independently edited copy. |
| A3-014 | Implement resilient GUI error and recovery states | Backlog | A3-004 through A3-013 | Invalid/corrupt data, permission failures, unsupported revisions, engine validation failures, and interrupted writes are explained without crash, silent loss, or destructive reset. |
| A3-015 | Establish functional keyboard and accessibility behavior | Backlog | A3-003 through A3-014 | Primary workflows are operable without a pointing device, focus/order/labels are coherent, text is legible, and accessibility gaps are recorded for Beta refinement. |
| A3-016 | Add GUI workflow and engine-parity tests | Backlog | A3-005 through A3-015 | Automated tests cover core screens/state transitions and prove terminal/GUI operations produce contract-equivalent engine requests and stored records. |
| A3-017 | Package reproducible functional GUI builds | Backlog | A3-016 | Documented locked builds produce launchable artifacts for each supported target without hidden setup or unapproved external code/assets. |
| A3-018 | Conduct workflow walkthroughs and capture UX refinements | Backlog | A3-017 | Representative end-to-end use identifies friction, ambiguity, and missing transitions; findings become Beta tasks rather than untracked chat notes. |
| A3-019 | Perform Alpha 3 functional acceptance | Gated | A3-001 through A3-018 | The GUI completes intended workflows reliably, visual-polish omissions are explicitly recorded, and the user accepts the functional GUI stage. |

## Regulations Codex detailed backlog

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| REG-001 | Confirm the governing Naval Letter Format authority and edition | Backlog | None | The exact authoritative source and edition are recorded with the layout rules the codex must follow; no unofficial summary silently becomes normative. |
| REG-002 | Define the canonical regulation record model | Backlog | REG-001 | Chapters, sections, subsections, citations, status, authority, effective dates, amendment history, supersession, and decision cross-references have stable machine-readable meanings. |
| REG-003 | Choose one canonical source and derived-render architecture | Backlog | REG-002 | One editable source can generate the legal-style file and in-app views; generated outputs cannot become independently authoritative. Any required external tool/code is approved first. |
| REG-004 | Crosswalk every accepted decision and normative engine rule | Backlog | REG-002 | Each applicable requirement in D-001 onward, the variable catalog, and the engine specification maps to a codex provision or an explicit non-regulatory exclusion. |
| REG-005 | Draft the complete initial Regulations Codex | Backlog | REG-003, REG-004 | Every developed regulation is expressed in the formal hierarchy with stable citations, defined terms, authority, status, and traceability; nothing exists only in chat. |
| REG-006 | Validate hierarchy, numbering, citations, and completeness | Backlog | REG-005 | Automated/mechanical checks find duplicate identifiers, broken citations, orphan provisions, missing decision mappings, and inconsistent status/history. |
| REG-007 | Implement amendment, repeal, and supersession workflow | Backlog | REG-005 | Changes preserve prior text/history, identify authority and effective state, update cross-references, and never silently rewrite past regulations. |
| REG-008 | Implement Naval Letter Format rendering in 12-point Courier New | Backlog | REG-001, REG-003, REG-005 | The complete rendered file follows the confirmed naval format and uses 12-point Courier New throughout, with chapters/sections readable across page boundaries. |
| REG-009 | Resolve Courier New availability and licensing | Gated | REG-003 | Supported systems can render the required font legally. No font file is copied, generated, vendored, or bundled without the user's external-asset/code approval and documented license. |
| REG-010 | Render and visually verify the complete document | Backlog | REG-008, REG-009 | Page-by-page inspection confirms font, size, margins, headings, numbering, tables, citations, page breaks, headers/footers, and no clipped or missing content. |
| REG-011 | Provide terminal codex access | Backlog | REG-005, A2-001 | A2 can display and search canonical codex content while clearly distinguishing terminal text from the final legal-format rendering. |
| REG-012 | Provide the GUI codex viewer | Backlog | REG-005, REG-008, A3-003 | A3 displays the full codex and navigation from the same canonical source with no content drift. |
| REG-013 | Add source-to-render/view synchronization checks | Backlog | REG-006, REG-010, REG-012 | CI/local verification fails when a decision-backed regulation is missing, a derived artifact is stale, or in-app content differs from the canonical source. |
| REG-014 | Define codex publication and archival procedure | Backlog | REG-007, REG-010, REL-004 | Each published revision can include a reproducible codex artifact with its effective revision, content hash, amendment history, and archived predecessor. |

## Beta, product revision, and Version backlog

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| REL-001 | Record lifecycle terminology and retire the recurring reminder | Done | User definition | D-019, `AGENTS.md`, this tracker, and project state consistently use Alpha, Beta, Version, and revision as the user defined them. |
| REL-002 | Reconcile `0.0.1-alpha.1` with numeric product revisions | Waiting for user | D-019 | The user decides whether/how prerelease suffixes relate to product revisions and identifies the current publishable `X.X.X`; package, lockfile, fixtures, and docs can then be updated consistently. |
| REL-003 | Define the per-revision release manifest | Backlog | REL-002 | Each publishable revision records product revision, stage/family, source identity, contract/rule versions, dependency lock hash, supported targets, artifact hashes, and codex revision. |
| REL-004 | Create a publication checklist for every revision | Backlog | REL-003 | A recurring checklist covers clean source identity, approved dependencies, tests, formatting/lints, schemas, fixtures, migrations, docs/codex, licenses, artifacts, hashes, release notes, rollback, and publication evidence. |
| REL-005 | Maintain a human-readable change and migration record | Recurring | REL-004 | Every published revision explains behavior changes, compatibility, data/schema/rule migrations, known issues, and rollback/restore implications. |
| REL-006 | Produce reproducible, integrity-verifiable artifacts | Recurring | REL-003, REL-004 | Another supported environment can reproduce each artifact from recorded source/lock inputs and verify its hashes. |
| REL-007 | Run the initial `0.x.x` Beta improvement cycle | Backlog | Relevant Alpha capability | Each planned `0.x.x` revision has a bounded scope, tests primary functions affected by that scope, passes REL-004, and may be fully published. |
| REL-008 | Establish later `X.x.0` Beta-family work | Backlog | Product Version family exists | Work items can be assigned to the user-defined family examples such as `1.x.0` or `2.x.0` without assuming unstated SemVer ordering or compatibility. |
| REL-009 | Define scope and validation bar per Beta milestone | Recurring | REL-007 or REL-008 | Each Beta milestone names the primary functions being fleshed out, entry state, acceptance evidence, regression scope, migration impact, and publication revision before implementation. |
| REL-010 | Perform compatibility and migration analysis | Recurring | Proposed revision scope | Input, result, record, rule, persistence, terminal, GUI, and codex compatibility are assessed; required migrations and downgrade limits are tested. |
| REL-011 | Preserve a restorable reference for every published revision | Recurring | REL-004 | Source, dependencies, rules, schemas, fixtures, tests, docs, and artifacts remain identifiable and restorable for regression or rollback. |
| REL-012 | Define each proposed product Version overhaul | Recurring | User identifies a major overhaul | The intended `X.0.0` Version has explicit functional scope, excluded work, migration/compatibility policy, Alpha/Beta evidence, acceptance criteria, and user approval. |
| REL-013 | Complete and publish a product Version | Recurring | REL-012 | The major overhaul is complete, passes its acceptance and publication checklists, is identified as `X.0.0`, and has restorable artifacts and codex history. |
| REL-014 | Triage post-publication findings into the backlog | Recurring | Any published revision | Defects, workflow gaps, method questions, compatibility issues, and enhancements become traceable tasks assigned to a revision family or left explicitly unassigned. |

## GitHub migration backlog — begins only after Alpha 1 declaration

| ID | Task | Status | Depends on | Done when |
|---|---|---|---|---|
| GH-001 | Verify and record the explicit Alpha 1 completion declaration | Gated | A1-015 | The user's declaration and baseline identity are recorded in project state and decisions; PP-004 changes from Gated to In progress. |
| GH-002 | Decide repository destination, ownership, visibility, and access | Gated | GH-001 | The exact GitHub owner, repository name, visibility, collaborator access, and authentication path are user-approved. |
| GH-003 | Create and configure the GitHub remote | Gated | GH-002 | The repository exists at the approved destination, the remote is correct, and no unrelated local state is lost or exposed. |
| GH-004 | Establish initial history and Alpha 1 reference | Gated | GH-003 | Local history, the accepted Alpha 1 source identity, and any approved tag/reference are pushed and verified. |
| GH-005 | Migrate open backlog items to GitHub Issues | Gated | GH-004 | Every non-Done local task has one durable issue with scope, dependencies, acceptance criteria, labels/milestone, and source-document link; mappings are recorded here. |
| GH-006 | Configure the GitHub Project Kanban view | Gated | GH-005 | Issues appear in an agreed workflow with status, phase/family, priority, dependencies/blockers, and release-revision fields. |
| GH-007 | Add issue, decision, bug, and pull-request templates | Gated | GH-005 | New work consistently captures acceptance criteria, tests, decision impact, external-code approval, migration, codex impact, and handoff evidence. |
| GH-008 | Define branch, review, and merge protections | Gated | GH-004 | Protected targets, review rules, required checks, history policy, and emergency process are documented and configured to the user's repository permissions. |
| GH-009 | Add approved automated checks | Gated | GH-007, GH-008 | Required format, lint, test, fixture, schema, codex, and documentation checks run without unapproved third-party actions or code. |
| GH-010 | Complete tracker cutover | Gated | GH-005 through GH-009 | GitHub becomes the operational queue, repository docs link each active issue/project, no task is lost, and duplicate local status maintenance is removed. |

## Future decision-method backlog — unassigned until scoped

| ID | Task | Status | Done when |
|---|---|---|---|
| METH-001 | Build a representative calibration corpus | Backlog | Representative collections cover plausible ages, urgencies, subjective responses, prices, ownership effects, ties, and edge cases without changing historical fixtures. |
| METH-002 | Calibrate encodings, weights, and bands | Backlog | Candidate changes are evaluated against the corpus, monotonicity/bounds/urgent precedence remain explicit, tradeoffs are reported, and any accepted change creates a new complete rule snapshot and decision. |
| METH-003 | Research the perceived-value questionnaire basis | Backlog | The intended physiological, psychological, behavioral-economic, or combined basis is resolved using credible sources and translated into testable deterministic design constraints. |
| METH-004 | Design and validate the perceived-value questionnaire | Backlog | Questions, anchors, scoring, missing-data behavior, explanation trace, reliability checks, and derived-variable contract are specified and empirically reviewed before replacing direct input. |
| METH-005 | Standardize manual price comparison | Backlog | Comparison set, exact-product/substitute/category rules, condition/location/time handling, evidence capture, and rating anchors are reproducible and understandable. |
| METH-006 | Design optional automated price research | Backlog | Sources, matching, normalization, freshness, failures, user review, audit evidence, privacy, and deterministic engine handoff are specified before any integration is added. |
| METH-007 | Model per-owned-item effects | Backlog | Relationship types/strengths, ownership proof, overlap, diminishing returns, reference limits, aggregation, diagnostics, and monotonicity properties are decision-complete. |
| METH-008 | Design structured justification/evidence adjustment | Backlog | Reason taxonomy, evidence schema, eligibility, weights, precedence, bounds, explanations, abuse resistance, and interaction with baseline factors are specified before enabling the currently disabled stage. |
| METH-009 | Evaluate calendar-month aging | Backlog | Fixed-day and calendar-month behavior are compared at month ends/leap years; migration, reproducibility, and threshold effects are documented before any change. |
| METH-010 | Evaluate exceptions to urgent precedence | Backlog | Candidate exceptions, safety constraints, ordering consequences, explanations, and formal properties are specified; no exception exists without an accepted replacement decision. |
| METH-011 | Add filtered comparison scopes | Backlog | Scope definitions, membership, ranking/relative-score semantics, empty/singleton behavior, persistence, diagnostics, and UI selection are explicit while global comparison remains reproducible. |
| METH-012 | Version and migrate future method contracts | Backlog | New fields/rules/results coexist with immutable historical records, have explicit adapters or rejection behavior, and remain replayable without mutable registries. |

## Future platform backlog — unassigned until scoped

| ID | Task | Status | Done when |
|---|---|---|---|
| PLAT-001 | Define long-term persistence architecture | Backlog | Storage, transactions, append-only guarantees, indexing, concurrency, corruption detection, migration, and export remain compatible with complete immutable evaluation records. |
| PLAT-002 | Define data/schema migration tooling | Backlog | Forward migration, validation, dry run, backup, rollback limits, idempotence, and audit logs are specified and tested across supported revisions. |
| PLAT-003 | Add backup, restore, and disaster-recovery workflows | Backlog | Users can verify backups, restore current and historical records, detect incomplete recovery, and preserve identities/hashes without silent overwrite. |
| PLAT-004 | Define accounts and authentication if multi-user use is planned | Backlog | Identity, local/remote mode, credential storage, recovery, session behavior, and migration from single-user data are explicit before implementation. |
| PLAT-005 | Define roles and diagnostic visibility | Backlog | Permissions for inputs, rules, results, diagnostics, history, codex amendments, exports, and administration are least-privilege and testable. |
| PLAT-006 | Perform privacy, security, and threat modeling | Backlog | Sensitive fields, trust boundaries, attack surfaces, data retention, secrets, supply chain, malicious imports, authorization, and mitigations are documented and tested. |
| PLAT-007 | Establish performance and capacity targets | Backlog | Collection size, history volume, evaluation latency, startup, storage, rendering, and import/export limits have measured targets and regression tests. |
| PLAT-008 | Establish accessibility requirements beyond Alpha 3 minimums | Backlog | Keyboard, screen-reader semantics, contrast, scaling, motion, error identification, document accessibility, and supported-platform behavior have acceptance tests. |
| PLAT-009 | Define observability and support diagnostics | Backlog | Logs and diagnostic bundles are deterministic where required, redact private data, distinguish engine/host failures, and can be exported with user consent. |
| PLAT-010 | Design external integrations | Backlog | Each integration has explicit data flow, authentication, permissions, failure/offline behavior, rate limits, provenance, privacy, and deterministic engine boundary. |
| PLAT-011 | Create installer, updater, and uninstall behavior | Backlog | Supported platforms can install, update, roll back where supported, and uninstall without losing user data; every change follows revision and external-code gates. |
| PLAT-012 | Maintain user, operator, and developer documentation | Recurring | Each published revision has accurate setup, workflows, data locations, recovery, diagnostics, method explanations, privacy, codex, API/contract, and contribution guidance. |
| PLAT-013 | Guarantee data portability and user-controlled export | Backlog | A user can export complete current data, history, rules, codex state, and provenance in documented non-lossy formats and verify re-import behavior. |
