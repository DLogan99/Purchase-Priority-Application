# PPA alpha v1

## Scope
The alpha provides a local browser interface for iterative purchase scoring. Users can edit purchases, ratings, weights and prices, then inspect ranked scores and explanations. The added date is captured automatically and is read-only. The CLI and Rust library remain available.

Budget selection, persistent storage, simulations and external hosting are outside this release. Page inputs are lost on refresh.

## Scoring
The base score is the sum of necessity, urgency and want ratings (0–5) multiplied by configurable weights, initially 50/30/20. Higher adjusted scores rank first. Equal scores sort by ascending purchase ID.

The added date determines time on the list. The worksheet records the local calendar date when an item is added. The CLI defaults to the reference date and accepts an explicit added date. The reference date defaults to today in UTC. Price is optional and selects the aging horizon. Prices up to $10, $100 and $1,000 use 7, 14 and 30 days respectively. Higher prices use 90 days. Without a price, the horizon is 30 days.

| Time on list as share of horizon | Penalty as share of maximum score |
|---|---:|
| Under 25% | 20% |
| 25% to under 50% | 12% |
| 50% to under 100% | 5% |
| 100% or more | 0% |

The maximum is five times the sum of the weights. Penalties round down and scores cannot fall below zero. Future added dates count as zero days on the list.

## Run locally
From the repository root, run `cargo run --locked --bin alpha` and open http://127.0.0.1:3000. Set `PPA_PORT` to change the port. The service binds to loopback only.

## Verification and review
The developer reported Rust 1.85 formatting and locked offline compilation. A local server smoke request produced the expected score. Browser inspection previously confirmed worksheet entry and ranking. The date now records when an item is added. The senior and PM review the release candidate before human review of a merge into master.

No automated tests were added or run. New tests require human approval under AGENTS.md. The local HTTP server is intended for individual alpha use and handles connections sequentially.

## Tracking
- [MVP plan](https://github.com/DLogan99/Purchase-Priority-Application/issues/19)
- [Alpha plan](https://github.com/DLogan99/Purchase-Priority-Application/issues/20)
- [Interactive interface](https://github.com/DLogan99/Purchase-Priority-Application/issues/28)
- [Alpha integration PR](https://github.com/DLogan99/Purchase-Priority-Application/pull/29)

## Linux downloads
GitHub Actions builds the x86-64 Linux alpha archive on pull requests, pushes to master and version tags. Version tags publish the archive and checksum to GitHub Releases. The release workflow requires repository Actions and release write permissions. Other platforms are deferred.

## Worksheet and module boundaries

The alpha uses a compact, spreadsheet-style register with a separate new purchase form. Further UI design is deferred to Alpha 3. The web assets handle presentation and interaction, the adapter translates requests and results, and the transport serves local HTTP. Ranking and timing remain in the shared Rust library.

The senior developer can verify the non-UI modules. Human usability review focuses on the worksheet. Human review remains required before a merge to master under AGENTS.md.
