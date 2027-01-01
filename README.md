# Purchase Priority Application

Purchase Priority is a local Rust desktop app for recording purchases, comparing their priority, and optionally allocating a budget.

## Linux desktop app

Download `PPA-linux-x86_64.AppImage` and `SHA256SUMS` from [v0.1.0-beta.3](https://github.com/DLogan99/Purchase-Priority-Application/releases/tag/v0.1.0-beta.3), the current prerelease. All versions are on the [GitHub Releases page](https://github.com/DLogan99/Purchase-Priority-Application/releases).

In the download folder, check the file and run it:

```sh
sha256sum -c SHA256SUMS
chmod +x PPA-linux-x86_64.AppImage
./PPA-linux-x86_64.AppImage
```

The app opens a native window and works offline after download. It needs no browser, local web server, or Rust installation. The packaged build targets Ubuntu 22.04-compatible x86-64 systems and an X11 or XWayland desktop. If FUSE is unavailable, run `./PPA-linux-x86_64.AppImage --appimage-extract-and-run`.

To add an application-menu and taskbar entry, open **Settings → Appearance → Install desktop icon**. This installs a user-level desktop entry and icon. If you move the AppImage, run it from its new location and install the icon again. To remove the integration, delete `io.github.dlogan99.PurchasePriority.desktop` from `applications` and `io.github.dlogan99.PurchasePriority.svg` from `icons/hicolor/scalable/apps` under `$XDG_DATA_HOME`, or under `$HOME/.local/share` when `XDG_DATA_HOME` is not set to an absolute path.

## Working with purchases

Choose **Add** or press **Ctrl+N** to enter a purchase. Select a row and choose **Edit** or press **Ctrl+E** to change it. **Remove** deletes the selected item after confirmation.

Settings include the layout, color scheme (Art Deco layouts have their own), optional USD budget, score weights, and reference date. The reference date follows the local date by default. You can set a fixed date for comparison.

Changes to purchases and settings save automatically. On launch, the app restores the saved register. If a save fails, the app reports the failure and keeps the changes in memory. Choose **Save** or press **Ctrl+S** to retry. Restoring a CSV backup validates it first, asks before replacing the current register, then saves the restored data automatically.

The default snapshot path is `$XDG_DATA_HOME/ppa/state.ppa` when `XDG_DATA_HOME` is absolute. Otherwise it is `$HOME/.local/share/ppa/state.ppa`. Set `PPA_DATA_FILE` to override the path.

## Ratings and scoring

Necessity and want each have six categories. The app uses the highest rating within each dimension so overlapping categories do not add twice.

Necessity categories are **Basic needs**, **Health / safety**, **Essential transport**, **Work / education**, **Household / care**, and **Other**. Rate the disruption from going without the minimum adequate purchase after using adequate alternatives, over the next 30 days.

Want categories are **Hobby / enjoyment**, **Convenience**, **Comfort**, **Learning**, **Social**, and **Other**. Rate the personal benefit. Both dimensions use a 0–5 scale with category-specific descriptions in the purchase editor and Score details.

Urgency uses the entered **days until needed**, adjusted for how long the purchase has already been in the register and any **lead days**.

| Days until action | Urgency |
|---|---:|
| 0 | 5 |
| 1–2 | 4 |
| 3–7 | 3 |
| 8–30 | 2 |
| 31–90 | 1 |
| Over 90 or no deadline | 0 |

The default score is `necessity × 50 + urgency × 30 + want × 20`. Weights can be changed in Settings. Score details show the category ratings, weighted contributions, and total.

The optional **delay consequence** and **adequate alternative** fields provide additional context. If necessity, want, and delay consequence are all zero, the item is marked **Skip**. If necessity and want are zero but delay consequence is positive, the item is marked **Review**. Ties in ranking order use the oldest added date, then the lower ID.

Recommendations are provisional guidance:

- **Buy now** when necessity is 4–5, or necessity is at least 2 and urgency is 4–5.
- **Wait** when an item has some benefit but does not meet the Buy now rule.
- **Avoid** when necessity, want, and delay consequence are all zero.
- **Review** when necessity and want are zero but delay consequence is positive.

An optional **price comparison rating** is displayed in Score details and does not affect the score or budget. Ratings run from **1 — Much more expensive**, through **3 — Similar price**, to **5 — Much less expensive**. Optional owned-item impact and product links provide context.

With a budget set, allocation follows ranking order and only considers **Buy now** items. Items that fit are selected. Items without a price, items that exceed the available balance, and lower-priority **Wait** items are deferred. The Budget column shows the decision, available balance, and any shortfall. **Avoid** items are skipped and **Review** items remain flagged. This simple greedy allocation can miss a better combination and does not model reserves, dependencies, or recurring costs. Without a budget, the recommendation does not depend on affordability.

Weights, thresholds, and recommendation rules are provisional design assumptions. Background reading includes [HM Treasury MCDA guidance](https://www.gov.uk/government/publications/green-book-supplementary-guidance-multi-criteria-decision-analysis/use-of-multi-criteria-decision-analysis-in-options-appraisal-of-economic-cases), the [UK multi-criteria analysis manual](https://assets.publishing.service.gov.uk/media/5a790545e5274a2acd18b975/1132618.pdf), [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary), and [OpenStax budget constraints](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint). These sources do not establish the app's numerical weights or bands.

## Backups and saved data

Use **Export CSV** to save the register, settings, and purchase inputs. The CSV includes metadata and a defined header row. Keep both intact. CSV fields are quoted and protected against spreadsheet formula execution.

Use **Restore CSV** to choose a backup and confirm replacement. The app checks the complete file before changing the register. The restored register is saved automatically. Restore accepts the app's CSV backup format, not arbitrary spreadsheets.

Local snapshots use format **V8**. The app accepts V1–V7 and migrates older data when it is saved in the current format:

- V1 stored scalar ratings and no reference date. Its date is set to today in UTC when loaded.
- V2 added a reference date. V1–V3 scalar ratings load into the **Other** necessity and want categories.
- V3 added revision tracking and the follow-today setting.
- V4 added category ratings.
- V5 added appearance style and color scheme. Older builds cannot open a register or CSV saved with an Art Deco style; switch to another style and let it save first.
- V6 added product URLs.
- V7 added owned-item impact and unit-price comparison data.
- V8 added the price comparison rating.

Snapshots are validated before use and written through a temporary file and rename. Each save checks the file revision under a lock. If another running session saved first, a stale save is rejected. Preserve unsaved changes before reloading the latest register. A corrupt or unsupported snapshot is preserved and saving is blocked. A save that was cut short, such as by a crash, may leave a lock file (`.state.ppa.lock`) beside the snapshot. The next save removes it if the app that left it is gone. If that is not certain, and always in version 0.1.0-beta.3 and older, saving stays blocked: close every app instance, then remove the lock file yourself. Save a shared register from one computer at a time, because the lock check only knows the apps on its own computer.

## Sorting

Click a column header to make it the primary sort key. Existing sort keys remain as lower-priority tie-breakers. Click the primary header again to reverse its direction. Clicking an existing secondary key promotes it to primary while retaining its direction. Only the primary key shows an arrow, for ascending or descending order. **Undo sort**, in the Sort window and beside the sort controls, goes back one choice at a time until the list is in ranking order again. The sort and its history are not saved. Sorting changes the displayed rows only; budget allocation remains in ranking order.

The columns are **ID**, **Item**, **Recommendation**, **Added**, **Cost**, **Needed**, **N**, **U**, **W**, **Score**, and **Budget**. Empty values sort consistently with the selected direction.

## Run from source

Install the Rust toolchain pinned in `rust-toolchain.toml`, then run:

```sh
cargo run --locked --bin ppa-desktop
cargo run --locked --bin purchase-priority -- --help
cargo run --locked --bin purchase-priority -- --as-of 2027-01-11 --budget 150 --purchase 1 "Boots" 5 2 10 4 no --added 1 2027-01-01 --price 1 120 --lead 1 3
```

The CLI accepts repeated `--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no` arguments. Use `--added ID YYYY-MM-DD`, `--price ID USD`, and `--lead ID DAYS` for per-item values. Added dates default to the reference date, which defaults to today in UTC. Use `--weights NECESSITY,URGENCY,WANT` to change weights. The CLI calculates from its arguments and does not save the worksheet.

## Project structure and development

- `src/ranking.rs` calculates scores, recommendations, and ranking.
- `src/timing.rs` handles dates, lead days, and USD amounts.
- `src/budget.rs` allocates an optional budget.
- `src/storage.rs` validates and saves V8 snapshots and exports/restores CSV backups.
- `src/main.rs` provides the CLI.
- `src/bin/ppa-desktop.rs` starts the native desktop application.
- `src/desktop/` contains the desktop interface and GTK bindings.
- `packaging/` contains Linux desktop integration assets and the AppImage packaging script.

The pinned toolchain and `Cargo.lock` support reproducible builds. Source builds on Linux need GTK 3 libraries. Use `cargo check --locked` for a compile check and `cargo test --locked` for approved regression tests. The Linux workflow builds the x86-64 AppImage on Ubuntu 22.04-compatible infrastructure. Tagged builds publish a release.
