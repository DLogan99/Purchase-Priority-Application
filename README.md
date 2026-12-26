# Purchase Priority Application

A local Rust application for ranking purchases, explaining priorities and allocating a budget.

Alpha v3 includes Reactor, Modern and Minimal desktop layouts with selectable color schemes. See [desktop settings](Context/Appearance.md). See [Alpha v3 notes](Context/Alpha-v3.md) and [Alpha v2 scoring notes](Context/Alpha-v2.md).

## Linux desktop application

Download the Linux desktop AppImage from the [GitHub Releases](https://github.com/DLogan99/Purchase-Priority-Application/releases) page. Pull request builds are available under Artifacts in the [Linux workflow](https://github.com/DLogan99/Purchase-Priority-Application/actions/workflows/linux-release.yml).

Extract the Actions artifact if necessary, then run the AppImage from a terminal or file manager.

```sh
chmod +x PPA-linux-x86_64.AppImage
./PPA-linux-x86_64.AppImage
```

The application opens a native window. It works offline after download and needs no browser, local web server or Rust installation. The Linux build targets x86-64 systems compatible with the Ubuntu 22.04 baseline and requires an X11 or XWayland desktop session. If FUSE is unavailable, use `./PPA-linux-x86_64.AppImage --appimage-extract-and-run`.

For Linux taskbar and application menu icons, open **Settings → Appearance → Install desktop icon**. This adds a desktop entry and icon to your user data directory. Launch the app from the application menu after installation. If you move the AppImage, run it from its new location and install the icon again. Some desktops take a moment to refresh their menus.

To remove the integration, delete `io.github.dlogan99.PurchasePriority.desktop` from the `applications` directory and `io.github.dlogan99.PurchasePriority.svg` from `icons/hicolor/scalable/apps` in `$XDG_DATA_HOME` or `$HOME/.local/share`. The application has no system tray service.

## Use the application

1. Choose **Add** or press **Ctrl+N** to enter a purchase. Select a row and use **Edit** or **Ctrl+E** to change it. Use **Remove** to delete it.
2. Choose **Settings** to set the layout and color scheme, optional USD budget, weights and reference date. Applied changes are saved automatically.
3. Adding, editing, removing and restoring items also saves automatically. The application restores the saved state when it starts. If a save fails, the register remains marked unsaved. Choose **Save** or press **Ctrl+S** to retry.

The default data file is `$XDG_DATA_HOME/ppa/state.ppa` when `XDG_DATA_HOME` is an absolute path, otherwise `$HOME/.local/share/ppa/state.ppa`. Set `PPA_DATA_FILE` to override it.

Snapshots are validated and saved through a temporary file and rename. Version 5 stores appearance preferences and category ratings. Older scalar ratings are preserved in the corresponding Other categories. Snapshots before version 5 use the Reactor and Phosphor defaults. Each save checks the current revision under a file lock. If another session saved first, the stale save is rejected. Preserve unsaved edits before reloading the latest register.

A corrupt or unsupported snapshot is preserved and saving is blocked. Stop the app, copy the file to a safe location, then restore a valid copy or move the damaged file aside before restarting. An interrupted save may leave a lock file beside the snapshot. Remove it only after confirming no instance is saving.

## Scoring and budget

Rate each necessity category for the residual disruption of going without the minimum adequate purchase over the next 30 days, after using adequate alternatives. Categories cover basic needs, health and safety, essential transport, work and education, household and care, and other. The scale runs from 0 for no practical need through minor and recurring inconvenience, important function disruption and serious loss, to 5 for critical harm or loss of basic needs.

Rate discretionary satisfaction separately for hobby and enjoyment, convenience, comfort, learning, social value and other. The scale runs from 0 for no desire through slight, mild, moderate and strong interest to 5 for very strong interest. The highest category rating becomes the necessity or want total. This avoids adding overlapping benefits twice. Score details show the category ratings and weighted contributions.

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

The Recommendation column gives a simple action even without a budget. **Buy now** means necessity is 4–5, or necessity is at least 2 and urgency is 4–5. **Wait** means the item has some benefit but does not meet that rule. **Avoid** means necessity and want are both zero. **Review** flags conflicting delay evidence for an item with zero necessity and want. These are provisional decision rules.

A budget allocates USD cents in ranking order to Buy now candidates. Wait items do not reserve funds. Items that fit are selected. Items that do not fit are deferred and the available balance and shortfall are shown. When a budget is set, items without funds or a price show **Wait** until they can be selected. The separate Budget column explains allocation. Missing prices and items needing review are deferred. Skipped items do not consume the budget. This greedy method can miss a better combination and does not model reserves, dependencies or recurring costs.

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

The toolchain is pinned and `Cargo.lock` is committed. Linux source builds need the GTK 3 runtime libraries. Use `cargo check --locked` for a compile check and `cargo test --locked` for the approved regression tests. Run the GTK appearance and keyboard check on Linux with `xvfb-run -a env PPA_GTK_INTEGRATION=1 cargo test --locked --test gtk_keyboard`. Follow `AGENTS.md` for testing and review approvals.

After merging the release workflow, push a version tag such as `v0.1.0-alpha.1`. GitHub Actions builds the Linux AppImage and attaches it to the release. Hyphenated tags are prereleases. Re-running the workflow replaces matching assets.


## CSV backups

Use **Export CSV** to save the complete register and settings. Use **Restore CSV**
to load a backup created by the app and confirm replacement. The restored data
is saved automatically. Restore validates the entire backup before changing the
current register. The CSV includes metadata and raw inputs as well as purchase
records, so keep its header and structure intact when editing it.

Click a register header to make it the primary sort key. Earlier sort keys
remain in use for ties. Click the primary header again to reverse its direction.
The number beside an arrow shows the sort priority.
