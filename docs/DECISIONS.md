# Purchase Priority Application: Decision Log

This file is append-only. Superseded decisions remain in place and should link to the decision that replaces them.

## D-001 — Deterministic expert-system evaluator

- Date: 2026-08-31
- Status: Accepted

The scoring engine will be deterministic and non-generative. It will use explicit expert rules, including structured justification reasons and evidence, and retain an auditable rule trace. The engine will expose a strict input/output contract so its implementation can be replaced without changing callers.

## D-002 — Engine-only first prototype

- Date: 2026-08-31
- Status: Accepted

The first deliverable will focus on the scoring engine and formal validation. A polished GUI, user accounts, role enforcement, and external data enrichment are deferred. Inputs and immutable evaluation history will use project files.

## D-003 — Global comparison with two score concepts

- Date: 2026-08-31
- Status: Accepted

The initial comparison set is the entire supplied collection. Each item will expose both a stable method score and a collection-relative score or rank. Future filtered comparison scopes are an extension point, not initial functionality.

## D-004 — Results and reproducibility

- Date: 2026-08-31
- Status: Accepted

The headline result will remain separate from detailed diagnostics. Prototype troubleshooting can inspect the full score breakdown and triggered rules. Rule experiments may be edited for the current session, while each evaluation is preserved as a new immutable full-collection run containing the effective rule snapshot needed for reproduction.

## D-005 — Initial validation strategy

- Date: 2026-08-31
- Status: Accepted

Formal properties are the primary initial validation method, including deterministic repeatability, output bounds, monotonic relationships where defined, and consistent ranking behavior.

## D-006 — Project tracking and handoffs

- Date: 2026-08-31
- Status: Accepted

Repository issues and pull requests will be the durable task records, with GitHub Projects as the Kanban view. Durable cross-task context is split between a concise current-state document and this append-only decision log. Task handoffs occur at milestones, normally after 10-20 substantive decision questions and no later than 25.

## D-007 — Initial variable inventory

- Date: 2026-08-31
- Status: Accepted as requirements input; scoring definitions remain pending

The initial scoring-variable inventory is date, urgency, perceived value, user-entered online price comparison, and effect on other user-owned items. Product title, purchase link, cost, and the user's need/want justification are captured as metadata but excluded from baseline scoring for now.

## D-008 — Base input and output conventions

- Date: 2026-08-31
- Status: Accepted

Every active scoring variable is required. Subjective inputs should use the words `low`, `medium`, and `high` where practical, while questions needing different or finer responses use a 1-5 scale. The finalized purchase-priority score is bounded to the inclusive range 1-10. Exact scale allocation, encoding, weights, and rounding may be refined as the variables and questionnaires are developed.

## D-009 — Proactive task handoffs

- Date: 2026-08-31
- Status: Accepted

The agent owns task-length and context-risk monitoring and must explicitly tell the user when a fresh task is recommended. Handoffs occur at distinct outcomes or earlier context-risk signals, normally within 10-20 substantive decision questions and no later than 25. Before recommending the new task, the agent reaches a safe checkpoint, updates repository and GitHub tracking records, reports incomplete state, and supplies an exact starter prompt. Numerical question count is a guardrail rather than a substitute for judgment about dense context, compaction, phase changes, or recall risk.

## D-010 — Initial-prototype variable definitions

- Date: 2026-08-31
- Status: Accepted for initial prototype; completes the pending definitions in D-007 and D-008

Version 1 uses strict supplied calendar dates, whole-day age, immutable list-entry `date_added`, and inclusive thresholds at 7, 30, and 240 days. The host enforces date immutability across records, while the evaluator rejects a future `date_added`. Perceived value and owned-item effect use `low`, `medium`, and `high`, catalog-encoded as 1, 3, and 5 and normalized to formula points 0, 2, and 4. Price comparison uses a required user-entered 1-5 rating plus a declared comparison basis. Ordinary urgency orders `convenience`, `request`, and `priority`; `urgent` is a special path. These choices are versioned calibration assumptions rather than permanent claims about user preference.

