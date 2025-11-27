//! Data models for profiling
//!
//! This module defines all data structures used in profiling operations.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// System configuration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemConfig {
    /// CPU model name
    pub cpu_model: String,
    /// Number of CPU cores
    pub cpu_cores: u32,
    /// Total memory in GB
    pub memory_gb: u64,
    /// Operating system
    pub os: String,
    /// Rust version
    pub rust_version: String,
}

impl fmt::Display for SystemConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SystemConfig {{ cpu: {}, cores: {}, memory: {}GB, os: {}, rust: {} }}",
            self.cpu_model, self.cpu_cores, self.memory_gb, self.os, self.rust_version
        )
    }
}

/// Workload parameters for profiling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadParams {
    /// Type of workflow being profiled
    pub workflow_type: String,
    /// Input size for the workload
    pub input_size: usize,
    /// Number of iterations
    pub iterations: u32,
    /// Concurrency level
    pub concurrency_level: u32,
}

impl fmt::Display for WorkloadParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "WorkloadParams {{ workflow: {}, input_size: {}, iterations: {}, concurrency: {} }}",
            self.workflow_type, self.input_size, self.iterations, self.concurrency_level
        )
    }
}

/// Metrics for a single operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationMetrics {
    /// Name of the operation
    pub operation_name: String,
    /// Duration of the operation
    pub duration: Duration,
    /// Peak memory usage in bytes
    pub memory_peak: u64,
    /// Total memory allocated in bytes
    pub memory_allocated: u64,
    /// Total memory freed in bytes
    pub memory_freed: u64,
}

impl fmt::Display for OperationMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "OperationMetrics {{ op: {}, duration: {:?}, peak_mem: {}B }}",
            self.operation_name, self.duration, self.memory_peak
        )
    }
}

/// Metrics for a single function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionMetrics {
    /// Function name
    pub function_name: String,
    /// CPU time in milliseconds
    pub cpu_time_ms: f64,
    /// Number of times called
    pub call_count: u64,
    /// Memory allocated in bytes
    pub memory_bytes: u64,
    /// Percentage of total execution time
    pub percentage_of_total: f64,
}

impl fmt::Display for FunctionMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FunctionMetrics {{ fn: {}, time: {:.2}ms, calls: {}, pct: {:.2}% }}",
            self.function_name, self.cpu_time_ms, self.call_count, self.percentage_of_total
        )
    }
}

/// Identified bottleneck in profiling data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bottleneck {
    /// Function name
    pub function_name: String,
    /// Percentage of total CPU time
    pub cpu_percentage: f64,
    /// Call chain leading to this bottleneck
    pub call_chain: Vec<String>,
    /// Optimization suggestions
    pub optimization_suggestions: Vec<String>,
}

impl fmt::Display for Bottleneck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Bottleneck {{ fn: {}, pct: {:.2}% }}",
            self.function_name, self.cpu_percentage
        )
    }
}

/// Optimization strategy
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum OptimizationStrategy {
    /// Implement caching
    Caching,
    /// Improve algorithm
    AlgorithmImprovement,
    /// Parallelize execution
    Parallelization,
    /// Optimize memory usage
    MemoryOptimization,
    /// Optimize I/O operations
    IOOptimization,
}

impl fmt::Display for OptimizationStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OptimizationStrategy::Caching => write!(f, "Caching"),
            OptimizationStrategy::AlgorithmImprovement => write!(f, "Algorithm Improvement"),
            OptimizationStrategy::Parallelization => write!(f, "Parallelization"),
            OptimizationStrategy::MemoryOptimization => write!(f, "Memory Optimization"),
            OptimizationStrategy::IOOptimization => write!(f, "I/O Optimization"),
        }
    }
}

/// Optimization recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    /// Optimization strategy
    pub strategy: OptimizationStrategy,
    /// Description of the recommendation
    pub description: String,
    /// Estimated impact
    pub estimated_impact: String,
    /// Implementation effort
    pub implementation_effort: String,
}

impl fmt::Display for OptimizationRecommendation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "OptimizationRecommendation {{ strategy: {}, impact: {} }}",
            self.strategy, self.estimated_impact
        )
    }
}

/// Result of profiling analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    /// Total execution time
    pub total_execution_time: Duration,
    /// Metrics for all functions
    pub function_metrics: Vec<FunctionMetrics>,
    /// Top 10 most time-consuming functions
    pub top_10_functions: Vec<FunctionMetrics>,
    /// Identified bottlenecks
    pub bottlenecks: Vec<Bottleneck>,
    /// Optimization recommendations
    pub recommendations: Vec<OptimizationRecommendation>,
}

