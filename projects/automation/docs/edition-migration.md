# Rust Edition Migration

This crate builds with the Rust 2021 edition (`edition = "2021"` in `Cargo.toml`). This page
records how an edition migration is done and verified, so the next one follows the same steps.

## Procedure

1. Start from a clean tree on a fresh branch.
2. Run `cargo fix --edition --all-targets --all-features --locked` to apply the automatic
   migration lints, then review the diff; do not commit machine edits unread.
3. Change `edition` in `Cargo.toml` to the new edition.
4. Run the full gate from `projects/automation`: `cargo fmt --all -- --check`,
   `cargo clippy --all-targets --all-features --locked -- -D warnings`,
   `cargo test --all-features --locked`, `cargo doc --no-deps --all-features --locked`.
5. Fix every warning at its root; a migration lint is never silenced to get green.

## What the tests prove

`tests/rust_edition_update_property_tests.rs` checks that the manifest declares a supported
edition, that `cargo build --all`, `cargo check --all`, and `cargo test --all` succeed, that the
dependency tree resolves under that edition, and that this migration documentation exists.
