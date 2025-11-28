//! Individual quality check implementations
//!
//! This module contains implementations for each type of quality check:
//! - Formatting check (rustfmt)
//! - Linting check (clippy)
//! - Compilation check (cargo check)
//! - Security audit (cargo audit)

pub mod compilation;
pub mod formatting;
pub mod linting;
pub mod security;

// Re-export check types
pub use compilation::CompilationCheck;
pub use formatting::FormattingCheck;
pub use linting::LintingCheck;
pub use security::SecurityAudit;
