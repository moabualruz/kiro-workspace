//! Property-based tests for Analyzer component
//!
//! This module contains property-based tests for bottleneck identification
//! and top-10 functions ranking using proptest.

use proptest::prelude::*;
use std::time::Duration;

use workspace_tools::infrastructure::profiling::analyzer::Analyzer;
use workspace_tools::infrastructure::profiling::analyzer_impl::ConcreteAnalyzer;
use workspace_tools::infrastructure::profiling::models::{FunctionMetrics, ProfilingData};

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

/// Strategy for generating profiling data
fn profiling_data_strategy() -> impl Strategy<Value = ProfilingData> {
    (
        "[a-z0-9]{8}",
        prop::collection::vec(function_metrics_strategy(), 1..50),
    )
        .prop_map(|(session_id, metrics)| {
            let mut perf_output = String::new();
            for metric in metrics {
                perf_output.push_str(&format!(
                    "{} {}\n",
                    metric.cpu_time_ms, metric.function_name
                ));
            }

            ProfilingData {
                session_id,
                raw_data: vec![],
                perf_output,
                collection_duration: Duration::from_secs(5),
            }
        })
}

proptest! {
    /// Property 2: Bottleneck Threshold Consistency
    /// **Feature: f13-profiling, Property 2: Bottleneck Threshold Consistency**
    /// **Validates: Requirements F13-3.1, F13-3.2**
    ///
    /// For any profiling data, all identified bottlenecks (functions consuming >5% of total time)
    /// should be correctly flagged, and the sum of bottleneck percentages should be ≥50% of total
    /// execution time.
    #[test]
    fn prop_bottleneck_threshold_consistency(
        mut metrics in prop::collection::vec(function_metrics_strategy(), 5..20)
    ) {
        let analyzer = ConcreteAnalyzer::with_threshold(5.0);

        // Calculate total CPU time
        let total_cpu_time: f64 = metrics.iter().map(|m| m.cpu_time_ms).sum();

        // Calculate percentages
        for metric in &mut metrics {
            metric.percentage_of_total = (metric.cpu_time_ms / total_cpu_time) * 100.0;
        }

        // Identify bottlenecks
        let bottlenecks = analyzer.identify_bottlenecks(&metrics);

        // Verify all bottlenecks are above threshold
        for bottleneck in &bottlenecks {
            prop_assert!(bottleneck.cpu_percentage > 5.0 - 0.01,
                "Bottleneck {} has percentage {:.2}% which is not > 5%",
                bottleneck.function_name, bottleneck.cpu_percentage);
        }

        // Verify sum of bottlenecks is >= 50%
        let bottleneck_sum: f64 = bottlenecks.iter().map(|b| b.cpu_percentage).sum();
        prop_assert!(bottleneck_sum >= 50.0 - 0.1,
            "Bottleneck sum {:.2}% is less than 50%", bottleneck_sum);
    }

    /// Property 3: Top-10 Functions Ordering
    /// **Feature: f13-profiling, Property 3: Top-10 Functions Ordering**
    /// **Validates: Requirements F13-2.3**
    ///
    /// For any profiling analysis, the top 10 most time-consuming functions should be ordered
    /// by CPU time in descending order, with each function consuming ≥ the time of the next function.
    #[test]
    fn prop_top_10_functions_ordering(
        metrics in prop::collection::vec(function_metrics_strategy(), 10..50)
    ) {
        let analyzer = ConcreteAnalyzer::new();

        // Get top 10 functions
        let top_10 = analyzer.get_top_10(&metrics);

        // Verify ordering is descending
        for i in 0..top_10.len() - 1 {
            prop_assert!(
                top_10[i].cpu_time_ms >= top_10[i + 1].cpu_time_ms - 0.01,
                "Top-10 ordering violated: {} ({:.2}ms) < {} ({:.2}ms)",
                top_10[i].function_name,
                top_10[i].cpu_time_ms,
                top_10[i + 1].function_name,
                top_10[i + 1].cpu_time_ms
            );
        }

        // Verify we got at most 10 functions
        prop_assert!(top_10.len() <= 10, "Top-10 returned {} functions", top_10.len());
    }

    /// Property 5: Bottleneck Call Chain Validity
    /// **Feature: f13-profiling, Property 5: Bottleneck Call Chain Validity**
    /// **Validates: Requirements F13-3.3**
    ///
    /// For any identified bottleneck, the documented call chain should represent a valid
    /// execution path from the workflow entry point to the bottleneck function.
    #[test]
    fn prop_bottleneck_call_chain_validity(
        mut metrics in prop::collection::vec(function_metrics_strategy(), 5..20)
    ) {
        let analyzer = ConcreteAnalyzer::with_threshold(5.0);

        // Calculate total CPU time
        let total_cpu_time: f64 = metrics.iter().map(|m| m.cpu_time_ms).sum();

        // Calculate percentages
        for metric in &mut metrics {
            metric.percentage_of_total = (metric.cpu_time_ms / total_cpu_time) * 100.0;
        }

        // Identify bottlenecks
        let bottlenecks = analyzer.identify_bottlenecks(&metrics);

        // Verify each bottleneck has a valid call chain
        for bottleneck in &bottlenecks {
            // Call chain should not be empty
            prop_assert!(!bottleneck.call_chain.is_empty(),
                "Bottleneck {} has empty call chain", bottleneck.function_name);

            // Call chain should end with the bottleneck function name
            prop_assert_eq!(
                bottleneck.call_chain.last().unwrap(),
                &bottleneck.function_name,
                "Call chain for {} does not end with function name",
                bottleneck.function_name
            );

            // All functions in call chain should be valid identifiers
            for func in &bottleneck.call_chain {
                prop_assert!(!func.is_empty(), "Empty function name in call chain");
            }
        }
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;
    use std::time::Duration;
    use workspace_tools::infrastructure::profiling::analyzer::Analyzer;
    use workspace_tools::infrastructure::profiling::analyzer_impl::ConcreteAnalyzer;
    use workspace_tools::infrastructure::profiling::models::{FunctionMetrics, ProfilingData};

    #[test]
    fn test_bottleneck_identification_with_various_thresholds() {
        let metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 50.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 25.0,
            },
            FunctionMetrics {
                function_name: "func_c".to_string(),
                cpu_time_ms: 30.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 15.0,
            },
            FunctionMetrics {
                function_name: "func_d".to_string(),
                cpu_time_ms: 20.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 10.0,
            },
        ];

        // Test with 5% threshold
        let analyzer = ConcreteAnalyzer::with_threshold(5.0);
        let bottlenecks = analyzer.identify_bottlenecks(&metrics);
        assert_eq!(bottlenecks.len(), 4);

        // Test with 15% threshold (should only get func_a and func_b, not func_c which is exactly 15%)
        let analyzer = ConcreteAnalyzer::with_threshold(15.0);
        let bottlenecks = analyzer.identify_bottlenecks(&metrics);
        assert_eq!(bottlenecks.len(), 2);

        // Test with 30% threshold
        let analyzer = ConcreteAnalyzer::with_threshold(30.0);
        let bottlenecks = analyzer.identify_bottlenecks(&metrics);
        assert_eq!(bottlenecks.len(), 1);
    }

    #[test]
    fn test_top_10_ranking_with_edge_cases() {
        let analyzer = ConcreteAnalyzer::new();

        // Test with fewer than 10 functions
        let metrics = vec![
            FunctionMetrics {
                function_name: "func_1".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            },
            FunctionMetrics {
                function_name: "func_2".to_string(),
                cpu_time_ms: 50.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            },
            FunctionMetrics {
                function_name: "func_3".to_string(),
                cpu_time_ms: 25.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            },
        ];

        let top_10 = analyzer.get_top_10(&metrics);
        assert_eq!(top_10.len(), 3);
        assert_eq!(top_10[0].function_name, "func_1");
        assert_eq!(top_10[1].function_name, "func_2");
        assert_eq!(top_10[2].function_name, "func_3");
    }

    #[test]
    fn test_recommendation_generation_for_different_bottleneck_types() {
        let analyzer = ConcreteAnalyzer::new();

        // High CPU bottleneck
        let high_cpu_bottleneck = workspace_tools::infrastructure::profiling::models::Bottleneck {
            function_name: "high_cpu_func".to_string(),
            cpu_percentage: 40.0,
            call_chain: vec!["main".to_string(), "high_cpu_func".to_string()],
            optimization_suggestions: vec![],
        };

        let recommendations = analyzer.generate_recommendations(&high_cpu_bottleneck);
        assert!(!recommendations.is_empty());
        assert!(recommendations.iter().any(|r| r.strategy == workspace_tools::infrastructure::profiling::models::OptimizationStrategy::AlgorithmImprovement));

        // Medium CPU bottleneck
        let medium_cpu_bottleneck =
            workspace_tools::infrastructure::profiling::models::Bottleneck {
                function_name: "medium_cpu_func".to_string(),
                cpu_percentage: 18.0,
                call_chain: vec!["main".to_string(), "medium_cpu_func".to_string()],
                optimization_suggestions: vec![],
            };

        let recommendations = analyzer.generate_recommendations(&medium_cpu_bottleneck);
        assert!(!recommendations.is_empty());
        assert!(recommendations.iter().any(|r| r.strategy
            == workspace_tools::infrastructure::profiling::models::OptimizationStrategy::Caching));

        // Low CPU bottleneck
        let low_cpu_bottleneck = workspace_tools::infrastructure::profiling::models::Bottleneck {
            function_name: "low_cpu_func".to_string(),
            cpu_percentage: 7.0,
            call_chain: vec!["main".to_string(), "low_cpu_func".to_string()],
            optimization_suggestions: vec![],
        };

        let recommendations = analyzer.generate_recommendations(&low_cpu_bottleneck);
        assert!(!recommendations.is_empty());
        assert!(recommendations.iter().any(|r| r.strategy
            == workspace_tools::infrastructure::profiling::models::OptimizationStrategy::MemoryOptimization));
    }

    #[test]
    fn test_analyze_with_sample_profiling_data() {
        let analyzer = ConcreteAnalyzer::new();
        let perf_output =
            "100.0 function_a\n80.0 function_b\n60.0 function_c\n40.0 function_d\n20.0 function_e";
        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![],
            perf_output: perf_output.to_string(),
            collection_duration: Duration::from_secs(5),
        };

        let result = analyzer.analyze(&data).expect("analysis failed");

        assert_eq!(result.function_metrics.len(), 5);
        assert_eq!(result.top_10_functions.len(), 5);
        assert!(!result.bottlenecks.is_empty());
        assert!(!result.recommendations.is_empty());
    }
}
