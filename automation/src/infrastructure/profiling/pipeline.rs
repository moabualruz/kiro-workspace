//! Profiling pipeline orchestrator
//!
//! This module provides the ProfilingPipeline for end-to-end profiling workflows.
//! The pipeline coordinates all profiling components (Profiler, Analyzer, Reporter, BaselineManager)
//! to provide a complete profiling workflow.
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::profiling::{ProfilingPipeline, ProfilingConfig};
//! use std::path::PathBuf;
//!
//! let config = ProfilingConfig::default();
//! let pipeline = ProfilingPipeline::new(config);
//!
//! // Validate tools are available
//! let validation = pipeline.validate_tools()?;
//! assert!(validation.flamegraph_available);
//! assert!(validation.perf_available);
//! ```

use crate::infrastructure::profiling::error::{ProfilingError, Result};
use crate::infrastructure::profiling::models::{
    ProfilingConfig, ToolValidation, ProfilingSession, ProfilingData, AnalysisResult,
    BaselineMetadata, BaselineMetrics, ComparisonResult,
};
use crate::infrastructure::profiling::profiler::Profiler;
use crate::infrastructure::profiling::analyzer::Analyzer;
use crate::infrastructure::profiling::reporter::Reporter;
use crate::infrastructure::profiling::baseline::BaselineManager;
use crate::infrastructure::profiling::profiler_impl::PerfProfiler;
use crate::infrastructure::profiling::analyzer_impl::ConcreteAnalyzer;
use crate::infrastructure::profiling::reporter_impl::ConcreteReporter;
use crate::infrastructure::profiling::baseline_impl::ConcreteBaselineManager;
use std::path::Path;

/// ProfilingPipeline orchestrates end-to-end profiling workflows
///
/// The pipeline coordinates all profiling components to provide a complete workflow:
/// 1. Validate profiling tools are available
/// 2. Collect profiling data during workflow execution
/// 3. Analyze profiling data to identify bottlenecks
/// 4. Generate reports and visualizations
/// 5. Compare against baselines and detect regressions
///
/// The pipeline implements graceful degradation - if profiling tools are unavailable,
/// it continues without profiling rather than failing.
pub struct ProfilingPipeline {
    config: ProfilingConfig,
    profiler: PerfProfiler,
    analyzer: Box<dyn Analyzer>,
    reporter: Box<dyn Reporter>,
    baseline_manager: Box<dyn BaselineManager>,
}

impl ProfilingPipeline {
    /// Create a new profiling pipeline with default implementations
    ///
    /// # Arguments
    ///
    /// * `config` - Profiling configuration
    ///
    /// # Returns
    ///
    /// Returns a new ProfilingPipeline with concrete implementations
    pub fn new(config: ProfilingConfig) -> Self {
        Self {
            config: config.clone(),
            profiler: PerfProfiler::new(config.output_directory.clone()),
            analyzer: Box::new(ConcreteAnalyzer::new()),
            reporter: Box::new(ConcreteReporter::new()),
            baseline_manager: Box::new(ConcreteBaselineManager::new()),
        }
    }

    /// Create a new profiling pipeline with custom components
    ///
    /// # Arguments
    ///
    /// * `config` - Profiling configuration
    /// * `profiler` - Custom profiler implementation
    /// * `analyzer` - Custom analyzer implementation
    /// * `reporter` - Custom reporter implementation
    /// * `baseline_manager` - Custom baseline manager implementation
    ///
    /// # Returns
    ///
    /// Returns a new ProfilingPipeline with custom implementations
    pub fn with_components(
        config: ProfilingConfig,
        profiler: PerfProfiler,
        analyzer: Box<dyn Analyzer>,
        reporter: Box<dyn Reporter>,
        baseline_manager: Box<dyn BaselineManager>,
    ) -> Self {
        Self {
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        }
    }

    /// Get the configuration
    pub fn config(&self) -> &ProfilingConfig {
        &self.config
    }

    /// Validate that profiling tools are installed and functional
    ///
    /// # Returns
    ///
    /// Returns a `ToolValidation` struct indicating which tools are available.
    /// If tools are not available, the pipeline can still function but will skip profiling.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ValidationFailed` if validation cannot be performed.
    pub fn validate_tools(&self) -> Result<ToolValidation> {
        self.profiler.validate_tools()
    }

    /// Start profiling a workflow execution
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - Unique identifier for the workflow being profiled
    ///
    /// # Returns
    ///
    /// Returns a `ProfilingSession` containing the session ID and process information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::CollectionFailed` if profiling cannot be started.
    /// The pipeline implements graceful degradation - if tools are unavailable,
    /// it returns an error but the workflow can continue without profiling.
    pub fn start_profiling(&mut self, workflow_id: &str) -> Result<ProfilingSession> {
        self.profiler.start_profiling(workflow_id)
    }