impl fmt::Display for AnalysisResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AnalysisResult {{ total_time: {:?}, functions: {}, bottlenecks: {} }}",
            self.total_execution_time,
            self.function_metrics.len(),
            self.bottlenecks.len()
        )
    }
}

/// Baseline metrics for comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineMetrics {
    /// Baseline ID
    pub id: String,
    /// Timestamp of baseline
    pub timestamp: DateTime<Utc>,
    /// System configuration
    pub system_config: SystemConfig,
    /// Workload parameters
    pub workload_params: WorkloadParams,
    /// Function metrics
    pub function_metrics: Vec<FunctionMetrics>,
    /// Total execution time
    pub total_execution_time: Duration,
}

impl fmt::Display for BaselineMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "BaselineMetrics {{ id: {}, time: {:?} }}",
            self.id, self.total_execution_time
        )
    }
}

/// Metadata for baseline recording
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineMetadata {
    /// Profiling date
    pub profiling_date: DateTime<Utc>,
    /// System configuration
    pub system_config: SystemConfig,
    /// Workload parameters
    pub workload_params: WorkloadParams,
    /// Profiling command used
    pub profiling_command: String,
    /// Additional notes
    pub notes: String,
}

impl fmt::Display for BaselineMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "BaselineMetadata {{ date: {}, workflow: {} }}",
            self.profiling_date, self.workload_params.workflow_type
        )
    }
}

/// Information about a recorded baseline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineInfo {
    /// Baseline ID
    pub id: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Workflow type
    pub workflow_type: String,
    /// File path
    pub file_path: PathBuf,
}

impl fmt::Display for BaselineInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "BaselineInfo {{ id: {}, workflow: {}, timestamp: {} }}",
            self.id, self.workflow_type, self.timestamp
        )
    }
}

/// Performance improvement in a function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionImprovement {
    /// Function name
    pub function_name: String,
    /// Baseline time in milliseconds
    pub baseline_time_ms: f64,
    /// Current time in milliseconds
    pub current_time_ms: f64,
    /// Improvement percentage
    pub improvement_percentage: f64,
}

impl fmt::Display for FunctionImprovement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FunctionImprovement {{ fn: {}, improvement: {:.2}% }}",
            self.function_name, self.improvement_percentage
        )
    }
}

/// Performance regression in a function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionRegression {
    /// Function name
    pub function_name: String,
    /// Baseline time in milliseconds
    pub baseline_time_ms: f64,
    /// Current time in milliseconds
    pub current_time_ms: f64,
    /// Regression percentage
    pub regression_percentage: f64,
}

impl fmt::Display for FunctionRegression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FunctionRegression {{ fn: {}, regression: {:.2}% }}",
            self.function_name, self.regression_percentage
        )
    }
}

/// Result of baseline comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    /// Baseline ID
    pub baseline_id: String,
    /// Improvements found
    pub improvements: Vec<FunctionImprovement>,
    /// Regressions found
    pub regressions: Vec<FunctionRegression>,
    /// Overall improvement percentage
    pub overall_improvement_percentage: f64,
}

impl fmt::Display for ComparisonResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ComparisonResult {{ baseline: {}, improvements: {}, regressions: {}, overall: {:.2}% }}",
            self.baseline_id,
            self.improvements.len(),
            self.regressions.len(),
            self.overall_improvement_percentage
        )
    }
}

/// Profiling report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingReport {
    /// Report title
    pub title: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// System configuration
    pub system_config: SystemConfig,
    /// Workload parameters
    pub workload_params: WorkloadParams,
    /// Summary text
    pub summary: String,
    /// Path to flamegraph
    pub flamegraph_path: PathBuf,
    /// Detailed metrics
    pub detailed_metrics: Vec<FunctionMetrics>,
    /// Recommendations
    pub recommendations: Vec<OptimizationRecommendation>,
}

impl fmt::Display for ProfilingReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ProfilingReport {{ title: {}, timestamp: {} }}",
            self.title, self.timestamp
        )
    }
}

/// Profiling documentation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingDocumentation {
    /// Setup guide
    pub setup_guide: String,
    /// Usage examples
    pub usage_examples: Vec<String>,
    /// Troubleshooting guide
    pub troubleshooting_guide: String,
    /// Best practices
    pub best_practices: String,
}

impl fmt::Display for ProfilingDocumentation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProfilingDocumentation")
    }
}

