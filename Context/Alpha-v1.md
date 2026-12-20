# PPA alpha MVP

## Scope

The local application supports adding and editing items in a dialog, scoring and ranking them, allocating an optional budget, and explicitly saving and restoring the register. The worksheet stays compact. Further visual design remains an Alpha 3 concern. External hosting is outside scope.

## Scoring

Necessity and want use anchored 0–5 choices. Necessity rates residual disruption over 30 days after adequate alternatives are used. Want rates discretionary satisfaction. Urgency is derived from days until needed, measured from the automatically recorded added date, less elapsed days and delivery lead time. Negative remaining days count as zero.

| Days until action | Urgency |
|---|---:|
| 0 | 5 |
| 1–2 | 4 |
| 3–7 | 3 |
| 8–30 | 2 |
| 31–90 | 1 |
| Over 90 or no deadline | 0 |

The default score is 50 × necessity + 30 × urgency + 20 × want. Weights and thresholds are provisional. Consequence and alternative fields provide context without extra weighted points. Zero necessity, want and consequence marks an item Skip. A positive consequence with zero necessity and want flags review. Equal scores sort by oldest added date, then ID.

## Budget

The optional USD budget uses integer cents. Greedy allocation walks ranked items, selects those that fit, and continues past those that do not. Missing prices and review flags are deferred. Skipped items are excluded. The worksheet shows remaining balance, balance before each decision and any shortfall. Greedy allocation can miss better combinations. Reserves, dependencies and recurring costs remain future work.

## Local storage

**Save locally** writes a validated, versioned snapshot of items, weights, reference date and budget. The server restores it on page load. The reference date follows the local day by default. Editing it selects an explicit date, which is preserved in the snapshot. `PPA_DATA_FILE` overrides the path; otherwise an absolute `XDG_DATA_HOME` or `$HOME/.local/share` contains `ppa/state.ppa`. The server preserves invalid files and blocks saving until a valid file is restored or the invalid file is moved aside. Saves check the snapshot revision under a cross-process lock and reject stale sessions. Reload after preserving unsaved edits, since reload discards them. A crashed process may leave a lock; remove it only after confirming no instance is saving. A single editing session per file remains the simplest workflow.

## Modules

The shared Rust library separates ranking, timing, budget and storage. The CLI calls the same calculations as the worksheet. The local HTTP transport and form adapter connect the web assets to the library. The service binds to loopback only.

## Background

[HM Treasury MCDA guidance](https://www.gov.uk/government/publications/green-book-supplementary-guidance-multi-criteria-decision-analysis/use-of-multi-criteria-decision-analysis-in-options-appraisal-of-economic-cases) and the [UK multi-criteria analysis manual](https://assets.publishing.service.gov.uk/media/5a790545e5274a2acd18b975/1132618.pdf) provide background on explicit scales and avoiding double counting. [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary) and [budget constraints](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint) provide background on benefit and affordability. These sources do not validate the product's numerical thresholds or weights.

## Run and review

See the README for Linux downloads, local startup and CLI options. The server defaults to port 3000. Set `PPA_PORT` to change it. The HTTP server handles requests sequentially for local use.

Follow `AGENTS.md` for developer verification and review. New automated tests require human approval. The senior and PM review changes and human review is required before merging into master.

## Tracking

- [MVP plan](https://github.com/DLogan99/Purchase-Priority-Application/issues/19)
- [Alpha plan](https://github.com/DLogan99/Purchase-Priority-Application/issues/20)
- [Budget selection](https://github.com/DLogan99/Purchase-Priority-Application/issues/15)
- [Local persistence](https://github.com/DLogan99/Purchase-Priority-Application/issues/17)
