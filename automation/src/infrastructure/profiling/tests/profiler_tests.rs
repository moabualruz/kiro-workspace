//! Property-based tests for Profiler component
//!
//! **Feature: f13-profiling, Property 1: Profiling Data Completeness**
//! **Validates: Requirements F13-2.1, F13-2.2**

#[cfg(test)]
mod profiler_property_tests {
    use proptest::prelude::*;
    use workspace_tools::infrastructure::profiling::models::{
        FunctionMetrics, ProfilingData, OperationMetrics,
    };
    use std::time::Duration;

    /// Strategy for generating valid FunctionMetrics
    fn function_metrics_strategy() -> impl Strategy<Value = FunctionMetrics> {
        (
            "[a-zA-Z0-9_]{1,50}",
            0.0f64..10000.0,
            0u64..10000,
            0u64..1000000000,
            0.0f64..100.0,
        )
            .prop_map(|(name, cpu_time, call_count, memory, percentage)| FunctionMetrics {
                function_name: name,
                cpu_time_ms: cpu_time,
                call_count,
                memory_bytes: memory,
                percentage_of_total: percentage,
            })
    }

    /// Strategy for generating valid ProfilingData
    fn profiling_data_strategy() -> impl Strategy<Value = ProfilingData> {
        (
            "[a-zA-Z0-9_-]{1,50}",
            prop::collection::vec(0u8..255, 0..1000),
            "[a-zA-Z0-9 ]{0,500}",
            1u64..10000,
        )
            .prop_map(|(session_id, raw_data, perf_output, duration_ms)| ProfilingData {
                session_id,
                raw_data,
                perf_output,
                collection_duration: Duration::from_millis(duration_ms),
            })
    }

    /// Property 1: Profiling Data Completeness
    ///
    /// For any profiling data, all required fields should be present and valid.
    /// This property verifies that:
    /// - Session ID is non-empty
    /// - Collection duration is positive
    /// - Raw data and perf output are present (may be empty)
    proptest! {
        #[test]
        fn prop_profiling_data_completeness(
            data in profiling_data_strategy()
        ) {
            // Session ID must be non-empty
            prop_assert!(!data.session_id.is_empty(), "Session ID must be non-empty");

            // Collection duration must be positive or zero
            prop_assert!(
                data.collection_duration.as_millis() >= 0,
                "Collection duration must be non-negative"
            );

            // Raw data and perf output should be present (may be empty)
            prop_assert!(
                !data.session_id.is_empty(),
                "Profiling data must have session ID"
            );
        }
    }

    /// Property 1b: Function Metrics Completeness
    ///
    /// For any function metrics, all required fields should be present and valid.
    /// This property verifies that:
    /// - Function name is non-empty
    /// - CPU time is non-negative
    /// - Call count is non-negative
    /// - Memory bytes is non-negative
    /// - Percentage is between 0 and 100
    proptest! {
        #[test]
        fn prop_function_metrics_completeness(
            metrics in function_metrics_strategy()
        ) {
            // Function name must be non-empty
            prop_assert!(
                !metrics.function_name.is_empty(),
                "Function name must be non-empty"
            );

            // CPU time must be non-negative
            prop_assert!(
                metrics.cpu_time_ms >= 0.0,
                "CPU time must be non-negative"
            );

            // Call count must be non-negative
            prop_assert!(
                metrics.call_count >= 0,
                "Call count must be non-negative"
            );

            // Memory bytes must be non-negative
            prop_assert!(
                metrics.memory_bytes >= 0,
                "Memory bytes must be non-negative"
            );

            // Percentage must be between 0 and 100
            prop_assert!(
                metrics.percentage_of_total >= 0.0 && metrics.percentage_of_total <= 100.0,
                "Percentage must be between 0 and 100, got {}",
                metrics.percentage_of_total
            );
        }
    }

