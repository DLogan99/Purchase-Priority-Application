# Purchase Priority Application

A local Rust application for ranking purchases, explaining priorities and allocating a budget.

## Linux desktop application

Download the Linux desktop AppImage from the [GitHub Releases](https://github.com/DLogan99/Purchase-Priority-Application/releases) page. Pull request builds are available under Artifacts in the [Linux workflow](https://github.com/DLogan99/Purchase-Priority-Application/actions/workflows/linux-release.yml).

Extract the Actions artifact if necessary, then run the AppImage from a terminal or file manager.

```sh
chmod +x PPA-linux-x86_64.AppImage
./PPA-linux-x86_64.AppImage
```

The application opens a native window. It works offline after download and needs no browser, local web server or Rust installation. The Linux build targets x86-64 systems compatible with the Ubuntu 22.04 baseline and requires an X11 or XWayland desktop session. If FUSE is unavailable, use `./PPA-linux-x86_64.AppImage --appimage-extract-and-run`.

## Use the application

1. Choose **Add** to enter a purchase in the dialog. Use **Edit** or **Remove** to change the register.
2. Choose **Settings** to set an optional USD budget, weights and reference date. Rankings update automatically.
3. Save locally to keep the register, settings and budget. The application restores the saved state when it starts. The app prompts to save unsaved changes on exit.

The default data file is `$XDG_DATA_HOME/ppa/state.ppa` when `XDG_DATA_HOME` is an absolute path, otherwise `$HOME/.local/share/ppa/state.ppa`. Set `PPA_DATA_FILE` to override it.

Snapshots are validated and saved through a temporary file and rename. Each save checks the current revision under a file lock. If another session saved first, the stale save is rejected. Preserve unsaved edits before reloading the latest register.

A corrupt or unsupported snapshot is preserved and saving is blocked. Stop the app, copy the file to a safe location, then restore a valid copy or move the damaged file aside before restarting. An interrupted save may leave a lock file beside the snapshot. Remove it only after confirming no instance is saving.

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
cargo run --locked --bin ppa-desktop
cargo run --locked --bin purchase-priority -- --help
cargo run --locked --bin purchase-priority -- --as-of 2027-01-11 --budget 150 --purchase 1 "Boots" 5 2 10 4 no --added 1 2027-01-01 --price 1 120 --lead 1 3
```

The CLI accepts repeated `--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no` arguments. Use `--added ID YYYY-MM-DD`, `--price ID USD` and `--lead ID DAYS` for optional per-item values. Added dates default to the reference date, which defaults to today in UTC. `--weights N,U,W` changes weights. The CLI calculates from arguments and does not save the worksheet.

## Structure

- `src/ranking.rs` calculates scores and deterministic ordering.
- `src/timing.rs` handles dates, lead times and USD amounts.
- `src/budget.rs` allocates the budget and explains decisions.
- `src/storage.rs` validates and saves versioned local snapshots.
- `src/main.rs` provides the CLI.
- `src/bin/ppa-desktop.rs` starts the native desktop application.
- `src/desktop/` contains the native interface and GTK bindings.

## Development and releases

The toolchain is pinned and `Cargo.lock` is committed. Linux source builds need the GTK 3 runtime libraries. Use `cargo check --locked` for a compile check. Follow `AGENTS.md` for testing and review approvals.

After merging the release workflow, push a version tag such as `v0.1.0-alpha.1`. GitHub Actions builds the Linux AppImage and attaches it to the release. Hyphenated tags are prereleases. Re-running the workflow replaces matching assets.
