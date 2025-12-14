//! Testing utilities and snapshot testing infrastructure
//!
//! This module provides snapshot testing capabilities for the workspace automation tool.
//! It extends the `insta` crate with custom functionality for file system snapshots
//! and normalization of volatile data. It also provides coverage measurement and analysis.

pub mod approval_history;
pub mod coverage;
pub mod coverage_reporter;
pub mod error;
pub mod failure_detection;
pub mod fs_snapshot_optimized;
pub mod normalization;
pub mod property_test_executor;
pub mod property_tests;
pub mod snapshot_cache;
pub mod snapshot_size_reporter;
pub mod test_automation_orchestrator;
pub mod unified_result_reporter;
pub mod validation;

#[cfg(any(test, feature = "testing"))]
pub mod snapshot;

#[cfg(any(test, feature = "testing"))]
pub mod fs_snapshot;

// Re-export snapshot types

#[cfg(any(test, feature = "testing"))]
#[allow(unused_imports)]
pub use fs_snapshot::FileSystemSnapshot;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::testing::prelude::*;
/// ```
pub mod prelude {
    pub use super::coverage::{
        CoverageMeasurer, CoverageReport, CoverageResult, DefaultCoverageMeasurer, FileCoverage,
    };
    pub use super::coverage_reporter::{
        CoverageReporter, CoverageThresholds, DefaultCoverageReporter, ThresholdValidationResult,
    };
    pub use super::failure_detection::{
        DefaultFailureReporter, FailureDetectionResult, FailureReporter, TestFailure,
    };
    pub use super::property_test_executor::{
        DefaultPropertyTestExecutor, PropertyTestConfig, PropertyTestError, PropertyTestExecutor,
        PropertyTestResult, PropertyTestResults,
    };
    pub use super::test_automation_orchestrator::{
        DefaultTestAutomationOrchestrator, OrchestratorError, OrchestratorResult,
        TestAutomationConfig, TestAutomationOrchestrator,
    };
    pub use super::unified_result_reporter::{
        AggregatedTestResult, DefaultUnifiedResultReporter, UnifiedResultReporter,
    };
}
