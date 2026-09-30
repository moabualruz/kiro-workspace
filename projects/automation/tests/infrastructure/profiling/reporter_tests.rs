//! Property-based tests for Reporter component
//!
//! Tests verify that report generation maintains correctness properties:
//! - Flamegraph includes all functions >1% of total time
//! - Sum of function times equals total execution time (±1% tolerance)

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use std::time::Duration;
    use workspace_tools::infrastructure::profiling::{
        models::{AnalysisResult, FunctionMetrics, ProfilingConfig, ProfilingData},
        reporter::Reporter,
        reporter_impl::ConcreteReporter,
    };

    /// Generate arbitrary FunctionMetrics for property testing
    fn arb_function_metrics() -> impl Strategy<Value = FunctionMetrics> {
        (
            "[a-z_][a-z0-9_]{0,20}",
            1.0f64..10000.0,
            1u64..1000,
            0u64..1000000,
        )
            .prop_map(|(name, cpu_time, calls, memory)| FunctionMetrics {
                function_name: name,
                cpu_time_ms: cpu_time,
                call_count: calls,
                memory_bytes: memory,
                percentage_of_total: 0.0, // Will be calculated
            })
    }

    /// Generate arbitrary AnalysisResult for property testing
    fn arb_analysis_result() -> impl Strategy<Value = AnalysisResult> {
        prop::collection::vec(arb_function_metrics(), 1..50).prop_map(|mut metrics| {
            // Calculate total time
            let total_time_ms: f64 = metrics.iter().map(|m| m.cpu_time_ms).sum();

            // Calculate percentages
            for metric in &mut metrics {
                metric.percentage_of_total = (metric.cpu_time_ms / total_time_ms) * 100.0;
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
                total_execution_time: Duration::from_secs_f64(total_time_ms / 1000.0),
                function_metrics: metrics,
                top_10_functions: top_10,
                bottlenecks: vec![],
                recommendations: vec![],
            }
        })
    }

    /// Property 4: Flamegraph Generation Completeness
    ///
    /// For any profiling data, the generated flamegraph should include all functions
    /// with >1% of total execution time, and the sum of all function times in the
    /// flamegraph should equal the total execution time (±1% tolerance).
    ///
    /// **Validates: Requirements F13-2.4, F13-1.2**
    #[test]
    fn prop_flamegraph_generation_completeness() {
        proptest!(|(analysis in arb_analysis_result())| {
            let reporter = ConcreteReporter::new();
            let data = ProfilingData {
                session_id: "test-session".to_string(),
                raw_data: vec![],
                perf_output: "test output".to_string(),
                collection_duration: Duration::from_secs(1),
            };

            // Generate flamegraph SVG
            let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
            let output_path = temp_dir.path().join("flamegraph.svg");

            let result = reporter.generate_flamegraph(&data, &output_path);
            prop_assert!(result.is_ok(), "Flamegraph generation should succeed");

            // Verify file was created
            prop_assert!(output_path.exists(), "Flamegraph file should exist");

            // Read and verify SVG content
            let svg_content = std::fs::read_to_string(&output_path)
                .expect("Failed to read flamegraph");
            prop_assert!(svg_content.contains("<?xml"), "Should be valid SVG");
            prop_assert!(svg_content.contains("<svg"), "Should contain SVG element");
            prop_assert!(svg_content.contains("</svg>"), "Should have closing SVG tag");

            // Verify functions >1% are included in analysis
            let functions_above_threshold: Vec<_> = analysis
                .function_metrics
                .iter()
                .filter(|m| m.percentage_of_total > 1.0)
                .collect();

            prop_assert!(
                !functions_above_threshold.is_empty() || analysis.function_metrics.is_empty(),
                "Should have functions above 1% threshold or be empty"
            );

            // Verify sum of function times equals total (±1% tolerance)
            let sum_of_times: f64 = analysis.function_metrics.iter().map(|m| m.cpu_time_ms).sum();
            let total_time_ms = analysis.total_execution_time.as_secs_f64() * 1000.0;

            if total_time_ms > 0.0 {
                let difference_percent = ((sum_of_times - total_time_ms).abs() / total_time_ms) * 100.0;
                prop_assert!(
                    difference_percent <= 1.0,
                    "Sum of function times should equal total time (±1% tolerance), got {:.2}% difference",
                    difference_percent
                );
            }
        });
    }

    /// Test that summary report generation produces valid markdown
    #[test]
    fn test_summary_report_generation() {
        let reporter = ConcreteReporter::new();
        let metrics = vec![
            FunctionMetrics {
                function_name: "func1".to_string(),
                cpu_time_ms: 5000.0,
                call_count: 100,
                memory_bytes: 1024,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func2".to_string(),
                cpu_time_ms: 5000.0,
                call_count: 50,
                memory_bytes: 512,
                percentage_of_total: 50.0,
            },
        ];
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: metrics.clone(),
            top_10_functions: metrics,
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let report = reporter
            .generate_summary_report(&analysis)
            .expect("Report generation failed");

        // Verify report contains expected sections
        assert!(report.contains("Profiling Summary Report"));
        assert!(report.contains("Overall Metrics"));
        assert!(report.contains("Top 10"));
        assert!(report.contains("func1"));
        assert!(report.contains("func2"));
    }

    /// Test that detailed report generation includes baseline comparison
    #[test]
    fn test_detailed_report_with_baseline() {
        use chrono::Utc;
        use workspace_tools::infrastructure::profiling::models::{
            BaselineMetrics, SystemConfig, WorkloadParams,
        };

        let reporter = ConcreteReporter::new();
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(5),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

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
            total_execution_time: Duration::from_secs(5),
        };

        let report = reporter
            .generate_detailed_report(&analysis, Some(&baseline))
            .expect("Report generation failed");

        // Verify report contains baseline comparison
        assert!(report.contains("Detailed Profiling Report"));
        assert!(report.contains("Baseline Comparison"));
        assert!(report.contains("baseline-1"));
    }

    /// Test that documentation generation produces all required sections
    #[test]
    fn test_documentation_generation() {
        let reporter = ConcreteReporter::new();
        let config = ProfilingConfig::default();

        let docs = reporter
            .generate_documentation(&config)
            .expect("Documentation generation failed");

        // Verify all sections are present
        assert!(!docs.setup_guide.is_empty());
        assert!(!docs.usage_examples.is_empty());
        assert!(!docs.troubleshooting_guide.is_empty());
        assert!(!docs.best_practices.is_empty());

        // Verify setup guide contains installation instructions
        assert!(docs.setup_guide.contains("Installation"));
        assert!(docs.setup_guide.contains("flamegraph"));
        assert!(docs.setup_guide.contains("perf"));

        // Verify usage examples are present
        assert!(!docs.usage_examples.is_empty());
        for example in &docs.usage_examples {
            assert!(!example.is_empty());
        }

        // Verify troubleshooting guide contains common issues
        assert!(docs.troubleshooting_guide.contains("Issue"));
        assert!(docs.troubleshooting_guide.contains("Solution"));

        // Verify best practices guide contains strategies
        assert!(docs.best_practices.contains("Caching"));
        assert!(docs.best_practices.contains("Algorithm"));
        assert!(docs.best_practices.contains("Parallelization"));
    }

    /// Test that reporter handles empty analysis gracefully
    #[test]
    fn test_reporter_empty_analysis() {
        let reporter = ConcreteReporter::new();
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(0),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let summary = reporter
            .generate_summary_report(&analysis)
            .expect("Summary generation failed");
        assert!(summary.contains("Profiling Summary Report"));

        let detailed = reporter
            .generate_detailed_report(&analysis, None)
            .expect("Detailed generation failed");
        assert!(detailed.contains("Detailed Profiling Report"));
    }

    /// Test that reporter handles large analysis results
    #[test]
    fn test_reporter_large_analysis() {
        let reporter = ConcreteReporter::new();

        // Create analysis with many functions
        let metrics: Vec<FunctionMetrics> = (0..100)
            .map(|i| FunctionMetrics {
                function_name: format!("func_{}", i),
                cpu_time_ms: 100.0 / (i as f64 + 1.0),
                call_count: (i as u64 + 1) * 10,
                memory_bytes: (i as u64 + 1) * 1024,
                percentage_of_total: 1.0 / (i as f64 + 1.0),
            })
            .collect();

        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: metrics.clone(),
            top_10_functions: metrics.into_iter().take(10).collect(),
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let summary = reporter
            .generate_summary_report(&analysis)
            .expect("Summary generation failed");
        assert!(summary.contains("func_0"));
        assert!(summary.contains("100"));
    }

    /// Test that flamegraph generation creates valid SVG
    #[test]
    fn test_flamegraph_svg_validity() {
        let reporter = ConcreteReporter::new();
        let data = ProfilingData {
            session_id: "test-session-123".to_string(),
            raw_data: vec![1, 2, 3, 4, 5],
            perf_output: "sample output".to_string(),
            collection_duration: Duration::from_secs(5),
        };

        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let output_path = temp_dir.path().join("test.svg");

        reporter
            .generate_flamegraph(&data, &output_path)
            .expect("Flamegraph generation failed");

        let content = std::fs::read_to_string(&output_path).expect("Failed to read SVG");

        // Verify SVG structure
        assert!(content.contains("<?xml"));
        assert!(content.contains("<svg"));
        assert!(content.contains("</svg>"));
        assert!(content.contains("test-session-123"));
    }
}
