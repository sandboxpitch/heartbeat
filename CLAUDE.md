# CLAUDE.md

## Verification

- `cargo fmt --check`, `cargo build` and `cargo test` pass in the root.
- `cargo build` passes in `firmware/`.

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
- A function returning `bool` starts with a verb (`is_ready`, `has_data`).
- Import types bare (`use core::fmt::Write;`); call functions and constants
  through their module (`reg::read`). Prefix a type only on a name collision
  (`fmt::Result`).
- Comments and doc comments record only a non-obvious *why*, as briefly as
  possible. An item whose name and signature state its intent (`is_healthy`)
  gets none.
- Order impl items: constructors, then `pub const fn`, `pub async fn`,
  `pub fn`, private `async fn`, private `fn`.

## Driver Development

- Before writing a driver, check for an official one (by the manufacturer or an
  established community crate). If one exists, ask before writing our own.
- A new driver is added to `members` and `default-members` in the root
  `Cargo.toml`, and its `lib.rs` starts with `#![forbid(unsafe_code)]`.
- `unsafe` lives only in the firmware, each use under
  `#[expect(unsafe_code, reason = "...")]`.
- Register field constants live in `reg.rs`, named exactly as in the datasheet.
- Flatten submodules with `pub use <mod>::*;` so the public API is addressed as
  `max30003::…`, not through the submodule.

## Git Workflow

- Commits follow
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). The
  message explains the *why* and context the code can't show, never the *how*.
