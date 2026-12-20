# PPA alpha v1

## Scope
The alpha provides a local browser interface for iterative purchase scoring. Users can edit purchases, ratings, weights, deadlines in days and prices, then inspect ranked scores and explanations. The added date is captured automatically and is read-only. The CLI and Rust library remain available.

Budget selection, persistent storage, simulations and external hosting are outside this release. Page inputs are lost on refresh.

## Scoring

The provisional 50/30/20 weights apply to necessity, derived urgency and want. Necessity and want use anchored 0–5 ratings. Days until needed are entered relative to the added date and decrease as the item ages. Urgency is 5 for 0–1 days, 4 for 2–3, 3 for 4–7, 2 for 8–14, 1 for 15–30, and 0 for longer periods or no deadline.

Delay consequence (0–5) and adequate alternative (yes/no) are evidence for review without additional weighted points. Zero necessity, want and consequence marks an item Skip. A positive consequence with zero necessity and want is flagged for review. Skipped items remain visible outside ranked recommendations.

The fixed 30-day age horizon reduces the penalty from 20% to 12%, 5% and then 0% as the item reaches 25%, 50% and 100% of the horizon. Scores cannot fall below zero. Price is recorded for future affordability work and does not affect priority. Budget selection and reserves remain outside scope.

Background sources are [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary) and [OpenStax budget constraints](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint). Thresholds and weights are provisional design assumptions.

## Run locally
From the repository root, run `cargo run --locked --bin alpha` and open http://127.0.0.1:3000. Set `PPA_PORT` to change the port. The service binds to loopback only.

## Verification and review
The developer reported Rust 1.85 formatting and locked offline compilation. A local server smoke request produced the expected score. Developer verification for the new scoring rules is pending review. The senior and PM review the release candidate before human review of a merge into master.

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
