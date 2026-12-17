# Purchase Priority Application

A small Rust application for ranking purchases and selecting items within a budget. The CLI accepts purchases or uses illustrative, in-memory examples.

## Run

Install Rust with the toolchain specified in `rust-toolchain.toml`, then run

```sh
cargo run --locked -- --budget 1000 --weights 50,30,20
```

Supply purchases by repeating `--purchase ID NAME COST NECESSITY URGENCY WANT`:

```sh
cargo run --locked -- --budget 1000 --purchase 1 "Repair" 600 5 5 1 --purchase 2 "Groceries" 180 5 4 1
```

Example output

```text
Budget: $1000.00
Selected:
  Repair — $600.00 (score 420)
    necessity: 5 × 50 = 250
    urgency: 5 × 30 = 150
    want: 1 × 20 = 20
  Groceries — $180.00 (score 390)
    necessity: 5 × 50 = 250
    urgency: 4 × 30 = 120
    want: 1 × 20 = 20
Deferred:
Remaining: $220.00
```

IDs must be unique nonnegative integers. Quote names containing spaces. Ratings must be integers from 0 to 5. With no purchases supplied, the CLI uses the examples.

Use `cargo run --locked -- --help` for options. Dollar amounts accept up to two decimal places. Weights are nonnegative integers in necessity, urgency, want order, with at least one positive weight.

## Structure

- `src/money.rs` stores nonnegative USD cents as integers and checks parsing and subtraction.
- `src/ranking.rs` holds validated ratings, configurable weights, ranking and selection.
- `src/main.rs` parses purchase arguments and displays the result.

The domain library is independent of the CLI so a future GUI or calculation module can reuse it. There are no external crates, persistence, GUI or simulations yet.

## Method

Each rating ranges from 0 to 5. The score is the sum of each rating multiplied by its weight. Defaults are 50 for necessity, 30 for urgency and 20 for want. Higher scores rank first, with lower purchase ID breaking ties. The CLI displays each rating, weight and contribution so the total can be reproduced. IDs must be unique.

Selection walks the ranked list, taking each affordable item and deferring items that do not fit. Each deferral reports the balance available when the item was considered. This greedy method is easy to explain but does not guarantee the best combination. It does not model dependencies, recurring costs, mandatory items or reserves. The example ratings and weights are starting assumptions, not validated financial advice.

## Development

The toolchain is pinned and `Cargo.lock` is committed for reproducible builds. Use `cargo check --locked` for a compile check. Follow `AGENTS.md` for testing and approval requirements.
