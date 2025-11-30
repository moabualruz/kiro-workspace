//! Quality Checks Automation Module
//!
//! This module provides comprehensive quality checking for Rust code through:
//! - Formatting checks (rustfmt)
//! - Linting checks (clippy)
//! - Compilation checks (cargo check)
//! - Security audits (cargo audit)
//!
//! # Overview
//!
//! The quality checks system enforces professional code quality standards by:
//! - Running all checks in parallel for efficiency
//! - Implementing fail-fast strategy to stop on first failure
//! - Providing clear, actionable error messages
//! - Aggregating results from all checks
//! - Supporting both CLI and programmatic interfaces
//!
//! # Quick Start
//!
//! ```ignore
//! use workspace_tools::infrastructure::quality_checks::{
//!     QualityCheckOrchestrator, DefaultQualityCheckOrchestrator,
//! };
//!
//! # async fn example() -> anyhow::Result<()> {
//! let orchestrator = DefaultQualityCheckOrchestrator::new();
//! let result = orchestrator.run_all_checks().await?;
//!
//! if result.overall_status.is_success() {
//!     println!("All quality checks passed!");
//! } else {
//!     println!("Quality check failures detected");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Modules
//!
//! - [`types`] - Core data types for quality checks
//! - [`orchestrator`] - Quality check orchestration and coordination
//! - [`checks`] - Individual check implementations
//! - [`error`] - Error types for quality checks
//! - [`reporter`] - Error reporting and formatting

pub mod checks;
pub mod error;
pub mod orchestrator;
pub mod reporter;
pub mod types;

// Re-export public types
pub use error::{Error, Result};
pub use orchestrator::{DefaultQualityCheckOrchestrator, QualityCheckOrchestrator};
pub use reporter::{DefaultErrorReporter, ErrorReporter};
pub use types::{
    BuildStatus, CheckResult, CheckStatus, CheckType, QualityCheckResult, Severity, Violation,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::quality_checks::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        BuildStatus, CheckResult, CheckType, DefaultQualityCheckOrchestrator, Error, ErrorReporter,
        QualityCheckOrchestrator, Result, Severity, Violation,
    };
}