The initial owned-item effect remains one aggregate rating, but `medium` and `high` require a reference to at least one item in the request's declared owned-item inventory. Reference count does not compound the score. This makes the ownership constraint testable without prematurely designing the future relationship model. Justification remains captured metadata and its adjustment stage is explicitly disabled in version 1.

## D-011 — Initial weighted scoring formula and urgent bands

- Date: 2026-08-31
- Status: Accepted for initial prototype

The ordinary path assigns integer basis-point weights of 30% age, 30% urgency, 20% perceived value, 10% price comparison, and 10% owned-item effect. Factor values are exact integer points from 0 through 4, and the weighted result is rescaled into the inclusive method-score band 1.00-8.00. The urgent path excludes age, renormalizes the remaining weights to 50% perceived value, 25% price comparison, and 25% owned-item effect, and rescales into 9.00-10.00. The unused interval between 8 and 9 guarantees visible unconditional urgent precedence while still allowing the remaining factors to order urgent candidates.

Implementations use fixed-point or exact rational arithmetic and round positive scores to hundredths with round-half-up. The initial weights are deliberately transparent and monotonic; later calibration creates a new complete rule snapshot rather than changing historical results.

## D-012 — Merit ties, deterministic order, and relative score

- Date: 2026-08-31
- Status: Accepted for initial prototype

The authoritative rounded fixed-point method score controls ranking. Equal scores share a competition-style `global_rank`. Results have a separate unique `presentation_order`, sorted by method score descending and then immutable lowercase ASCII candidate ID ascending; the ID is not treated as merit. The collection-relative result is a 0-10000 basis-point midpoint percentile that assigns equal values to ties. A singleton or all-equal collection receives the neutral value 5000. This exposes both stable scoring and collection context without inventing merit differences among tied items.

## D-013 — Versioned pure engine and immutable record contracts

- Date: 2026-08-31
- Status: Accepted for initial prototype

The version-1 engine is a pure, all-or-nothing JSON request-to-result function. It receives the evaluation date, complete collection, declared owned-item inventory, and full effective rule body inline; it performs no clock, randomness, UUID, network, environment, persistence, or default-value reads. Invalid input produces deterministically ordered JSON-Pointer errors and no partial scores. Valid output separates headline calculation from diagnostics, deep-copies the complete request snapshot, and includes canonical SHA-256 hashes for the rules, request, and calculation.

Append-only persistence is a host responsibility. The host adds record identity, recorded time, and engine/build provenance, never overwrites an earlier evaluation, and enforces cross-record facts such as `date_added` immutability. Including the full validated request and rules in every record makes reproduction independent of mutable current files or rule-set registries. The normative field shapes, formulas, rule invariants, errors, and validation properties are defined in `docs/SCORING_ENGINE_SPEC.md`.

## D-014 — Raw document, diagnostic integrity, and record precision

- Date: 2026-08-31
- Status: Accepted for initial prototype; clarifies D-013

The public evaluator accepts raw UTF-8 JSON so it can deterministically reject malformed input and duplicate object keys; a parsed-value evaluator may exist only as an internal secondary boundary. Version-1 diagnostics have an exact closed shape, canonical order, stable triggered-rule identifiers, and their own SHA-256 hash. Ranking and calculation diagnostics are invariant to set-like input array order, while the deep-copied request snapshot and request hash intentionally preserve original order.

The append-only persistence record contains host provenance plus one complete success result, whose snapshot is the sole request copy. This avoids duplicated request bodies that could disagree. The host binds each rule-set ID/revision pair to one rule hash and treats a changed candidate ID as a new identity. These clarifications make parser behavior, diagnostic auditability, and historical identity compatible across replacement engine implementations.

## D-015 — Rust-first v0.0.1A engine implementation

- Date: 2026-08-31
- Status: Accepted for the initial implementation

Version `0.0.1-alpha.1` is a Rust 2024 library crate centered on the pure evaluator boundary. It adds no UI, web framework, CLI, persistence, or ambient host services. The minimal runtime dependencies are Serde/serde_json for the JSON value boundary, SHA-2 for integrity hashes, and `url` for standards-based absolute-URL validation; date arithmetic and contract validation remain explicit engine code. Formal scoring properties use deterministic exhaustive enumeration of the finite version-1 scoring domain plus mutation and permutation tests in Rust's built-in test harness, avoiding a randomized test-framework dependency. This implementation choice does not change D-010 through D-014, the language-neutral contract, or the accepted formula.

