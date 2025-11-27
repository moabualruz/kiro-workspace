//! Analyzer trait and implementations
//!
//! This module defines the Analyzer trait for analyzing profiling data.

use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    ProfilingData, AnalysisResult, Bottleneck, OptimizationRecommendation,
    FunctionMetrics, BaselineMetrics, ComparisonResult,
};

/// Analyzer trait for processing profiling data
pub trait Analyzer {
    /// Analyze profiling data and extract metrics
    fn analyze(&self, data: &ProfilingData) -> Result<AnalysisResult>;

    /// Identify bottlenecks (>5% threshold)
    fn identify_bottlenecks(&self, metrics: &[FunctionMetrics]) -> Vec<Bottleneck>;

    /// Generate optimization recommendations for a bottleneck
    fn generate_recommendations(&self, bottleneck: &Bottleneck) -> Vec<OptimizationRecommendation>;

    /// Compare current analysis against baseline
    fn compare_baseline(
        &self,
        current: &AnalysisResult,
        baseline: &BaselineMetrics,
    ) -> Result<ComparisonResult>;
}
