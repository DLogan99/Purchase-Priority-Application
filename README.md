# Purchase Priority Application

A small Rust application for calculating and explaining purchase priority scores.

## Download for Linux

Open [GitHub Releases](https://github.com/DLogan99/Purchase-Priority-Application/releases) and download `ppa-alpha-linux-x86_64.tar.gz` from the desired release. This build targets 64-bit x86 Linux with glibc 2.35 or newer (built on Ubuntu 22.04).

Extract the archive, then run `./ppa-alpha` from the extracted directory and open <http://127.0.0.1:3000>. No Rust installation is needed. The archive includes a short README. Releases also include `SHA256SUMS`.

Builds for pull requests and pushes to `master` are available as temporary artifacts in the [Actions tab](https://github.com/DLogan99/Purchase-Priority-Application/actions/workflows/linux-release.yml).

## Publish a release

After merging the release workflow, push a version tag such as `v0.1.0-alpha.1` to the desired commit. GitHub Actions builds the Linux archive and attaches it to the GitHub Release. Tags containing a hyphen are published as prereleases. Re-running the workflow replaces the matching assets for that tag.

## Run

Install Rust with the toolchain specified in `rust-toolchain.toml`, then run

```sh
cargo run --locked -- --as-of 2027-01-11 --purchase 1 "Boots" 5 2 10 4 no --added 1 2027-01-01 --price 1 120
```

Use `cargo run --locked -- --help` for options. Each purchase takes ID, name, necessity, want, days from the added date until needed (or `-` for no deadline), delay consequence, and adequate alternative (`yes` or `no`). Ratings range from 0 to 5. `--added` defaults to the reference date, which defaults to today in UTC. Optional `--price ID USD` records a nonnegative price. Repeat options for multiple purchases.

## Local alpha interface

Run `cargo run --locked --bin alpha` and open <http://127.0.0.1:3000>. Add, edit or remove purchases, adjust weights and the reference date, then calculate the ranking. The local added date is recorded automatically and remains fixed through edits. Enter days from that date until the item is needed, or leave the field blank for no deadline.

The server listens on the loopback interface only. Set `PPA_PORT` to use another local port. Inputs remain in the page until refresh. The alpha does not save data or select purchases against a budget.

## Structure

- `src/ranking.rs` holds validated ratings, weights and deterministic ranking.
- `src/timing.rs` validates dates and prices and calculates urgency and age penalties.
- `src/main.rs` parses purchase arguments and displays results.
- `src/bin/alpha.rs` starts the local application.
- `src/bin/alpha/transport.rs` serves the loopback HTTP interface and assets.
- `src/bin/alpha/adapter.rs` translates form submissions and ranking results.
- `web/alpha.html`, `web/alpha.css` and `web/alpha.js` contain the worksheet interface and interactions. The new purchase form is separate from the editable register. The interface calls the same Rust scoring library as the CLI.

## Method

The default weights and thresholds are provisional design assumptions. Necessity and want range from 0 to 5. Necessity runs from no practical need to essential without alternatives. Want runs from no desire to very strong personal value. The delay consequence runs from no harm to critical harm. Consequence and adequate alternatives provide context for review and do not add weighted points.

Urgency is derived from remaining days until needed. The entered duration is measured from the added date, and elapsed days reduce it to a minimum of zero. Future added dates have zero elapsed days.

| Remaining days | Urgency |
|---|---:|
| 0–1 | 5 |
| 2–3 | 4 |
| 4–7 | 3 |
| 8–14 | 2 |
| 15–30 | 1 |
| Over 30 or no deadline | 0 |

The base score is necessity × 50, urgency × 30 and want × 20 by default. Weights are configurable. Items with zero necessity, want and delay consequence are marked Skip and excluded from ranked recommendations. A positive consequence with zero necessity and want is flagged for review. Other items sort by adjusted score descending, then ID ascending.

All items use a 30-day aging horizon. The penalty is 20% of the maximum score before 25% of the horizon, 12% from 25% to under 50%, 5% from 50% to under 100%, and zero thereafter. The maximum is five times the sum of weights. Penalties round down and scores cannot fall below zero.

Price is recorded for future affordability work and does not change priority. Budget selection, opportunity cost and reserves remain outside this alpha. The following sources provide background on consumer choices and budget constraints. They do not prescribe the scoring thresholds or weights.

- [OpenStax, consumer choices](https://openstax.org/books/principles-microeconomics-3e/pages/6-key-concepts-and-summary)
- [OpenStax, choices based on a budget constraint](https://openstax.org/books/principles-macroeconomics-3e/pages/2-1-how-individuals-make-choices-based-on-their-budget-constraint)

## Development

The toolchain is pinned and `Cargo.lock` is committed for reproducible builds. Use `cargo check --locked` for a compile check. Follow `AGENTS.md` for testing and approval requirements.