/// Tool validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolValidation {
    /// Flamegraph tool available
    pub flamegraph_available: bool,
    /// Perf tool available
    pub perf_available: bool,
    /// Sample profile successful
    pub sample_profile_successful: bool,
}

impl fmt::Display for ToolValidation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ToolValidation {{ flamegraph: {}, perf: {}, sample: {} }}",
            self.flamegraph_available, self.perf_available, self.sample_profile_successful
        )
    }
}

/// Profiling session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingSession {
    /// Session ID
    pub id: String,
    /// Workflow ID
    pub workflow_id: String,
    /// Start time
    pub start_time: DateTime<Utc>,
    /// Perf process ID
    pub perf_pid: u32,
}

impl fmt::Display for ProfilingSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ProfilingSession {{ id: {}, workflow: {}, pid: {} }}",
            self.id, self.workflow_id, self.perf_pid
        )
    }
}

/// Profiling data collected
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingData {
    /// Session ID
    pub session_id: String,
    /// Raw profiling data
    pub raw_data: Vec<u8>,
    /// Perf output
    pub perf_output: String,
    /// Collection duration
    pub collection_duration: Duration,
}

impl fmt::Display for ProfilingData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ProfilingData {{ session: {}, size: {}B, duration: {:?} }}",
            self.session_id,
            self.raw_data.len(),
            self.collection_duration
        )
    }
}

/// Profiling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingConfig {
    /// Enable flamegraph generation
    pub enable_flamegraph: bool,
    /// Enable memory profiling
    pub enable_memory_profiling: bool,
    /// Sample rate
    pub sample_rate: u32,
    /// Output directory
    pub output_directory: PathBuf,
}

impl Default for ProfilingConfig {
    fn default() -> Self {
        Self {
            enable_flamegraph: true,
            enable_memory_profiling: true,
            sample_rate: 99,
            output_directory: PathBuf::from("profiling/reports"),
        }
    }
}

