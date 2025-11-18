//! Build system module for the Workspace Automation Tool.
//!
//! This module provides comprehensive build quality management including:
//! - Zero-warning policy enforcement
//! - Build performance monitoring
//! - Reproducible build verification
//! - Quality metrics collection and reporting
//!
//! # Overview
//!
//! The build system enforces professional code quality standards by:
//! - Denying all warnings from `cargo build` and `cargo clippy`
//! - Tracking build times and enforcing performance thresholds
//! - Collecting detailed metrics about warnings, errors, and dependencies
//! - Generating comprehensive reports in JSON and HTML formats
//! - Verifying build reproducibility across environments
//!
//! # Quick Start
//!
//! ```no_run
//! use automation::build::{BuildConfig, BuildExecutor, LintConfig};
//!
//! # async fn example() -> anyhow::Result<()> {
//! // Create configuration
//! let config = BuildConfig::for_development();
//! let lint_config = LintConfig::load()?;
//!
//! // Execute build with monitoring
//! let mut executor = BuildExecutor::new(config, lint_config);
//! let result = executor.build().await?;
//!
//! // Check results
//! if result.success && result.warnings.is_empty() {
//!     println!("Build passed with zero warnings!");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Modules
//!
//! - [`executor`] - Build execution with monitoring and metrics collection
//! - [`metrics`] - Build quality metrics data structures
//! - [`report`] - Report generation in JSON and HTML formats
//! - [`reproducible`] - Reproducible build verification
//! - [`storage`] - Metrics persistence and retrieval
//!
//! # Examples
//!
//! ## Execute Build with Report Generation
//!
//! ```no_run
//! use automation::build::{BuildConfig, BuildExecutor, LintConfig, ReportGenerator, JsonFileStorage, MetricsStorage};
//! use std::path::Path;
//!
//! # async fn example() -> anyhow::Result<()> {
//! let config = BuildConfig::for_ci();
//! let lint_config = LintConfig::default_strict();
//! let mut executor = BuildExecutor::new(config, lint_config);
//!
//! // Execute build
//! let result = executor.build().await?;
//!
//! // Generate report
//! let metrics = executor.finalize_metrics();
//! let generator = ReportGenerator::new(metrics.clone());
//! generator.generate_json(Path::new("build-report.json"))?;
//! generator.print_summary();
//!
//! // Store metrics
//! let storage = JsonFileStorage::new("logs")?;
//! storage.save(&metrics)?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Verify Build Reproducibility
//!
//! ```no_run
//! use automation::build::ReproducibleBuild;
//!
//! # async fn example() -> anyhow::Result<()> {
//! let reproducible = ReproducibleBuild::new()?;
//!
//! // Verify prerequisites
//! reproducible.verify_lock_file()?;
//! reproducible.verify_toolchain_pinned()?;
//!
//! // Verify reproducibility
//! let report = reproducible.verify_reproducibility().await?;
//!
//! if report.reproducible {
//!     println!("Build is reproducible!");
//! } else {
//!     println!("Build is NOT reproducible:");
//!     println!("  First hash:  {}", report.hash1);
//!     println!("  Second hash: {}", report.hash2);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Configuration
//!
//! The build system is configured through:
//! - `rust-toolchain.toml` - Pins Rust version for reproducibility
//! - `Cargo.toml` - Workspace-level lint configuration
//! - `clippy.toml` - Clippy-specific settings
//! - `.cargo/config.toml` - Build optimization settings
//!
//! # Error Handling
//!
//! All functions return `Result<T, anyhow::Error>` for comprehensive error handling.
//! Errors include context about what operation failed and why.

// Build system modules
pub mod executor;
pub mod metrics;
pub mod report;
pub mod reproducible;
pub mod storage;

pub use executor::{
    BuildConfig, BuildExecutor, BuildProfile, BuildResult, Error, LintConfig, OptLevel, Warning,
    WarningCategory,
};
pub use metrics::{
    BuildMetrics, DependencyMetrics, DuplicateDependency, ErrorMetrics, MetricsCollector,
    WarningMetrics,
};
pub use report::ReportGenerator;
pub use reproducible::{ReproducibleBuild, ReproducibilityReport};
pub use storage::{JsonFileStorage, MetricsStorage};
