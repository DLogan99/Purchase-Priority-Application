# PPA standalone alpha

## Scope

The alpha runs as a native Linux desktop window. Scoring, timing, budget selection and local storage remain separate Rust modules. The application has no browser or HTTP server and requires no network connection at runtime.

## Workflow

Add and edit purchases in a native dialog. Calculate priorities and optional budget allocation in the register. Save locally to persist the register and settings. The application restores the latest valid snapshot at startup.

## Scoring

Necessity measures residual disruption over 30 days after adequate alternatives. Want measures discretionary satisfaction. Urgency uses days until action, accounting for time on the list and delivery lead time. The default weights are 50/30/20. Numerical bands and weights remain provisional. Equal scores sort by oldest added date, then ID.

## Budget and storage

The budget uses integer cents and greedy ranked selection. Missing prices and review flags are deferred. Greedy selection can miss better combinations. Local snapshots are versioned, validated and protected by revision checks and a save lock. See README for recovery and data paths.

## Distribution

The Linux workflow packages the desktop application for offline use. See README for the supported baseline, launch instructions and FUSE fallback. Further visual design remains Alpha 3 work.

## Review

Follow AGENTS.md for verification and approval. Human review remains required before merging to master.
