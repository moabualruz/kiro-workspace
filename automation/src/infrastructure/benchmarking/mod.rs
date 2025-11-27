//! Benchmarking infrastructure for performance measurement and regression detection
//!
//! This module provides comprehensive benchmarking capabilities including:
//! - Baseline file format and serialization
//! - Metadata collection for reproducibility
//! - Benchmark result management
//! - Regression detection and reporting

pub mod baseline;
pub mod baseline_generator;
pub mod metadata_collection;
pub mod regression;
pub mod report;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::benchmarking::prelude::*;
/// ```
pub mod prelude {
    pub use super::baseline::{Baseline, BaselineMetadata, BenchmarkResult};
    pub use super::baseline_generator::{add_results, generate_baseline};
    pub use super::metadata_collection::{
        collect_cpu_info, collect_rust_version, collect_system_info, generate_timestamp,
        record_creator,
    };
    pub use super::regression::{
        detect_regressions, RegressionDetectionResult, RegressionReport,
    };
    pub use super::report::{
        format_console_report, format_timing, generate_report, FormattedReport,
        RegressionReportOutput, ReportSummary,
    };
}
