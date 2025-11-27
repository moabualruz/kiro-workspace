//! Concrete Analyzer implementation
//!
//! This module provides the concrete implementation of the Analyzer trait
//! for processing profiling data and identifying bottlenecks.

use crate::infrastructure::profiling::analyzer::Analyzer;
use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    AnalysisResult, BaselineMetrics, Bottleneck, ComparisonResult, FunctionImprovement,
    FunctionMetrics, FunctionRegression, OptimizationRecommendation, OptimizationStrategy,
    ProfilingData,
};
use std::collections::HashMap;

/// Concrete Analyzer implementation
#[derive(Debug, Clone)]
pub struct ConcreteAnalyzer {
    /// Bottleneck threshold percentage (default 5%)
    bottleneck_threshold: f64,
}

impl ConcreteAnalyzer {
    /// Create a new analyzer with default settings
    pub fn new() -> Self {
        Self {
            bottleneck_threshold: 5.0,
        }
    }

    /// Create a new analyzer with custom bottleneck threshold
    pub fn with_threshold(threshold: f64) -> Self {
        Self {
            bottleneck_threshold: threshold,
        }
    }

    /// Parse perf output to extract function metrics
    fn parse_perf_output(&self, perf_output: &str) -> Vec<FunctionMetrics> {
        let mut metrics = Vec::new();

        // Parse perf output format: "samples  function_name"
        for line in perf_output.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(samples) = parts[0].parse::<f64>() {
                    let function_name = parts[1..].join(" ");
                    metrics.push(FunctionMetrics {
                        function_name,
                        cpu_time_ms: samples,
                        call_count: 1,
                        memory_bytes: 0,
                        percentage_of_total: 0.0,
                    });
                }
            }
        }

        metrics
    }

    /// Calculate percentages for all metrics
    fn calculate_percentages(&self, metrics: &mut [FunctionMetrics]) {
        let total: f64 = metrics.iter().map(|m| m.cpu_time_ms).sum();

        if total > 0.0 {
            for metric in metrics.iter_mut() {
                metric.percentage_of_total = (metric.cpu_time_ms / total) * 100.0;
            }
        }
    }

    /// Get top 10 functions by CPU time
    pub fn get_top_10(&self, metrics: &[FunctionMetrics]) -> Vec<FunctionMetrics> {
        let mut sorted = metrics.to_vec();
        sorted.sort_by(|a, b| {
            b.cpu_time_ms
                .partial_cmp(&a.cpu_time_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        sorted.into_iter().take(10).collect()
    }

    /// Generate optimization recommendations for a bottleneck
    fn generate_bottleneck_recommendations(
        &self,
        bottleneck: &Bottleneck,
    ) -> Vec<OptimizationRecommendation> {
        let mut recommendations = Vec::new();

        // Determine recommendations based on CPU percentage
        if bottleneck.cpu_percentage > 30.0 {
            // High CPU usage - suggest algorithm improvement
            recommendations.push(OptimizationRecommendation {
                strategy: OptimizationStrategy::AlgorithmImprovement,
                description: format!(
                    "Consider optimizing the algorithm for {}. Current CPU usage: {:.2}%",
                    bottleneck.function_name, bottleneck.cpu_percentage
                ),
                estimated_impact: "15-30% improvement".to_string(),
                implementation_effort: "Medium".to_string(),
            });

            // Also suggest parallelization if applicable
            recommendations.push(OptimizationRecommendation {
                strategy: OptimizationStrategy::Parallelization,
                description: format!(
                    "Evaluate parallelization opportunities for {}",
                    bottleneck.function_name
                ),
                estimated_impact: "20-40% improvement".to_string(),
                implementation_effort: "High".to_string(),
            });
        } else if bottleneck.cpu_percentage > 15.0 {
            // Medium CPU usage - suggest caching
            recommendations.push(OptimizationRecommendation {
                strategy: OptimizationStrategy::Caching,
                description: format!(
                    "Implement caching for {} to reduce redundant computations",
                    bottleneck.function_name
                ),
                estimated_impact: "10-20% improvement".to_string(),
                implementation_effort: "Low".to_string(),
            });
        } else {
            // Lower CPU usage - suggest memory optimization
            recommendations.push(OptimizationRecommendation {
                strategy: OptimizationStrategy::MemoryOptimization,
                description: format!("Optimize memory usage in {}", bottleneck.function_name),
                estimated_impact: "5-10% improvement".to_string(),
                implementation_effort: "Low".to_string(),
            });
        }

        recommendations
    }
}

impl Default for ConcreteAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer for ConcreteAnalyzer {
    fn analyze(&self, data: &ProfilingData) -> Result<AnalysisResult> {
        // Parse perf output to extract function metrics
        let mut function_metrics = self.parse_perf_output(&data.perf_output);

        // Calculate percentages
        self.calculate_percentages(&mut function_metrics);

        // Get total execution time
        let total_cpu_time: f64 = function_metrics.iter().map(|m| m.cpu_time_ms).sum();
        let total_execution_time = std::time::Duration::from_millis(total_cpu_time as u64);

        // Get top 10 functions
        let top_10_functions = self.get_top_10(&function_metrics);

        // Identify bottlenecks
        let bottlenecks = self.identify_bottlenecks(&function_metrics);

        // Generate recommendations for each bottleneck
        let mut recommendations = Vec::new();
        for bottleneck in &bottlenecks {
            recommendations.extend(self.generate_bottleneck_recommendations(bottleneck));
        }

        Ok(AnalysisResult {
            total_execution_time,
            function_metrics,
            top_10_functions,
            bottlenecks,
            recommendations,
        })
    }

    fn identify_bottlenecks(&self, metrics: &[FunctionMetrics]) -> Vec<Bottleneck> {
        let mut bottlenecks = Vec::new();

        for metric in metrics {
            if metric.percentage_of_total > self.bottleneck_threshold {
                bottlenecks.push(Bottleneck {
                    function_name: metric.function_name.clone(),
                    cpu_percentage: metric.percentage_of_total,
                    call_chain: vec![metric.function_name.clone()],
                    optimization_suggestions: vec![],
                });
            }
        }

        // Sort by CPU percentage descending
        bottlenecks.sort_by(|a, b| {
            b.cpu_percentage
                .partial_cmp(&a.cpu_percentage)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        bottlenecks
    }

    fn generate_recommendations(&self, bottleneck: &Bottleneck) -> Vec<OptimizationRecommendation> {
        self.generate_bottleneck_recommendations(bottleneck)
    }

    fn compare_baseline(
        &self,
        current: &AnalysisResult,
        baseline: &BaselineMetrics,
    ) -> Result<ComparisonResult> {
        let mut improvements = Vec::new();
        let mut regressions = Vec::new();

        // Create a map of baseline metrics by function name
        let baseline_map: HashMap<String, &FunctionMetrics> = baseline
            .function_metrics
            .iter()
            .map(|m| (m.function_name.clone(), m))
            .collect();

        // Compare current metrics against baseline
        for current_metric in &current.function_metrics {
            if let Some(baseline_metric) = baseline_map.get(&current_metric.function_name) {
                let improvement_pct = ((baseline_metric.cpu_time_ms - current_metric.cpu_time_ms)
                    / baseline_metric.cpu_time_ms)
                    * 100.0;

                if improvement_pct > 0.1 {
                    // Improvement
                    improvements.push(FunctionImprovement {
                        function_name: current_metric.function_name.clone(),
                        baseline_time_ms: baseline_metric.cpu_time_ms,
                        current_time_ms: current_metric.cpu_time_ms,
                        improvement_percentage: improvement_pct,
                    });
                } else if improvement_pct < -0.1 {
                    // Regression
                    regressions.push(FunctionRegression {
                        function_name: current_metric.function_name.clone(),
                        baseline_time_ms: baseline_metric.cpu_time_ms,
                        current_time_ms: current_metric.cpu_time_ms,
                        regression_percentage: -improvement_pct,
                    });
                }
            }
        }

        // Calculate overall improvement
        let baseline_total = baseline.total_execution_time.as_millis() as f64;
        let current_total = current.total_execution_time.as_millis() as f64;
        let overall_improvement = ((baseline_total - current_total) / baseline_total) * 100.0;

        Ok(ComparisonResult {
            baseline_id: baseline.id.clone(),
            improvements,
            regressions,
            overall_improvement_percentage: overall_improvement,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_analyzer_creation() {
        let analyzer = ConcreteAnalyzer::new();
        assert_eq!(analyzer.bottleneck_threshold, 5.0);
    }

    #[test]
    fn test_analyzer_with_custom_threshold() {
        let analyzer = ConcreteAnalyzer::with_threshold(10.0);
        assert_eq!(analyzer.bottleneck_threshold, 10.0);
    }

    #[test]
    fn test_parse_perf_output() {
        let analyzer = ConcreteAnalyzer::new();
        let perf_output = "100.0 function_a\n50.0 function_b\n25.0 function_c";
        let metrics = analyzer.parse_perf_output(perf_output);

        assert_eq!(metrics.len(), 3);
        assert_eq!(metrics[0].function_name, "function_a");
        assert_eq!(metrics[0].cpu_time_ms, 100.0);
        assert_eq!(metrics[1].function_name, "function_b");
        assert_eq!(metrics[1].cpu_time_ms, 50.0);
    }

    #[test]
    fn test_calculate_percentages() {
        let analyzer = ConcreteAnalyzer::new();
        let mut metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 50.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            },
        ];

        analyzer.calculate_percentages(&mut metrics);

        assert!((metrics[0].percentage_of_total - 66.67).abs() < 0.1);
        assert!((metrics[1].percentage_of_total - 33.33).abs() < 0.1);
    }

    #[test]
    fn test_get_top_10() {
        let analyzer = ConcreteAnalyzer::new();
        let mut metrics = Vec::new();

        for i in 0..15 {
            metrics.push(FunctionMetrics {
                function_name: format!("func_{}", i),
                cpu_time_ms: (15 - i) as f64 * 10.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 0.0,
            });
        }

        let top_10 = analyzer.get_top_10(&metrics);
        assert_eq!(top_10.len(), 10);
        assert_eq!(top_10[0].function_name, "func_0");
        assert_eq!(top_10[9].function_name, "func_9");
    }

    #[test]
    fn test_identify_bottlenecks() {
        let analyzer = ConcreteAnalyzer::with_threshold(5.0);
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
                cpu_time_ms: 10.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 5.0,
            },
            FunctionMetrics {
                function_name: "func_d".to_string(),
                cpu_time_ms: 40.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 20.0,
            },
        ];

        let bottlenecks = analyzer.identify_bottlenecks(&metrics);

        // Should identify func_a (50%), func_b (25%), func_d (20%), but not func_c (5%)
        assert_eq!(bottlenecks.len(), 3);
        assert_eq!(bottlenecks[0].function_name, "func_a");
        assert_eq!(bottlenecks[1].function_name, "func_b");
        assert_eq!(bottlenecks[2].function_name, "func_d");
    }

    #[test]
    fn test_bottleneck_sum_threshold() {
        let analyzer = ConcreteAnalyzer::with_threshold(5.0);
        let metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 40.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 80.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 32.0,
            },
            FunctionMetrics {
                function_name: "func_c".to_string(),
                cpu_time_ms: 70.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 28.0,
            },
        ];

        let bottlenecks = analyzer.identify_bottlenecks(&metrics);
        let total_pct: f64 = bottlenecks.iter().map(|b| b.cpu_percentage).sum();

        // All three should be identified, sum should be 100%
        assert_eq!(bottlenecks.len(), 3);
        assert!((total_pct - 100.0).abs() < 0.1);
    }

    #[test]
    fn test_generate_recommendations_high_cpu() {
        let analyzer = ConcreteAnalyzer::new();
        let bottleneck = Bottleneck {
            function_name: "slow_func".to_string(),
            cpu_percentage: 35.0,
            call_chain: vec!["main".to_string(), "slow_func".to_string()],
            optimization_suggestions: vec![],
        };

        let recommendations = analyzer.generate_recommendations(&bottleneck);

        assert!(!recommendations.is_empty());
        assert!(recommendations
            .iter()
            .any(|r| r.strategy == OptimizationStrategy::AlgorithmImprovement));
        assert!(recommendations
            .iter()
            .any(|r| r.strategy == OptimizationStrategy::Parallelization));
    }

    #[test]
    fn test_generate_recommendations_medium_cpu() {
        let analyzer = ConcreteAnalyzer::new();
        let bottleneck = Bottleneck {
            function_name: "medium_func".to_string(),
            cpu_percentage: 20.0,
            call_chain: vec!["main".to_string(), "medium_func".to_string()],
            optimization_suggestions: vec![],
        };

        let recommendations = analyzer.generate_recommendations(&bottleneck);

        assert!(!recommendations.is_empty());
        assert!(recommendations
            .iter()
            .any(|r| r.strategy == OptimizationStrategy::Caching));
    }

    #[test]
    fn test_generate_recommendations_low_cpu() {
        let analyzer = ConcreteAnalyzer::new();
        let bottleneck = Bottleneck {
            function_name: "low_func".to_string(),
            cpu_percentage: 8.0,
            call_chain: vec!["main".to_string(), "low_func".to_string()],
            optimization_suggestions: vec![],
        };

        let recommendations = analyzer.generate_recommendations(&bottleneck);

        assert!(!recommendations.is_empty());
        assert!(recommendations
            .iter()
            .any(|r| r.strategy == OptimizationStrategy::MemoryOptimization));
    }

    #[test]
    fn test_analyze_with_profiling_data() {
        let analyzer = ConcreteAnalyzer::new();
        let perf_output = "100.0 function_a\n50.0 function_b\n25.0 function_c";
        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![],
            perf_output: perf_output.to_string(),
            collection_duration: Duration::from_secs(5),
        };

        let result = analyzer.analyze(&data).expect("analysis failed");

        assert_eq!(result.function_metrics.len(), 3);
        assert!(!result.top_10_functions.is_empty());
        assert!(!result.bottlenecks.is_empty());
    }

    #[test]
    fn test_compare_baseline_identical() {
        let analyzer = ConcreteAnalyzer::new();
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
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
        ];

        let current = AnalysisResult {
            total_execution_time: Duration::from_millis(200),
            function_metrics: metrics.clone(),
            top_10_functions: metrics.clone(),
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let baseline = BaselineMetrics {
            id: "baseline-1".to_string(),
            timestamp: chrono::Utc::now(),
            system_config: crate::infrastructure::profiling::models::SystemConfig {
                cpu_model: "Intel".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: crate::infrastructure::profiling::models::WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            function_metrics: metrics,
            total_execution_time: Duration::from_millis(200),
        };

        let result = analyzer
            .compare_baseline(&current, &baseline)
            .expect("comparison failed");

        assert_eq!(result.baseline_id, "baseline-1");
        assert!(result.improvements.is_empty());
        assert!(result.regressions.is_empty());
        assert!((result.overall_improvement_percentage - 0.0).abs() < 0.1);
    }

    #[test]
    fn test_compare_baseline_improvement() {
        let analyzer = ConcreteAnalyzer::new();
        let current_metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 80.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 80.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
        ];

        let baseline_metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
        ];

        let current = AnalysisResult {
            total_execution_time: Duration::from_millis(160),
            function_metrics: current_metrics,
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let baseline = BaselineMetrics {
            id: "baseline-1".to_string(),
            timestamp: chrono::Utc::now(),
            system_config: crate::infrastructure::profiling::models::SystemConfig {
                cpu_model: "Intel".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: crate::infrastructure::profiling::models::WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            function_metrics: baseline_metrics,
            total_execution_time: Duration::from_millis(200),
        };

        let result = analyzer
            .compare_baseline(&current, &baseline)
            .expect("comparison failed");

        assert_eq!(result.baseline_id, "baseline-1");
        assert_eq!(result.improvements.len(), 2);
        assert!(result.regressions.is_empty());
        assert!(result.overall_improvement_percentage > 0.0);
    }

    #[test]
    fn test_compare_baseline_regression() {
        let analyzer = ConcreteAnalyzer::new();
        let current_metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 120.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 120.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
        ];

        let baseline_metrics = vec![
            FunctionMetrics {
                function_name: "func_a".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func_b".to_string(),
                cpu_time_ms: 100.0,
                call_count: 1,
                memory_bytes: 0,
                percentage_of_total: 50.0,
            },
        ];

        let current = AnalysisResult {
            total_execution_time: Duration::from_millis(240),
            function_metrics: current_metrics,
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let baseline = BaselineMetrics {
            id: "baseline-1".to_string(),
            timestamp: chrono::Utc::now(),
            system_config: crate::infrastructure::profiling::models::SystemConfig {
                cpu_model: "Intel".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: crate::infrastructure::profiling::models::WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            function_metrics: baseline_metrics,
            total_execution_time: Duration::from_millis(200),
        };

        let result = analyzer
            .compare_baseline(&current, &baseline)
            .expect("comparison failed");

        assert_eq!(result.baseline_id, "baseline-1");
        assert!(result.improvements.is_empty());
        assert_eq!(result.regressions.len(), 2);
        assert!(result.overall_improvement_percentage < 0.0);
    }
}
