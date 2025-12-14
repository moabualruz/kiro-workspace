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
//! ```ignore
//! use workspace_tools::build::{BuildConfig, BuildExecutor, LintConfig};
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
//! ```ignore
//! use workspace_tools::build::{BuildConfig, BuildExecutor, LintConfig, ReportGenerator, JsonFileStorage, MetricsStorage};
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
//! ```ignore
//! use workspace_tools::build::ReproducibleBuild;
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
pub mod artifact_manager;
pub mod binary_verifier;
pub mod config_loader;
pub mod config_verification;
pub mod coordinator;
pub mod cross_platform;
pub mod environment_config;
pub mod executor;
pub mod metrics;
pub mod report;
pub mod reproducible;
pub mod storage;
pub mod toolchain;
pub mod toolchain_status;
pub mod verification_report;

// Re-export artifact manager types
pub use artifact_manager::{
    ArtifactError, ArtifactManager, ArtifactMetadata, DefaultArtifactManager,
};

// Re-export binary verifier types
pub use binary_verifier::{
    BinaryVerificationError, BinaryVerificationResult, BinaryVerifier, DefaultBinaryVerifier,
};

// Re-export config loader types
pub use config_loader::{
    BuildConfigFile, BuildConfigLoader, ConfigError, FileConfigLoader, MemoryConfigLoader,
    ValidationError,
};

// Re-export coordinator types
pub use coordinator::{
    BuildError, BuildResult, BuildStatus, BuildToolchainStatus, CrossCompilationCoordinator,
    DefaultCrossCompilationCoordinator,
};

// Re-export cross-platform types
pub use cross_platform::{Architecture, BuildTarget, OperatingSystem};

// Re-export environment configuration types
pub use environment_config::{
    BuildEnvironment, BuildEnvironmentConfigurator, DefaultBuildEnvironmentConfigurator,
    EnvironmentConfigError, LinkerSettings,
};

// Re-export configuration verification types
pub use config_verification::{
    CargoConfigurationVerifier, ConfigurationVerifier, VerificationError, VerificationResult,
};

// Re-export toolchain types
pub use toolchain::{
    RustupToolchainChecker, ToolchainChecker, ToolchainError, ToolchainInfo, ToolchainStatus,
};

// Re-export toolchain status types
pub use toolchain_status::{
    DefaultToolchainStatusReporter, ToolchainStatusReport, ToolchainStatusReporter,
};

// Re-export verification report types
pub use verification_report::{
    DefaultVerificationReportGenerator, VerificationReport, VerificationReportError,
    VerificationReportGenerator, VerificationSummary,
};

// Re-export executor types
pub use executor::{BuildConfig, BuildExecutor, LintConfig};

// Re-export metrics types
pub use metrics::{BuildMetrics, MetricsCollector};

// Re-export report types
pub use report::ReportGenerator;

// Re-export reproducible types
pub use reproducible::ReproducibleBuild;

// Re-export storage types
pub use storage::{JsonFileStorage, MetricsStorage};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::build::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
