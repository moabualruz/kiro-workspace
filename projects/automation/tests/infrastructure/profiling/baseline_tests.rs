//! Property-based tests for BaselineManager component
//!
//! This module contains property-based tests for baseline recording, comparison,
//! and regression detection using proptest.

use chrono::Utc;
use proptest::prelude::*;
use std::time::Duration;
use tempfile::tempdir;

use workspace_tools::infrastructure::profiling::baseline::BaselineManager;
use workspace_tools::infrastructure::profiling::baseline_impl::ConcreteBaselineManager;
use workspace_tools::infrastructure::profiling::models::{
    AnalysisResult, BaselineMetadata, FunctionMetrics, SystemConfig, WorkloadParams,
};

/// Strategy for generating valid function metrics
fn function_metrics_strategy() -> impl Strategy<Value = FunctionMetrics> {
    (
        "[a-z_][a-z0-9_]{0,20}",
        0.1f64..1000.0,
        1u64..10000,
        0u64..1000000,
    )
        .prop_map(|(name, cpu_time, call_count, memory)| FunctionMetrics {
            function_name: name,
            cpu_time_ms: cpu_time,
            call_count,
            memory_bytes: memory,
            percentage_of_total: 0.0,
        })
}

/// Strategy for generating system configuration
fn system_config_strategy() -> impl Strategy<Value = SystemConfig> {
    (
        "[A-Z][a-z]+ [A-Z][a-z]+",
        4u32..16,
        8u64..64,
        "Linux|Windows|macOS",
        "1\\.[0-9]{2}\\.[0-9]",
    )
        .prop_map(
            |(cpu_model, cores, memory, os, rust_version)| SystemConfig {
                cpu_model,
                cpu_cores: cores,
                memory_gb: memory,
                os: os.to_string(),
                rust_version,
            },
        )
}

/// Strategy for generating workload parameters
fn workload_params_strategy() -> impl Strategy<Value = WorkloadParams> {
    (
        "generation|analysis|optimization",
        100usize..10000,
        1u32..100,
        1u32..16,
    )
        .prop_map(
            |(workflow_type, input_size, iterations, concurrency)| WorkloadParams {
                workflow_type: workflow_type.to_string(),
                input_size,
                iterations,
                concurrency_level: concurrency,
            },
        )
}