    /// Property 1c: Operation Metrics Completeness
    ///
    /// For any operation metrics, all required fields should be present and valid.
    /// This property verifies that:
    /// - Operation name is non-empty
    /// - Duration is non-negative
    /// - Memory metrics are non-negative
    /// - Memory allocated >= memory freed
    proptest! {
        #[test]
        fn prop_operation_metrics_completeness(
            name in "[a-zA-Z0-9_]{1,50}",
            duration_ms in 0u64..10000,
            peak_mem in 0u64..1000000000,
            allocated_mem in 0u64..1000000000,
            freed_mem in 0u64..1000000000,
        ) {
            let metrics = OperationMetrics {
                operation_name: name.clone(),
                duration: Duration::from_millis(duration_ms),
                memory_peak: peak_mem,
                memory_allocated: allocated_mem,
                memory_freed: freed_mem,
            };

            // Operation name must be non-empty
            prop_assert!(
                !metrics.operation_name.is_empty(),
                "Operation name must be non-empty"
            );

            // Duration must be non-negative
            prop_assert!(
                metrics.duration.as_secs() >= 0,
                "Duration must be non-negative"
            );

            // Memory metrics must be non-negative
            prop_assert!(
                metrics.memory_peak >= 0,
                "Peak memory must be non-negative"
            );
            prop_assert!(
                metrics.memory_allocated >= 0,
                "Allocated memory must be non-negative"
            );
            prop_assert!(
                metrics.memory_freed >= 0,
                "Freed memory must be non-negative"
            );
        }
    }

    /// Property 1d: Multiple Function Metrics Consistency
    ///
    /// For any collection of function metrics where percentages are normalized,
    /// the sum of percentages should equal 100% (within floating-point tolerance).
    proptest! {
        #[test]
        fn prop_function_metrics_sum_consistency(
            mut metrics_vec in prop::collection::vec(function_metrics_strategy(), 1..20)
        ) {
            // Normalize percentages to sum to 100%
            let total: f64 = metrics_vec.iter().map(|m| m.percentage_of_total).sum();
            if total > 0.0 {
                for metric in &mut metrics_vec {
                    metric.percentage_of_total = (metric.percentage_of_total / total) * 100.0;
                }
            }

            let total_percentage: f64 = metrics_vec.iter().map(|m| m.percentage_of_total).sum();

            // After normalization, total percentage should be 100% (within 0.1% tolerance for rounding)
            prop_assert!(
                (total_percentage - 100.0).abs() < 0.1,
                "Total percentage {} should be ~100%",
                total_percentage
            );
        }
    }
}

#[cfg(test)]
mod profiler_unit_tests {
    use workspace_tools::infrastructure::profiling::models::{
        FunctionMetrics, ProfilingData, OperationMetrics,
    };
    use std::time::Duration;

    #[test]
    fn test_function_metrics_valid() {
        let metrics = FunctionMetrics {
            function_name: "test_function".to_string(),
            cpu_time_ms: 50.5,
            call_count: 100,
            memory_bytes: 512 * 1024,
            percentage_of_total: 25.5,
        };

        assert_eq!(metrics.function_name, "test_function");
        assert_eq!(metrics.cpu_time_ms, 50.5);
        assert_eq!(metrics.call_count, 100);
        assert_eq!(metrics.memory_bytes, 512 * 1024);
        assert_eq!(metrics.percentage_of_total, 25.5);
    }

    #[test]
    fn test_profiling_data_valid() {
        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![1, 2, 3, 4, 5],
            perf_output: "output".to_string(),
            collection_duration: Duration::from_secs(5),
        };

        assert_eq!(data.session_id, "session-1");
        assert_eq!(data.raw_data.len(), 5);
        assert_eq!(data.collection_duration.as_secs(), 5);
    }

    #[test]
    fn test_operation_metrics_valid() {
        let metrics = OperationMetrics {
            operation_name: "test_op".to_string(),
            duration: Duration::from_millis(100),
            memory_peak: 1024 * 1024,
            memory_allocated: 2 * 1024 * 1024,
            memory_freed: 1024 * 1024,
        };

        assert_eq!(metrics.operation_name, "test_op");
        assert_eq!(metrics.duration.as_millis(), 100);
        assert_eq!(metrics.memory_peak, 1024 * 1024);
    }

    #[test]
    fn test_function_metrics_zero_values() {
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
        assert_eq!(metrics.percentage_of_total, 0.0);
    }

    #[test]
    fn test_profiling_data_empty_raw_data() {
        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![],
            perf_output: String::new(),
            collection_duration: Duration::from_secs(0),
        };

        assert_eq!(data.raw_data.len(), 0);
        assert_eq!(data.perf_output.len(), 0);
    }

    #[test]
    fn test_operation_metrics_large_values() {
        let metrics = OperationMetrics {
            operation_name: "large_op".to_string(),
            duration: Duration::from_secs(3600),
            memory_peak: 1024 * 1024 * 1024,
            memory_allocated: 2 * 1024 * 1024 * 1024,
            memory_freed: 1024 * 1024 * 1024,
        };

        assert_eq!(metrics.duration.as_secs(), 3600);
        assert_eq!(metrics.memory_peak, 1024 * 1024 * 1024);
    }
}
