# Purchase Priority Application

Purchase Priority is a local Rust desktop app for recording purchases, comparing their priority, and optionally allocating a budget.

## Linux desktop app

Download `PPA-linux-x86_64.AppImage` and `SHA256SUMS` of the newest version from the [GitHub Releases page](https://github.com/DLogan99/Purchase-Priority-Application/releases).

In the download folder, check the file and run it:

```sh
sha256sum -c SHA256SUMS
chmod +x PPA-linux-x86_64.AppImage
./PPA-linux-x86_64.AppImage
```

The app opens a native window and works offline after download. It needs no browser, local web server, or Rust installation. The packaged build runs on x86-64 Ubuntu 22.04 and newer, and on Linux systems of a similar age, with Wayland or X11. If FUSE is unavailable, run `./PPA-linux-x86_64.AppImage --appimage-extract-and-run`.

To add an application-menu and taskbar entry, open **Settings** and choose **Install desktop icon**. This installs a user-level desktop entry and icon. If you move the AppImage, run it from its new location and install the icon again. To remove the integration, delete `io.github.dlogan99.PurchasePriority.desktop` from `applications` and `io.github.dlogan99.PurchasePriority.svg` from `icons/hicolor/scalable/apps` under `$XDG_DATA_HOME`, or under `$HOME/.local/share` when `XDG_DATA_HOME` is not set to an absolute path.

### If the window stays blank or garbled

The app draws with OpenGL. If that fails at start-up, it tries a software renderer, and then X11 if the session is Wayland. It cannot notice a window that opens but stays blank. Start it with the software renderer in that case:

```sh
SLINT_BACKEND=winit-software ./PPA-linux-x86_64.AppImage
```

Each start writes one line to standard error, which helps in a bug report. Desktops usually keep it in the journal (`journalctl --user`):

```text
ppa-desktop 0.1.0: session wayland, window system wayland, renderer winit-femtovg
```

`winit-femtovg` is the OpenGL renderer.

## Working with purchases

Choose **Add** or press **Ctrl+N** to enter a purchase. Select an item and choose **Edit** or press **Ctrl+E** to change it. **Remove** deletes the selected item after confirmation. **Menu** (F10) has every action.

| Key | Action |
| --- | --- |
| Arrows, Page Up/Down, Home, End | Select a purchase |
| Tab, Shift+Tab | Move between controls |
| Letters and digits | Jump to a purchase by the start of its name |
| Ctrl+F or / | Search names and product links |
| Ctrl+N, Ctrl+E | Add a purchase, edit the selected one |
| F10 | Menu with every action |
| 0–5 or arrows | Set the focused rating |
| Ctrl+S | Save the form, or try a failed save again |
| Esc | Cancel or close, or end a search |
| Ctrl+R | Reload the file |
| F1 | About |

A search lists the best matches first: **Exact** words, then names and links that **contain** the text, then **Close** names with one letter wrong. Every word must match, in any order. Choose a count, or press **Alt+1**, **2** or **3**, to see only that level. **Enter** moves to the results, and **Esc** lists every item again. Searching changes nothing in the register or the budget.

The app has two styles, **Reactor** and **Art Deco**, each with its own color schemes. Settings include the style, color scheme, optional USD budget, score weights, and reference date. The reference date follows the local date by default. You can set a fixed date for comparison.

Changes to purchases and settings save automatically. On launch, the app opens the saved register, or an empty one if there is none. If a save fails, the app reports the failure and keeps the changes in memory. Choose **Save** or press **Ctrl+S** to retry. Restoring a CSV backup validates it first, asks before replacing the current register, then saves the restored data automatically.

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

With a budget set, allocation follows ranking order and only considers **Buy now** items. Items that fit are selected. Items without a price, items that exceed the available balance, and lower-priority **Wait** items are deferred. Each item shows its budget decision and any shortfall. **Avoid** items are skipped and **Review** items remain flagged. This simple greedy allocation can miss a better combination and does not model reserves, dependencies, or recurring costs. Without a budget, the recommendation does not depend on affordability.

Weights, thresholds, and recommendation rules are provisional design assumptions. Background reading includes [HM Treasury MCDA guidance](https://www.gov.uk/government/publications/green-book-supplementary-guidance-multi-criteria-decision-analysis/use-of-multi-criteria-decision-analysis-in-options-appraisal-of-economic-cases), the [UK multi-criteria analysis manual](https://assets.publishing.service.gov.uk/media/5a790545e5274a2acd18b975/1132618.pdf), [OpenStax consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary), and [OpenStax budget constraints](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint). These sources do not establish the app's numerical weights or bands.

## Backups and saved data

Use **Export CSV** to save the register, settings, and purchase inputs. The CSV includes metadata and a defined header row. Keep both intact. CSV fields are quoted and protected against spreadsheet formula execution.

Use **Restore CSV** to choose a backup and confirm replacement. The app checks the complete file before changing the register. The restored register is saved automatically. Restore accepts the app's CSV backup format, not arbitrary spreadsheets.

Both use the file chooser of the desktop through its portal (`xdg-desktop-portal`), or `zenity` if there is none.

Local snapshots use format **V8**. The app accepts V1–V7 and migrates older data when it is saved in the current format:

- V1 stored scalar ratings and no reference date. Its date is set to today in UTC when loaded.
- V2 added a reference date. V1–V3 scalar ratings load into the **Other** necessity and want categories.
- V3 added revision tracking and the follow-today setting.
- V4 added category ratings.
- V5 added appearance style and color scheme. A register saved with Modern or Minimal, which this version does not have, opens in Reactor and keeps its saved style until you choose another. Older builds cannot open a register or CSV saved with an Art Deco style; switch to another style and let it save first.
- V6 added product URLs.
- V7 added owned-item impact and unit-price comparison data.
- V8 added the price comparison rating.

Snapshots are validated before use and written through a temporary file and rename. Each save checks the file revision under a lock. If another running session saved first, a stale save is rejected. Preserve unsaved changes before reloading the latest register. A corrupt or unsupported snapshot is never changed. If the app cannot start because the file is damaged, move it to another folder, start the app and use **Restore CSV**. If a newer version saved it, update the app. If your account may not open it, correct the permissions of the file and its folder. A save that was cut short, such as by a crash, may leave a lock file (`.state.ppa.lock`) beside the snapshot. The next save removes it if the app that left it is gone. If that is not certain, and always in version 0.1.0-beta.3 and older, saving stays blocked: close every app instance, then remove the lock file yourself. A cut-off save may also leave a `.state.ppa.*.tmp` file; a later save removes it once it is a day old. Save a shared register from one computer at a time, because the lock check only knows the apps on its own computer.

## Sorting

Choose a value beside the register, or in **Menu → Sort**, to make it the primary sort key. Existing sort keys remain as lower-priority tie-breakers. Choose the primary key again to reverse its direction. Choosing an existing secondary key promotes it to primary while retaining its direction. Only the primary key shows an arrow, for ascending or descending order. **Undo sort**, in the Sort window and beside the sort controls, goes back one choice at a time until the list is in ranking order again. The sort and its history are not saved. Sorting changes the displayed order only; budget allocation remains in ranking order.

The values are **ID**, **Item**, **Recommendation**, **Added**, **Cost**, **Needed**, **Necessity**, **Urgency**, **Want**, **Score**, and **Budget**. Empty values sort consistently with the selected direction.

## Run from source

Install the Rust toolchain pinned in `rust-toolchain.toml` and the fontconfig development package (`libfontconfig-dev` on Ubuntu), then run:

```sh
cargo run --locked --package ppa-desktop
cargo run --locked --bin purchase-priority -- --help
cargo run --locked --bin purchase-priority -- --as-of 2027-01-11 --budget 150 --purchase 1 "Boots" 5 2 10 4 no --added 1 2027-01-01 --price 1 120 --lead 1 3
```

The CLI accepts repeated `--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no` arguments. Use `--added ID YYYY-MM-DD`, `--price ID USD`, and `--lead ID DAYS` for per-item values. Added dates default to the reference date, which defaults to today in UTC. Use `--weights NECESSITY,URGENCY,WANT` to change weights. The CLI calculates from its arguments and does not save the worksheet.

## Project structure and development

- `src/ranking.rs` calculates scores, recommendations, and ranking.
- `src/timing.rs` handles dates, lead days, and USD amounts.
- `src/budget.rs` allocates an optional budget.
- `src/storage.rs` validates and saves V8 snapshots and exports/restores CSV backups.
- `src/session.rs` holds the open register and every change to it.
- `src/main.rs` provides the CLI.
- `desktop/` is the desktop app, built with [Slint](https://slint.dev): `desktop/src/` connects the library to the window, and `desktop/ui/` has the shared dialogs and one folder per style.
- `packaging/` contains Linux desktop integration assets and the AppImage packaging script.

The pinned toolchain and `Cargo.lock` support reproducible builds. The library in `src/` has no dependencies. Use `cargo check --locked --workspace` for a compile check and `cargo test --locked --workspace` for approved regression tests. The Linux workflow runs the tests, builds the x86-64 AppImage on Ubuntu 22.04, and checks its start-up and screens. Tagged builds publish a release.

## License

Purchase Priority is under the [MIT License](LICENSE). The notices of everything built into the app are in the AppImage and, as `THIRD-PARTY-NOTICES.html`, beside it in each release since v0.1.0-beta.4. Slint is used under its royalty-free license 2.0, which asks for its credit on the About screen. The fonts in `desktop/fonts/` are under the SIL Open Font License 1.1.
