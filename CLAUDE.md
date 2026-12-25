# CLAUDE.md

## Verification

- `cargo fmt --check`, `cargo build` and `cargo test` pass in the root.
- `cargo build` passes in `firmware/`.
- `cargo clippy` passes in every crate.

## Conventions

- No magic numbers: every literal except `0` and `1` is a named constant. Host
  tests may use raw datasheet values to check the constants independently.
- No recursion.
- Every loop has a fixed, statically-known upper bound, except the firmware's
  main superloop.
- No heap allocation outside host tests: crates are
  `#![cfg_attr(not(test), no_std)]`, with no `alloc` and no global allocator.
- Declare data at the smallest scope that satisfies its use.
- Keep the happy path unindented; reject failures early with returns.
- `assert!` and its variants appear only inside `const { … }` and in host
  tests. Check a value known only at runtime by returning a `Result`.
- A function returning `bool` starts with a verb (`is_ready`, `has_data`).
- Import types bare (`use core::fmt::Write;`); call functions and constants
  through their module (`reg::read`). Prefix a type only on a name collision
  (`fmt::Result`).
- Comments and doc comments record only a non-obvious *why*, as briefly as
  possible. An item whose name and signature state its intent (`is_healthy`)
  gets none.

## Driver Development

- Before writing a driver, check for an official one (by the manufacturer or an
  established community crate). If one exists, ask before writing our own.
- A new driver is added to `members` and `default-members` in the root
  `Cargo.toml`, and its `Cargo.toml` has `[lints] workspace = true`.
- Register field constants live in `reg.rs`, named exactly as in the datasheet.
- The public API uses descriptive names, each with its datasheet name as
  `#[doc(alias = "...")]`.
- Flatten submodules with `pub use <mod>::*;` so the public API is addressed as
  `max30003::…`, not through the submodule.

## Datasheet

- The datasheet in `docs/datasheets/` is the ground truth for how a chip
  behaves. Application notes, vendor code and recalled knowledge never
  override it.
- Every claim about the chip, whether in code, comments, commit messages or
  reviews, must be stated in the datasheet. Cite the page, as in `(p. 28)`.
- A reason or an assumption with no page behind it is not a fact. If the
  datasheet is silent, say so, name the terms searched, and mark the claim
  as unverified until it is checked on the chip.
- When a reason depends on the author's intent, not on the datasheet, ask
  the author instead of inferring it.

## Git Workflow

- Commits follow
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). The
  message explains the *why* and context the code can't show, never the *how*.
