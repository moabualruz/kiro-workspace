//! BaselineManager trait and implementations
//!
//! This module defines the BaselineManager trait for managing baseline metrics.

use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    AnalysisResult, BaselineMetrics, BaselineMetadata, BaselineInfo, ComparisonResult,
};
use std::path::Path;

/// BaselineManager trait for managing baseline metrics
pub trait BaselineManager {
    /// Record baseline metrics
    fn record_baseline(
        &self,
        analysis: &AnalysisResult,
        metadata: &BaselineMetadata,
    ) -> Result<BaselineInfo>;

    /// Load baseline for comparison
    fn load_baseline(&self, baseline_id: &str) -> Result<BaselineMetrics>;

    /// List all recorded baselines
    fn list_baselines(&self) -> Result<Vec<BaselineInfo>>;

    /// Store baseline in version control
    fn store_in_version_control(&self, baseline: &BaselineMetrics, vcs_path: &Path) -> Result<()>;

    /// Compare current analysis against baseline
    fn compare_baseline(
        &self,
        current: &AnalysisResult,
        baseline: &BaselineMetrics,
    ) -> Result<ComparisonResult>;
}
