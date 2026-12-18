# Purchase Priority Application

A small Rust application for calculating and explaining purchase priority scores.

## Run

Install Rust with the toolchain specified in `rust-toolchain.toml`, then run

```sh
cargo run --locked -- --weights 50,30,20
```

Use `cargo run --locked -- --help` for options. Weights are nonnegative integers in necessity, urgency, want order, with at least one positive weight.

## Structure

- `src/ranking.rs` holds validated ratings, configurable weights and deterministic ranking.
- `src/main.rs` displays the example results.

Supply purchases with repeated `--purchase ID NAME NECESSITY URGENCY WANT` arguments.

```sh
cargo run --locked -- --purchase 1 A 5 5 3 --purchase 2 B 5 4 1 --purchase 3 C 4 3 2 --purchase 4 D 2 2 1
```

The default scores are 460, 390, 330 and 180 respectively. Quote names containing spaces. Without purchase arguments the CLI uses illustrative examples.

The domain library is independent of the CLI. There are no external crates, persistence, GUI or simulations.

## Method

Each rating ranges from 0 to 5. The score is the sum of each rating multiplied by its weight. Defaults are 50 for necessity, 30 for urgency and 20 for want. Higher scores rank first, with lower purchase ID breaking ties. The CLI displays each rating, weight and contribution so the total can be reproduced. IDs must be unique. The weights are provisional.

Budget selection is outside the current MVP scope.

## Development

The toolchain is pinned and `Cargo.lock` is committed for reproducible builds. Use `cargo check --locked` for a compile check. Follow `AGENTS.md` for testing and approval requirements.
