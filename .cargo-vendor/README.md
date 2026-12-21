# Vendored crates

`.cargo-vendor/` exists for exactly one reason and nothing else should be
added here.

## half

- **Why**: `lancedb` (transitive) pins `half 2.7.1`; the crates.io
  release doesn't satisfy one of its feature combinations in this
  workspace, so `[patch.crates-io] half = { path = ".cargo-vendor/half" }`
  resolves it.
- **Version**: 2.7.1 (see `half/Cargo.toml`).
- **Workspace member**: yes, inadvertently-but-load-bearingly: cargo treats
  an in-tree `[patch.crates-io]` path as a workspace member, which is why
  the Benchmark job must `--exclude half` (its own criterion benches +
  plotters 0.3.7 panicked on NaN ranges; PR #136, issue #113).
- **When it can go**: when lancedb (or whatever pulls half) moves past
  the feature conflict. Delete the dir AND the `[patch.crates-io]` entry
  in the root Cargo.toml together, then refresh `Cargo.lock`.

## Rules

- Never vendor a crate for convenience - only for a patch that cannot
  express itself otherwise.
- Never edit vendored source (the patch exists to pin, not fork).
- Any change here is a workspace-wide change: update this file in the
  same commit.
