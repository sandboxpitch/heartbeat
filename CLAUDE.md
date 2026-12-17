# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with
code in this repository.

## Verification Process

New code is only accepted once all of the following pass:

- `cargo build` runs successfully.

- Any pre-commit hooks MUST succeed.

## Conventions

- All code in this project follows the official
  [Rust Style Guide](https://doc.rust-lang.org/style-guide/). This is
  non-negotiable. No rule in this project can overwrite the official
  style-guide.

- `cargo fmt` is the only formatter allowed for this project. This is
  non-negotiable.

- All warnings produced by `cargo clippy -- -D warnings` are errors. Use
  `#[allow(...)]` as a last resort.

- Never use magic numbers. This is non-negotiable.

- Never use recursion; prefer iteration. This is non-negotiable.

- Every loop has a fixed, statically-known upper bound, except the top-level
  superloop driving the firmware's main cycle.

- No heap allocation after initialization. This is non-negotiable.

- Keep functions to one printed page (~80 lines); Split anything longer.

- Declare data at the smallest scope that satisfies its use.

- Check the return value of every non-void function, or discard it explicitly
  with `let _ = ...`.

- Imports are sorted in the following blocks: External Crates > link-only > Own
  crates. Each block is seperated by a blank line.

- Types are imported without a crate prefix. Anything else keeps the crate (e.g.
  *XYZ::* prefix.)

- Types are only prefixed to avoid collision (e.g. io::Result and fmt::Result).

- Keep the happy path unindented. Reject failures at the top with early returns.

- A function returning `bool` starts with a verb. This is non-negotiable.

- Don't comment by default. A comment records only a non-obvious *why* that
  cannot be recovered from the code.

- Every comment is as short as possible. This is non-negotiable.

- A comment never restates a name, signature, or a doc comment that exists
  elsewhere.

- In Rust impl blocks, order functions strictly as: pub const, pub async, pub,
  async, then private helpers.

- Place constructors and initialization functions (new, const fn) at the very
  top of the primary inherent impl block.

- Separate trait implementations (impl Trait for XYZ) into their own distinct
  impl blocks.

## Driver Development

- Always check first if an official driver is already implemented. Official
  either means by the manufacturer itself or an estabslished community driver.

- Register field constant live in `reg.rs`.

- Flatten submodules with `pub use <mod>::*;`; the public API is addressed via
  the driver module (`max30003::…`), not the submodule.

- Register field constants are named exactly as defined in the datasheet.

## Git Workflow

- Commit follow the
  [covention-commit](https://www.conventionalcommits.org/en/v1.0.0/)
  specification. This is non-negotiable.

- Commit messages explain the *why* and missing information which cannot be
  extracted by the commited code and comments themselves. They never explain the
  *how*. This is non-negotiable.

- Don't add AI trailers or attribution into the commit message.
