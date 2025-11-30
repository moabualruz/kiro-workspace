//! # Profiling Module
//!
//! This module provides performance profiling capabilities for analyzing execution paths,
//! identifying bottlenecks, and tracking performance improvements over time.
//!
//! ## Overview
//!
//! The profiling module enables performance engineers to:
//! - Collect profiling data during workflow execution
//! - Analyze execution paths to identify bottlenecks
//! - Generate flamegraph visualizations
//! - Track baseline metrics and detect regressions
//! - Generate optimization recommendations
//!
//! ## Components
//!
//! - `error` - Error types for profiling operations
//! - `models` - Data structures for profiling data
//! - `profiler` - Profiler trait and interfaces
//! - `analyzer` - Analyzer trait for bottleneck identification
//! - `reporter` - Reporter trait for report generation
//! - `baseline` - BaselineManager trait for baseline tracking
//! - `pipeline` - End-to-end profiling pipeline orchestrator
//!
//! ## Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::profiling::{Profiler, ProfilingConfig};
//!
//! let config = ProfilingConfig::default();
//! let profiler = create_profiler(&config)?;
//!
//! // Validate tools are available
//! let validation = profiler.validate_tools()?;
//! assert!(validation.flamegraph_available);
//! assert!(validation.perf_available);
//!
//! // Profile a workflow
//! let mut session = profiler.start_profiling("workflow-1")?;
//! // ... execute workflow ...
//! let data = profiler.stop_profiling(&session.id)?;
//! ```

pub mod analyzer;
pub mod analyzer_impl;
pub mod baseline;
pub mod baseline_impl;
pub mod error;
pub mod models;
pub mod perf_integration;
pub mod performance_measurement;
pub mod performance_metrics;
pub mod performance_validator;
pub mod pipeline;
pub mod profiler;
pub mod profiler_impl;
pub mod reporter;
pub mod reporter_impl;
pub mod startup_profiler;

#[cfg(test)]
pub mod tests;

// Re-export commonly used types
pub use analyzer::Analyzer;
pub use baseline::BaselineManager;
pub use error::{ProfilingError, Result};
pub use models::{
    AnalysisResult, BaselineInfo, BaselineMetadata, BaselineMetrics, Bottleneck, ComparisonResult,
    FunctionImprovement, FunctionMetrics, FunctionRegression, OperationMetrics,
    OptimizationRecommendation, OptimizationStrategy, ProfilingConfig, ProfilingData,
    ProfilingDocumentation, ProfilingReport, ProfilingSession, SystemConfig, ToolValidation,
    WorkloadParams,
};
pub use performance_measurement::{
    BaselineMetrics as PerfBaselineMetrics, PerformanceMeasurement,
    PerformanceReport as PerfReport, ValidationSummary,
};
pub use performance_metrics::{
    ConfigMetrics, IOStats, OperationMetric, PerformanceMetrics, PerformanceReport,
    ValidationResult,
};
pub use performance_validator::{PerformanceValidator, ValidationReport};
pub use pipeline::ProfilingPipeline;
pub use profiler::Profiler;
pub use reporter::Reporter;
pub use startup_profiler::{
    Bottleneck as StartupBottleneck, PhaseMetric, StartupProfiler, StartupReport,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::profiling::prelude::*;
/// ```
pub mod prelude {
    pub use super::analyzer::Analyzer;
    pub use super::baseline::BaselineManager;
    pub use super::error::{ProfilingError, Result};
    pub use super::models::*;
    pub use super::performance_measurement::{
        BaselineMetrics as PerfBaselineMetrics, PerformanceMeasurement,
        PerformanceReport as PerfReport, ValidationSummary,
    };
    pub use super::performance_metrics::{
        ConfigMetrics, IOStats, OperationMetric, PerformanceMetrics, PerformanceReport,
        ValidationResult,
    };
    pub use super::performance_validator::{PerformanceValidator, ValidationReport};
    pub use super::pipeline::ProfilingPipeline;
    pub use super::profiler::Profiler;
    pub use super::reporter::Reporter;
    pub use super::startup_profiler::{PhaseMetric, StartupProfiler, StartupReport};
}