/// Strategy for generating analysis results
fn analysis_result_strategy() -> impl Strategy<Value = AnalysisResult> {
    (
        prop::collection::vec(function_metrics_strategy(), 5..20),
        1u64..60,
    )
        .prop_map(|(mut metrics, total_secs)| {
            let total_cpu_time: f64 = metrics.iter().map(|m| m.cpu_time_ms).sum();

            // Calculate percentages
            for metric in &mut metrics {
                metric.percentage_of_total = (metric.cpu_time_ms / total_cpu_time) * 100.0;
            }

            // Get top 10
            let mut top_10 = metrics.clone();
            top_10.sort_by(|a, b| {
                b.cpu_time_ms
                    .partial_cmp(&a.cpu_time_ms)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            top_10.truncate(10);

            AnalysisResult {
                total_execution_time: Duration::from_secs(total_secs),
                function_metrics: metrics,
                top_10_functions: top_10,
                bottlenecks: vec![],
                recommendations: vec![],
            }
        })
}

/// Strategy for generating baseline metadata
fn baseline_metadata_strategy() -> impl Strategy<Value = BaselineMetadata> {
    (
        system_config_strategy(),
        workload_params_strategy(),
        "perf record -F 99 -g",
        "Test baseline",
    )
        .prop_map(
            |(system_config, workload_params, profiling_command, notes)| BaselineMetadata {
                profiling_date: Utc::now(),
                system_config,
                workload_params,
                profiling_command: profiling_command.to_string(),
                notes: notes.to_string(),
            },
        )
}

proptest! {
    /// Property 6: Baseline Comparison Accuracy
    /// **Feature: f13-profiling, Property 6: Baseline Comparison Accuracy**
    /// **Validates: Requirements F13-4.4**
    ///
    /// For any baseline and identical current analysis, comparing them should show 0% difference
    /// (within ±0.1% tolerance due to floating point precision).
    #[test]
    fn prop_baseline_comparison_accuracy(
        analysis in analysis_result_strategy()
    ) {
        let manager = ConcreteBaselineManager::new();

        // Create baseline metrics from analysis
        let baseline = workspace_tools::infrastructure::profiling::models::BaselineMetrics {
            id: "test-baseline".to_string(),
            timestamp: Utc::now(),
            system_config: SystemConfig {
                cpu_model: "Intel Core i7".to_string(),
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
            function_metrics: analysis.function_metrics.clone(),
            total_execution_time: analysis.total_execution_time,
        };

        // Compare identical profiles
        let result = manager.compare_baseline(&analysis, &baseline).expect("comparison failed");

        // Verify overall improvement is ~0% (within tolerance)
        prop_assert!(
            result.overall_improvement_percentage.abs() < 0.1,
            "Identical profiles should have ~0% difference, got {:.2}%",
            result.overall_improvement_percentage
        );

        // Verify no regressions for identical profiles
        prop_assert_eq!(
            result.regressions.len(),
            0,
            "Identical profiles should have no regressions"
        );

        // Verify no improvements for identical profiles
        prop_assert_eq!(
            result.improvements.len(),
            0,
            "Identical profiles should have no improvements"
        );
    }

    /// Property 7: Baseline Data Completeness
    /// **Feature: f13-profiling, Property 7: Baseline Data Completeness**
    /// **Validates: Requirements F13-4.1, F13-4.2**
    ///
    /// For any recorded baseline, all required fields should be present and non-empty:
    /// - Baseline ID should be non-empty
    /// - Timestamp should be valid
    /// - System configuration should be complete
    /// - Workload parameters should be complete
    /// - Function metrics should be present
    /// - Total execution time should be positive
    #[test]
    fn prop_baseline_data_completeness(
        analysis in analysis_result_strategy(),
        metadata in baseline_metadata_strategy()
    ) {
        let temp_dir = tempdir().expect("temporary baseline directory should be created");
        let baseline_dir = temp_dir.path().join("profiling/baselines");
        let manager = ConcreteBaselineManager::with_directory(baseline_dir.clone());

        // Record baseline
        let baseline_info = manager.record_baseline(&analysis, &metadata)
            .expect("baseline recording failed");

        // Verify baseline info completeness
        prop_assert!(!baseline_info.id.is_empty(), "Baseline ID should not be empty");
        prop_assert!(!baseline_info.workflow_type.is_empty(), "Workflow type should not be empty");
        prop_assert!(!baseline_info.file_path.as_os_str().is_empty(), "File path should not be empty");
        prop_assert!(
            baseline_info.file_path.starts_with(&baseline_dir),
            "Baseline file should be written under the test-owned directory: {}",
            baseline_info.file_path.display()
        );

        // Load baseline and verify completeness
        let baseline = manager.load_baseline(&baseline_info.id)
            .expect("baseline loading failed");

        prop_assert!(!baseline.id.is_empty(), "Loaded baseline ID should not be empty");
        prop_assert!(baseline.system_config.cpu_cores > 0, "CPU cores should be positive");
        prop_assert!(baseline.system_config.memory_gb > 0, "Memory should be positive");
        prop_assert!(!baseline.system_config.os.is_empty(), "OS should not be empty");
        prop_assert!(!baseline.system_config.rust_version.is_empty(), "Rust version should not be empty");
        prop_assert!(!baseline.workload_params.workflow_type.is_empty(), "Workflow type should not be empty");
        prop_assert!(baseline.workload_params.input_size > 0, "Input size should be positive");
        prop_assert!(baseline.workload_params.iterations > 0, "Iterations should be positive");
        prop_assert!(baseline.workload_params.concurrency_level > 0, "Concurrency level should be positive");
        prop_assert!(!baseline.function_metrics.is_empty(), "Function metrics should not be empty");
        prop_assert!(baseline.total_execution_time > Duration::ZERO, "Total execution time should be positive");
    }

    /// Property: Baseline Comparison with Improvements
    /// For any baseline and improved analysis (faster execution), comparison should show positive improvements
    #[test]
    fn prop_baseline_comparison_with_improvements(
        baseline_analysis in analysis_result_strategy()
    ) {
        let manager = ConcreteBaselineManager::new();

        // Create baseline
        let baseline = workspace_tools::infrastructure::profiling::models::BaselineMetrics {
            id: "test-baseline".to_string(),
            timestamp: Utc::now(),
            system_config: SystemConfig {
                cpu_model: "Intel Core i7".to_string(),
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
            function_metrics: baseline_analysis.function_metrics.clone(),
            total_execution_time: baseline_analysis.total_execution_time,
        };

        // Create improved analysis (50% faster)
        let mut improved_analysis = baseline_analysis.clone();
        for metric in &mut improved_analysis.function_metrics {
            metric.cpu_time_ms *= 0.5;
        }
        improved_analysis.total_execution_time = Duration::from_secs_f64(
            baseline_analysis.total_execution_time.as_secs_f64() * 0.5
        );

        // Compare
        let result = manager.compare_baseline(&improved_analysis, &baseline)
            .expect("comparison failed");

        // Verify improvements detected
        prop_assert!(
            result.overall_improvement_percentage > 40.0,
            "Should detect ~50% improvement, got {:.2}%",
            result.overall_improvement_percentage
        );

        // Verify improvements list is not empty
        prop_assert!(
            !result.improvements.is_empty(),
            "Should have improvements for faster functions"
        );
    }

    /// Property: Baseline Comparison with Regressions
    /// For any baseline and degraded analysis (slower execution), comparison should show regressions
    #[test]
    fn prop_baseline_comparison_with_regressions(
        baseline_analysis in analysis_result_strategy()
    ) {
        let manager = ConcreteBaselineManager::new();

        // Create baseline
        let baseline = workspace_tools::infrastructure::profiling::models::BaselineMetrics {
            id: "test-baseline".to_string(),
            timestamp: Utc::now(),
            system_config: SystemConfig {
                cpu_model: "Intel Core i7".to_string(),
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
            function_metrics: baseline_analysis.function_metrics.clone(),
            total_execution_time: baseline_analysis.total_execution_time,
        };

        // Create degraded analysis (50% slower)
        let mut degraded_analysis = baseline_analysis.clone();
        for metric in &mut degraded_analysis.function_metrics {
            metric.cpu_time_ms *= 1.5;
        }
        degraded_analysis.total_execution_time = Duration::from_secs_f64(
            baseline_analysis.total_execution_time.as_secs_f64() * 1.5
        );

        // Compare
        let result = manager.compare_baseline(&degraded_analysis, &baseline)
            .expect("comparison failed");

        // Verify regressions detected
        prop_assert!(
            result.overall_improvement_percentage < -40.0,
            "Should detect ~-50% regression, got {:.2}%",
            result.overall_improvement_percentage
        );

        // Verify regressions list is not empty
        prop_assert!(
            !result.regressions.is_empty(),
            "Should have regressions for slower functions"
        );
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_baseline_manager_creation() {
        let _manager = ConcreteBaselineManager::new();
        // Manager created successfully
    }

    #[test]
    fn test_baseline_manager_default() {
        let _manager = ConcreteBaselineManager::default();
        // Manager created successfully with default settings
    }

    #[test]
    fn test_generate_baseline_id() {
        let id1 = ConcreteBaselineManager::generate_baseline_id();
        let id2 = ConcreteBaselineManager::generate_baseline_id();

        assert!(id1.starts_with("baseline-"));
        assert!(id2.starts_with("baseline-"));
        assert_ne!(id1, id2);
    }
}
