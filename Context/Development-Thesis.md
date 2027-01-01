# PPA development thesis

Build the Purchase Priority Application in Rust. Favor simple, readable code and keep the dependency tree as small as practical.

## Dependencies

- The library in `src/` has no dependencies, and CI checks that. Only the desktop app in `desktop/` uses crates, mainly Slint.
- Start with the Rust standard library and a single crate where practical.
- Add a dependency when implementing and maintaining the equivalent ourselves would introduce disproportionate risk or effort. Security-sensitive and complex standards-based features are strong candidates.
- Before adding a crate, check its maintenance, license, transitive dependencies, and whether existing code already meets the need. Explain the choice in review.

## Code

- Keep purchase ranking logic separate from the interface and storage so it can be understood and tested independently.
- Prefer clear types and straightforward functions. Introduce abstractions when they solve a demonstrated problem.
- Handle expected failures with `Result` and useful context. Avoid panics for routine user input or recoverable errors.

## Builds and testing

- Pin the Rust toolchain for reproducible builds. Commit `Cargo.lock` for the application and use locked builds in CI.
- Developers test their own work under the project’s approval rules. New tests require human approval, repeated tests require the testing manager’s approval, and other QA requires senior developer or project manager approval.