## D-016 — Complete Regulations Codex and in-app presentation

- Date: 2026-08-31
- Status: Accepted

The application will have one complete, authoritative, legal-style compilation of every regulation developed for it. The codex will use a formal chapter-and-section hierarchy with stable numbering and internal citations, preserve amendment and supersession history, and remain traceable to accepted decisions. Its rendered form must use Naval Letter Format and 12-point Courier New. The entire codex must be viewable in the application, and the canonical source and in-app presentation must not become independently edited, divergent copies. The exact governing Naval Letter Format reference and edition remain to be confirmed before final layout implementation.

## D-017 — User-owned release definitions, local tracking, and GitHub gate

- Date: 2026-08-31
- Status: Accepted; supersedes only the release designation portion of D-015

The user exclusively defines the project's Alphas, Betas, and Versions, including their meanings and completion criteria. Until those definitions are supplied and recorded, agents must remind the user in every response and must not infer or assign work to a release stage. The existing `0.0.1-alpha.1` string is provisional package metadata with no accepted milestone meaning; this decision does not reverse D-015's Rust implementation choice. Technical schema and rule-revision identifiers may remain where required for contract compatibility and historical reproducibility, but they do not define or imply a product release stage.

`docs/TASKS.md` is the authoritative pre-GitHub work queue. GitHub setup is gated and must not occur until the user explicitly declares Alpha 1 complete; only then may open local work be migrated to GitHub Issues and a GitHub Project.

## D-018 — User approval before external-code changes

- Date: 2026-08-31
- Status: Accepted

The user must explicitly approve every future addition or change involving a crate or other dependency, vendored, copied, adapted, or generated third-party source, or other outside code before it is introduced. An approval request identifies the exact source, version or revision, purpose, license when applicable, and expected direct or transitive impact; download, installation, vendoring, copying, or commit occurs only after approval. The dependency declarations already present in `Cargo.toml` when this decision was accepted predate the gate and remain the current implementation baseline, but any addition, removal, version change, feature change, or replacement requires prior approval.

## D-019 — User-defined release stages and product revision terminology

- Date: 2026-08-31
- Status: Accepted; completes PP-003 and supersedes the recurring-reminder requirement in D-017

Alpha 1 is the core decision-engine stage. Its required outcome is that the decision-making algorithms are implemented and in place; UI and UX are outside its completion basis. The Alpha 1 engine must retain its testing methods and remain recoverable as a baseline so later additions can be exercised against the restored Alpha 1 stage before later layers are rebuilt. The preservation mechanism is an implementation choice, not established by this decision.

Alpha 2 is the terminal-application stage. Its required outcome is a functional terminal application that supports developing and exercising user-input workflows. Usability polish is not required.

Alpha 3 is the Rust-GUI stage. Its required outcome is a functional GUI in Rust with the intended workflows in place so the UX and workflows can be refined. Visual polish is not required.

Beta is an improvement-and-testing stage in which primary functions are progressively fleshed out. Initial Beta work uses revisions in the `0.x.x` family, and major Beta milestones may be developed during and after the Alpha stages. The user also defined later Beta families as `1.x.0` for Version 1, `2.x.0` for Version 2, and so forth, for development of major changes. This records the stated families but adds no unstated ordering, compatibility, or semantic-versioning rules.

A product Version is a completed major functional overhaul identified as `X.0.0`. Any complete numeric identifier `X.X.X` is called a product revision, and every product revision may be fully published. `Version` therefore means the completed `X.0.0` overhaul; `revision` means the full numeric identifier. Technical contract/schema versions and rule-set revisions remain separate identifiers and do not imply a product stage or product revision. Existing references in D-010 through D-014 to version 1 describe the technical contract and rule schema, not product Version 1.

These definitions do not declare Alpha 1 complete and do not lift the GitHub gate in D-017. The existing `0.0.1-alpha.1` package string remains provisional metadata until its relationship to the numeric product-revision system is explicitly reconciled; this decision does not silently convert, strip, publish, or endorse that identifier.