impl fmt::Display for ProfilingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ProfilingConfig {{ flamegraph: {}, memory: {}, sample_rate: {} }}",
            self.enable_flamegraph, self.enable_memory_profiling, self.sample_rate
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_config_display() {
        let config = SystemConfig {
            cpu_model: "Intel Core i7".to_string(),
            cpu_cores: 8,
            memory_gb: 16,
            os: "Linux".to_string(),
            rust_version: "1.70.0".to_string(),
        };

        let display_str = format!("{}", config);
        assert!(display_str.contains("Intel Core i7"));
        assert!(display_str.contains("8"));
        assert!(display_str.contains("16GB"));
    }

    #[test]
    fn test_system_config_serialization() {
        let config = SystemConfig {
            cpu_model: "Intel Core i7".to_string(),
            cpu_cores: 8,
            memory_gb: 16,
            os: "Linux".to_string(),
            rust_version: "1.70.0".to_string(),
        };

        let json = serde_json::to_string(&config).expect("serialization failed");
        let deserialized: SystemConfig =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.cpu_model, config.cpu_model);
        assert_eq!(deserialized.cpu_cores, config.cpu_cores);
        assert_eq!(deserialized.memory_gb, config.memory_gb);
    }

    #[test]
    fn test_workload_params_display() {
        let params = WorkloadParams {
            workflow_type: "generation".to_string(),
            input_size: 1000,
            iterations: 10,
            concurrency_level: 4,
        };

        let display_str = format!("{}", params);
        assert!(display_str.contains("generation"));
        assert!(display_str.contains("1000"));
    }

    #[test]
    fn test_workload_params_serialization() {
        let params = WorkloadParams {
            workflow_type: "generation".to_string(),
            input_size: 1000,
            iterations: 10,
            concurrency_level: 4,
        };

        let json = serde_json::to_string(&params).expect("serialization failed");
        let deserialized: WorkloadParams =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.workflow_type, params.workflow_type);
        assert_eq!(deserialized.input_size, params.input_size);
    }

    #[test]
    fn test_operation_metrics_display() {
        let metrics = OperationMetrics {
            operation_name: "test_op".to_string(),
            duration: Duration::from_millis(100),
            memory_peak: 1024 * 1024,
            memory_allocated: 2 * 1024 * 1024,
            memory_freed: 1024 * 1024,
        };

        let display_str = format!("{}", metrics);
        assert!(display_str.contains("test_op"));
        assert!(display_str.contains("100ms"));
    }

    #[test]
    fn test_operation_metrics_serialization() {
        let metrics = OperationMetrics {
            operation_name: "test_op".to_string(),
            duration: Duration::from_millis(100),
            memory_peak: 1024 * 1024,
            memory_allocated: 2 * 1024 * 1024,
            memory_freed: 1024 * 1024,
        };

        let json = serde_json::to_string(&metrics).expect("serialization failed");
        let deserialized: OperationMetrics =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.operation_name, metrics.operation_name);
        assert_eq!(deserialized.duration, metrics.duration);
    }

    #[test]
    fn test_function_metrics_display() {
        let metrics = FunctionMetrics {
            function_name: "process_data".to_string(),
            cpu_time_ms: 50.5,
            call_count: 100,
            memory_bytes: 512 * 1024,
            percentage_of_total: 25.5,
        };

        let display_str = format!("{}", metrics);
        assert!(display_str.contains("process_data"));
        assert!(display_str.contains("50.50ms"));
    }

    #[test]
    fn test_function_metrics_serialization() {
        let metrics = FunctionMetrics {
            function_name: "process_data".to_string(),
            cpu_time_ms: 50.5,
            call_count: 100,
            memory_bytes: 512 * 1024,
            percentage_of_total: 25.5,
        };

        let json = serde_json::to_string(&metrics).expect("serialization failed");
        let deserialized: FunctionMetrics =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.function_name, metrics.function_name);
        assert_eq!(deserialized.cpu_time_ms, metrics.cpu_time_ms);
    }

    #[test]
    fn test_bottleneck_display() {
        let bottleneck = Bottleneck {
            function_name: "slow_function".to_string(),
            cpu_percentage: 35.0,
            call_chain: vec![
                "main".to_string(),
                "process".to_string(),
                "slow_function".to_string(),
            ],
            optimization_suggestions: vec!["Add caching".to_string()],
        };

        let display_str = format!("{}", bottleneck);
        assert!(display_str.contains("slow_function"));
        assert!(display_str.contains("35.00%"));
    }

    #[test]
    fn test_bottleneck_serialization() {
        let bottleneck = Bottleneck {
            function_name: "slow_function".to_string(),
            cpu_percentage: 35.0,
            call_chain: vec!["main".to_string(), "process".to_string()],
            optimization_suggestions: vec!["Add caching".to_string()],
        };

        let json = serde_json::to_string(&bottleneck).expect("serialization failed");
        let deserialized: Bottleneck = serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.function_name, bottleneck.function_name);
        assert_eq!(deserialized.cpu_percentage, bottleneck.cpu_percentage);
    }

    #[test]
    fn test_optimization_strategy_display() {
        assert_eq!(format!("{}", OptimizationStrategy::Caching), "Caching");
        assert_eq!(
            format!("{}", OptimizationStrategy::AlgorithmImprovement),
            "Algorithm Improvement"
        );
        assert_eq!(
            format!("{}", OptimizationStrategy::Parallelization),
            "Parallelization"
        );
        assert_eq!(
            format!("{}", OptimizationStrategy::MemoryOptimization),
            "Memory Optimization"
        );
        assert_eq!(
            format!("{}", OptimizationStrategy::IOOptimization),
            "I/O Optimization"
        );
    }

    #[test]
    fn test_optimization_strategy_serialization() {
        let strategy = OptimizationStrategy::Caching;
        let json = serde_json::to_string(&strategy).expect("serialization failed");
        let deserialized: OptimizationStrategy =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized, strategy);
    }

    #[test]
    fn test_optimization_recommendation_display() {
        let rec = OptimizationRecommendation {
            strategy: OptimizationStrategy::Caching,
            description: "Cache results".to_string(),
            estimated_impact: "20% improvement".to_string(),
            implementation_effort: "Low".to_string(),
        };

        let display_str = format!("{}", rec);
        assert!(display_str.contains("Caching"));
        assert!(display_str.contains("20% improvement"));
    }

    #[test]
    fn test_optimization_recommendation_serialization() {
        let rec = OptimizationRecommendation {
            strategy: OptimizationStrategy::Caching,
            description: "Cache results".to_string(),
            estimated_impact: "20% improvement".to_string(),
            implementation_effort: "Low".to_string(),
        };

        let json = serde_json::to_string(&rec).expect("serialization failed");
        let deserialized: OptimizationRecommendation =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.strategy, rec.strategy);
        assert_eq!(deserialized.description, rec.description);
    }

    #[test]
    fn test_analysis_result_display() {
        let result = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let display_str = format!("{}", result);
        assert!(display_str.contains("10s"));
    }

    #[test]
    fn test_analysis_result_serialization() {
        let result = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let json = serde_json::to_string(&result).expect("serialization failed");
        let deserialized: AnalysisResult =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(
            deserialized.total_execution_time,
            result.total_execution_time
        );
    }

    #[test]
    fn test_profiling_config_default() {
        let config = ProfilingConfig::default();
        assert!(config.enable_flamegraph);
        assert!(config.enable_memory_profiling);
        assert_eq!(config.sample_rate, 99);
    }

    #[test]
    fn test_profiling_config_serialization() {
        let config = ProfilingConfig {
            enable_flamegraph: true,
            enable_memory_profiling: false,
            sample_rate: 50,
            output_directory: PathBuf::from("output"),
        };

        let json = serde_json::to_string(&config).expect("serialization failed");
        let deserialized: ProfilingConfig =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.enable_flamegraph, config.enable_flamegraph);
        assert_eq!(
            deserialized.enable_memory_profiling,
            config.enable_memory_profiling
        );
        assert_eq!(deserialized.sample_rate, config.sample_rate);
    }

    #[test]
    fn test_tool_validation_display() {
        let validation = ToolValidation {
            flamegraph_available: true,
            perf_available: true,
            sample_profile_successful: true,
        };

        let display_str = format!("{}", validation);
        assert!(display_str.contains("true"));
    }

    #[test]
    fn test_tool_validation_serialization() {
        let validation = ToolValidation {
            flamegraph_available: true,
            perf_available: false,
            sample_profile_successful: true,
        };

        let json = serde_json::to_string(&validation).expect("serialization failed");
        let deserialized: ToolValidation =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(
            deserialized.flamegraph_available,
            validation.flamegraph_available
        );
        assert_eq!(deserialized.perf_available, validation.perf_available);
    }

    #[test]
    fn test_profiling_session_display() {
        let session = ProfilingSession {
            id: "session-1".to_string(),
            workflow_id: "workflow-1".to_string(),
            start_time: Utc::now(),
            perf_pid: 1234,
        };

        let display_str = format!("{}", session);
        assert!(display_str.contains("session-1"));
        assert!(display_str.contains("1234"));
    }

    #[test]
    fn test_profiling_data_display() {
        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![1, 2, 3, 4, 5],
            perf_output: "output".to_string(),
            collection_duration: Duration::from_secs(5),
        };

        let display_str = format!("{}", data);
        assert!(display_str.contains("session-1"));
        assert!(display_str.contains("5B"));
    }

    #[test]
    fn test_empty_collections() {
        let result = AnalysisResult {
            total_execution_time: Duration::from_secs(0),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        assert_eq!(result.function_metrics.len(), 0);
        assert_eq!(result.bottlenecks.len(), 0);
    }

    #[test]
    fn test_zero_values() {
        let metrics = FunctionMetrics {
            function_name: "zero_func".to_string(),
            cpu_time_ms: 0.0,
            call_count: 0,
            memory_bytes: 0,
            percentage_of_total: 0.0,
        };

        assert_eq!(metrics.cpu_time_ms, 0.0);
        assert_eq!(metrics.call_count, 0);
        assert_eq!(metrics.memory_bytes, 0);
    }

    #[test]
    fn test_function_improvement_display() {
        let improvement = FunctionImprovement {
            function_name: "fast_func".to_string(),
            baseline_time_ms: 100.0,
            current_time_ms: 80.0,
            improvement_percentage: 20.0,
        };

        let display_str = format!("{}", improvement);
        assert!(display_str.contains("fast_func"));
        assert!(display_str.contains("20.00%"));
    }

    #[test]
    fn test_function_regression_display() {
        let regression = FunctionRegression {
            function_name: "slow_func".to_string(),
            baseline_time_ms: 100.0,
            current_time_ms: 120.0,
            regression_percentage: 20.0,
        };

        let display_str = format!("{}", regression);
        assert!(display_str.contains("slow_func"));
        assert!(display_str.contains("20.00%"));
    }

    #[test]
    fn test_comparison_result_display() {
        let result = ComparisonResult {
            baseline_id: "baseline-1".to_string(),
            improvements: vec![],
            regressions: vec![],
            overall_improvement_percentage: 5.0,
        };

        let display_str = format!("{}", result);
        assert!(display_str.contains("baseline-1"));
        assert!(display_str.contains("5.00%"));
    }

    #[test]
    fn test_baseline_metrics_display() {
        let baseline = BaselineMetrics {
            id: "baseline-1".to_string(),
            timestamp: Utc::now(),
            system_config: SystemConfig {
                cpu_model: "Intel".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            function_metrics: vec![],
            total_execution_time: Duration::from_secs(10),
        };

        let display_str = format!("{}", baseline);
        assert!(display_str.contains("baseline-1"));
    }
}