    /// Stop profiling and collect data
    ///
    /// # Arguments
    ///
    /// * `session_id` - ID of the profiling session to stop
    ///
    /// # Returns
    ///
    /// Returns `ProfilingData` containing the collected profiling information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::CollectionFailed` if data collection fails.
    pub fn stop_profiling(&mut self, session_id: &str) -> Result<ProfilingData> {
        self.profiler.stop_profiling(session_id)
    }

    /// Analyze profiling data to identify bottlenecks
    ///
    /// # Arguments
    ///
    /// * `data` - Profiling data to analyze
    ///
    /// # Returns
    ///
    /// Returns `AnalysisResult` containing identified bottlenecks and recommendations.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::AnalysisFailed` if analysis fails.
    pub fn analyze(&self, data: &ProfilingData) -> Result<AnalysisResult> {
        self.analyzer.analyze(data)
    }

    /// Generate profiling reports and visualizations
    ///
    /// # Arguments
    ///
    /// * `analysis` - Analysis result to report on
    /// * `baseline` - Optional baseline for comparison
    ///
    /// # Returns
    ///
    /// Returns a tuple of (summary_report, detailed_report).
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ReportGenerationFailed` if report generation fails.
    pub fn generate_reports(
        &self,
        analysis: &AnalysisResult,
        baseline: Option<&BaselineMetrics>,
    ) -> Result<(String, String)> {
        let summary = self.reporter.generate_summary_report(analysis)?;
        let detailed = self.reporter.generate_detailed_report(analysis, baseline)?;
        Ok((summary, detailed))
    }

    /// Generate flamegraph visualization
    ///
    /// # Arguments
    ///
    /// * `data` - Profiling data to visualize
    /// * `output_path` - Path where flamegraph will be saved
    ///
    /// # Returns
    ///
    /// Returns Ok(()) if flamegraph generation succeeds.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ReportGenerationFailed` if flamegraph generation fails.
    pub fn generate_flamegraph(&self, data: &ProfilingData, output_path: &Path) -> Result<()> {
        self.reporter.generate_flamegraph(data, output_path)
    }

    /// Record baseline metrics for future comparisons
    ///
    /// # Arguments
    ///
    /// * `analysis` - Analysis result to record as baseline
    /// * `metadata` - Metadata about the baseline
    ///
    /// # Returns
    ///
    /// Returns baseline information including ID and file path.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ValidationFailed` if baseline recording fails.
    pub fn record_baseline(
        &self,
        analysis: &AnalysisResult,
        metadata: &BaselineMetadata,
    ) -> Result<crate::infrastructure::profiling::models::BaselineInfo> {
        self.baseline_manager.record_baseline(analysis, metadata)
    }

    /// Compare current analysis against a baseline
    ///
    /// # Arguments
    ///
    /// * `current` - Current analysis result
    /// * `baseline_id` - ID of the baseline to compare against
    ///
    /// # Returns
    ///
    /// Returns `ComparisonResult` showing improvements and regressions.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::BaselineNotFound` if baseline cannot be found.
    pub fn compare_baseline(
        &self,
        current: &AnalysisResult,
        baseline_id: &str,
    ) -> Result<ComparisonResult> {
        let baseline = self.baseline_manager.load_baseline(baseline_id)?;
        self.analyzer.compare_baseline(current, &baseline)
    }

    /// List all recorded baselines
    ///
    /// # Returns
    ///
    /// Returns a vector of baseline information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ValidationFailed` if listing fails.
    pub fn list_baselines(
        &self,
    ) -> Result<Vec<crate::infrastructure::profiling::models::BaselineInfo>> {
        self.baseline_manager.list_baselines()
    }

    /// Execute a complete profiling workflow
    ///
    /// This is a convenience method that orchestrates the entire profiling pipeline:
    /// 1. Validate tools
    /// 2. Start profiling
    /// 3. Execute the provided operation
    /// 4. Stop profiling
    /// 5. Analyze results
    /// 6. Generate reports
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - Unique identifier for the workflow
    /// * `operation` - Closure containing the operation to profile
    ///
    /// # Returns
    ///
    /// Returns a tuple of (analysis_result, summary_report, detailed_report).
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError` if any step in the workflow fails.
    pub fn profile_workflow<F, R>(
        &mut self,
        workflow_id: &str,
        operation: F,
    ) -> Result<(AnalysisResult, String, String)>
    where
        F: FnOnce() -> R,
    {
        // Validate tools are available
        let validation = self.validate_tools()?;
        if !validation.flamegraph_available || !validation.perf_available {
            return Err(ProfilingError::ToolsNotAvailable(
                "Profiling tools not available".to_string(),
            ));
        }

        // Start profiling
        let session = self.start_profiling(workflow_id)?;

        // Execute the operation
        let _result = operation();

        // Stop profiling and collect data
        let data = self.stop_profiling(&session.id)?;

        // Analyze the data
        let analysis = self.analyze(&data)?;

        // Generate reports
        let (summary, detailed) = self.generate_reports(&analysis, None)?;

        Ok((analysis, summary, detailed))
    }
}
