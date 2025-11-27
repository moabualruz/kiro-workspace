//! Reporter trait and implementations
//!
//! This module defines the Reporter trait for generating profiling reports.

use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    ProfilingData, AnalysisResult, ProfilingReport, ProfilingDocumentation,
    ProfilingConfig, BaselineMetrics,
};
use std::path::Path;

/// Reporter trait for generating profiling reports and visualizations
pub trait Reporter {
    /// Generate flamegraph visualization
    fn generate_flamegraph(&self, data: &ProfilingData, output_path: &Path) -> Result<()>;

    /// Generate summary report
    fn generate_summary_report(&self, analysis: &AnalysisResult) -> Result<String>;

    /// Generate detailed report
    fn generate_detailed_report(
        &self,
        analysis: &AnalysisResult,
        baseline: Option<&BaselineMetrics>,
    ) -> Result<String>;

    /// Generate profiling documentation
    fn generate_documentation(&self, config: &ProfilingConfig) -> Result<ProfilingDocumentation>;
}
