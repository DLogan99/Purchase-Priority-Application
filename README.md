# Purchase Priority Application

A local Rust application for ranking purchases, explaining priorities and allocating a budget.

## Download for Linux

Open [GitHub Releases](https://github.com/DLogan99/Purchase-Priority-Application/releases) and download `ppa-alpha-linux-x86_64.tar.gz` from the desired release. The archive targets 64-bit x86 Linux with glibc 2.35 or newer.

Extract the archive, enter the extracted directory and run `./ppa-alpha`. Keep the terminal open and visit <http://127.0.0.1:3000>. Press Ctrl+C in the terminal to stop the server. No Rust installation is required. Releases include `SHA256SUMS`.

Pull request and master builds are available as temporary artifacts in the [Actions tab](https://github.com/DLogan99/Purchase-Priority-Application/actions/workflows/linux-release.yml). Set `PPA_PORT` to use another port, for example `PPA_PORT=3001 ./ppa-alpha`.

## Use the worksheet

1. Choose **Add item** to open the entry dialog. Enter the name, necessity, want, days until needed, delivery lead time and optional price. Use **Add and next** to enter several items in a row. The register supports up to 10,000 items per snapshot.
2. The added date is recorded automatically. Use **Edit** or **Remove** in the register to change an item. Editing preserves the added date.
3. The reference date follows the local day by default. Editing it selects an explicit date that is preserved when saved. Set an optional USD budget and choose **Calculate**. The register shows scores, explanations and budget decisions.
4. Choose **Save locally** to keep the register, settings and budget. The application restores the saved state when it starts or the page reloads. Unsaved changes are lost on reload or exit.

The service binds to loopback only. The default data file is `$XDG_DATA_HOME/ppa/state.ppa` when `XDG_DATA_HOME` is an absolute path, otherwise `$HOME/.local/share/ppa/state.ppa`. Set `PPA_DATA_FILE` to override it. A relative override is relative to the process working directory.

Snapshots are validated and saved through a temporary file and rename. Each save checks the current revision under a file lock. If another session saved first, the stale save is rejected. Copy any unsaved changes you want to keep, then reload the page to restore the latest saved register. Reloading discards unsaved changes.

A corrupt or unsupported existing snapshot is preserved and saving is blocked. To recover, stop the app, copy the file to a safe location, then restore a valid copy or move the damaged file aside before restarting. An interrupted save may leave a `.state.ppa.lock` file beside the snapshot. Remove the lock only after confirming no instance is saving, then retry.

## Scoring and budget

Necessity measures the disruption of going without the minimum adequate purchase over the next 30 days, after using adequate alternatives. Its scale runs from 0 for no practical need through minor and recurring inconvenience, important function disruption and serious loss, to 5 for critical harm or loss of basic needs. Want measures discretionary satisfaction from 0 for no desire to 5 for very strong interest.

Enter days from the added date until the item is needed, or leave the field blank for no deadline. Delivery lead days default to zero. Elapsed time reduces the remaining days, and lead time is subtracted to determine days until action. Past deadlines count as zero days. Urgency uses the following provisional bands.

| Days until action | Urgency |
|---|---:|
| 0 | 5 |
| 1–2 | 4 |
| 3–7 | 3 |
| 8–30 | 2 |
| 31–90 | 1 |
| Over 90 or no deadline | 0 |

The score is necessity × 50 + urgency × 30 + want × 20 by default. Weights are configurable. The optional delay consequence and adequate alternative fields provide context. An item with zero necessity, want and consequence is marked **Skip**. Zero necessity and want with a positive consequence is flagged for review. Equal scores sort by oldest added date, then ascending ID. The date does not add a separate penalty.

A budget allocates USD cents in ranking order. Items that fit are selected. Items that do not fit are deferred and the available balance and shortfall are shown. Missing prices and items needing review are deferred. Skipped items do not consume the budget. This greedy method can miss a better combination and does not model reserves, dependencies or recurring costs.

Weights and thresholds are provisional design assumptions. Conceptual background comes from [HM Treasury MCDA guidance](https://www.gov.uk/government/publications/green-book-supplementary-guidance-multi-criteria-decision-analysis/use-of-multi-criteria-decision-analysis-in-options-appraisal-of-economic-cases), the [UK multi-criteria analysis manual](https://assets.publishing.service.gov.uk/media/5a790545e5274a2acd18b975/1132618.pdf), [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary) and [OpenStax budget constraints](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint). These sources do not establish the numerical bands or weights.

## Run from source

Install the pinned Rust toolchain in `rust-toolchain.toml`, then run

```sh
cargo run --locked --bin alpha
cargo run --locked -- --help
cargo run --locked -- --as-of 2027-01-11 --budget 150 --purchase 1 "Boots" 5 2 10 4 no --added 1 2027-01-01 --price 1 120 --lead 1 3
```

The CLI accepts repeated `--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no` arguments. Use `--added ID YYYY-MM-DD`, `--price ID USD` and `--lead ID DAYS` for optional per-item values. Added dates default to the reference date, which defaults to today in UTC. `--weights N,U,W` changes weights. The CLI calculates from arguments and does not save the worksheet.

## Structure

- `src/ranking.rs` calculates scores and deterministic ordering.
- `src/timing.rs` handles dates, lead times and USD amounts.
- `src/budget.rs` allocates the budget and explains decisions.
- `src/storage.rs` validates and saves versioned local snapshots.
- `src/main.rs` provides the CLI.
- `src/bin/alpha/transport.rs` serves the loopback interface and local state.
- `src/bin/alpha/adapter.rs` translates forms and results.
- `web/alpha.html`, `web/alpha.css` and `web/alpha.js` implement the worksheet and item dialog.

## Development and releases

The toolchain is pinned and `Cargo.lock` is committed. Use `cargo check --locked` for a compile check. Follow `AGENTS.md` for testing and review approvals.

After merging the release workflow, push a version tag such as `v0.1.0-alpha.1`. GitHub Actions builds the Linux archive and attaches it to the release. Hyphenated tags are prereleases. Re-running the workflow replaces matching assets.
