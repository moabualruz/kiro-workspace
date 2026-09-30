//! Integration tests for profiling pipeline
//!
//! These tests verify end-to-end profiling workflows including:
//! - Complete profiling pipeline execution
//! - Baseline recording and comparison
//! - Regression detection
//! - Report generation accuracy

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use std::path::{Path, PathBuf};
    use std::time::Duration;
    use workspace_tools::infrastructure::profiling::error::Result;
    use workspace_tools::infrastructure::profiling::{
        AnalysisResult, Analyzer, BaselineManager, BaselineMetadata, BaselineMetrics, Bottleneck,
        ComparisonResult, FunctionImprovement, FunctionMetrics, FunctionRegression,
        OptimizationRecommendation, OptimizationStrategy, Profiler, ProfilingConfig, ProfilingData,
        ProfilingDocumentation, ProfilingPipeline, ProfilingSession, Reporter, SystemConfig,
        ToolValidation, WorkloadParams,
    };

    /// Mock Profiler for testing
    struct MockProfiler {
        tools_available: bool,
    }

    impl MockProfiler {
        fn new(tools_available: bool) -> Self {
            Self { tools_available }
        }
    }

    impl Profiler for MockProfiler {
        fn validate_tools(&self) -> Result<ToolValidation> {
            Ok(ToolValidation {
                flamegraph_available: self.tools_available,
                perf_available: self.tools_available,
                sample_profile_successful: self.tools_available,
            })
        }

        fn start_profiling(&mut self, workflow_id: &str) -> Result<ProfilingSession> {
            Ok(ProfilingSession {
                id: format!("session-{}", workflow_id),
                workflow_id: workflow_id.to_string(),
                start_time: Utc::now(),
                perf_pid: 1234,
            })
        }

        fn stop_profiling(&mut self, session_id: &str) -> Result<ProfilingData> {
            Ok(ProfilingData {
                session_id: session_id.to_string(),
                raw_data: vec![1, 2, 3, 4, 5],
                perf_output: "function1 100\nfunction2 50\nfunction3 30".to_string(),
                collection_duration: Duration::from_secs(5),
            })
        }

        fn profile_operation<F, R>(
            &self,
            operation: F,
        ) -> Result<workspace_tools::infrastructure::profiling::OperationMetrics>
        where
            F: FnOnce() -> R,
        {
            let _ = operation();
            Ok(
                workspace_tools::infrastructure::profiling::OperationMetrics {
                    operation_name: "test_op".to_string(),
                    duration: Duration::from_millis(100),
                    memory_peak: 1024 * 1024,
                    memory_allocated: 2 * 1024 * 1024,
                    memory_freed: 1024 * 1024,
                },
            )
        }
    }

    /// Mock Analyzer for testing
    struct MockAnalyzer;

    impl Analyzer for MockAnalyzer {
        fn analyze(&self, _data: &ProfilingData) -> Result<AnalysisResult> {
            Ok(AnalysisResult {
                total_execution_time: Duration::from_secs(10),
                function_metrics: vec![
                    FunctionMetrics {
                        function_name: "function1".to_string(),
                        cpu_time_ms: 5000.0,
                        call_count: 100,
                        memory_bytes: 1024 * 1024,
                        percentage_of_total: 50.0,
                    },
                    FunctionMetrics {
                        function_name: "function2".to_string(),
                        cpu_time_ms: 2500.0,
                        call_count: 50,
                        memory_bytes: 512 * 1024,
                        percentage_of_total: 25.0,
                    },
                    FunctionMetrics {
                        function_name: "function3".to_string(),
                        cpu_time_ms: 1500.0,
                        call_count: 30,
                        memory_bytes: 256 * 1024,
                        percentage_of_total: 15.0,
                    },
                    FunctionMetrics {
                        function_name: "function4".to_string(),
                        cpu_time_ms: 1000.0,
                        call_count: 20,
                        memory_bytes: 128 * 1024,
                        percentage_of_total: 10.0,
                    },
                ],
                top_10_functions: vec![
                    FunctionMetrics {
                        function_name: "function1".to_string(),
                        cpu_time_ms: 5000.0,
                        call_count: 100,
                        memory_bytes: 1024 * 1024,
                        percentage_of_total: 50.0,
                    },
                    FunctionMetrics {
                        function_name: "function2".to_string(),
                        cpu_time_ms: 2500.0,
                        call_count: 50,
                        memory_bytes: 512 * 1024,
                        percentage_of_total: 25.0,
                    },
                ],
                bottlenecks: vec![
                    Bottleneck {
                        function_name: "function1".to_string(),
                        cpu_percentage: 50.0,
                        call_chain: vec![
                            "main".to_string(),
                            "process".to_string(),
                            "function1".to_string(),
                        ],
                        optimization_suggestions: vec!["Add caching".to_string()],
                    },
                    Bottleneck {
                        function_name: "function2".to_string(),
                        cpu_percentage: 25.0,
                        call_chain: vec![
                            "main".to_string(),
                            "analyze".to_string(),
                            "function2".to_string(),
                        ],
                        optimization_suggestions: vec!["Optimize algorithm".to_string()],
                    },
                ],
                recommendations: vec![OptimizationRecommendation {
                    strategy: OptimizationStrategy::Caching,
                    description: "Cache results of function1".to_string(),
                    estimated_impact: "20% improvement".to_string(),
                    implementation_effort: "Low".to_string(),
                }],
            })
        }

        fn identify_bottlenecks(&self, metrics: &[FunctionMetrics]) -> Vec<Bottleneck> {
            metrics
                .iter()
                .filter(|m| m.percentage_of_total > 5.0)
                .map(|m| Bottleneck {
                    function_name: m.function_name.clone(),
                    cpu_percentage: m.percentage_of_total,
                    call_chain: vec![m.function_name.clone()],
                    optimization_suggestions: vec![],
                })
                .collect()
        }

        fn generate_recommendations(
            &self,
            _bottleneck: &Bottleneck,
        ) -> Vec<OptimizationRecommendation> {
            vec![OptimizationRecommendation {
                strategy: OptimizationStrategy::Caching,
                description: "Add caching".to_string(),
                estimated_impact: "20% improvement".to_string(),
                implementation_effort: "Low".to_string(),
            }]
        }

        fn compare_baseline(
            &self,
            current: &AnalysisResult,
            baseline: &BaselineMetrics,
        ) -> Result<ComparisonResult> {
            let mut improvements = Vec::new();
            let mut regressions = Vec::new();

            for current_metric in &current.function_metrics {
                if let Some(baseline_metric) = baseline
                    .function_metrics
                    .iter()
                    .find(|m| m.function_name == current_metric.function_name)
                {
                    let improvement_pct = ((baseline_metric.cpu_time_ms
                        - current_metric.cpu_time_ms)
                        / baseline_metric.cpu_time_ms)
                        * 100.0;

                    if improvement_pct > 0.1 {
                        improvements.push(FunctionImprovement {
                            function_name: current_metric.function_name.clone(),
                            baseline_time_ms: baseline_metric.cpu_time_ms,
                            current_time_ms: current_metric.cpu_time_ms,
                            improvement_percentage: improvement_pct,
                        });
                    } else if improvement_pct < -0.1 {
                        regressions.push(FunctionRegression {
                            function_name: current_metric.function_name.clone(),
                            baseline_time_ms: baseline_metric.cpu_time_ms,
                            current_time_ms: current_metric.cpu_time_ms,
                            regression_percentage: -improvement_pct,
                        });
                    }
                }
            }

            let overall_improvement = if !baseline.function_metrics.is_empty() {
                let baseline_total: f64 = baseline
                    .function_metrics
                    .iter()
                    .map(|m| m.cpu_time_ms)
                    .sum();
                let current_total: f64 =
                    current.function_metrics.iter().map(|m| m.cpu_time_ms).sum();
                ((baseline_total - current_total) / baseline_total) * 100.0
            } else {
                0.0
            };

            Ok(ComparisonResult {
                baseline_id: baseline.id.clone(),
                improvements,
                regressions,
                overall_improvement_percentage: overall_improvement,
            })
        }
    }

    /// Mock Reporter for testing
    struct MockReporter;

    impl Reporter for MockReporter {
        fn generate_flamegraph(&self, _data: &ProfilingData, _output_path: &Path) -> Result<()> {
            Ok(())
        }

        fn generate_summary_report(&self, _analysis: &AnalysisResult) -> Result<String> {
            Ok("# Profiling Summary\n\nTest summary report".to_string())
        }

        fn generate_detailed_report(
            &self,
            _analysis: &AnalysisResult,
            _baseline: Option<&BaselineMetrics>,
        ) -> Result<String> {
            Ok("# Detailed Profiling Report\n\nTest detailed report".to_string())
        }

        fn generate_documentation(
            &self,
            _config: &ProfilingConfig,
        ) -> Result<ProfilingDocumentation> {
            Ok(ProfilingDocumentation {
                setup_guide: "Setup guide".to_string(),
                usage_examples: vec!["Example 1".to_string()],
                troubleshooting_guide: "Troubleshooting".to_string(),
                best_practices: "Best practices".to_string(),
            })
        }
    }

    /// Mock BaselineManager for testing
    struct MockBaselineManager;

    impl BaselineManager for MockBaselineManager {
        fn record_baseline(
            &self,
            _analysis: &AnalysisResult,
            metadata: &BaselineMetadata,
        ) -> Result<workspace_tools::infrastructure::profiling::BaselineInfo> {
            Ok(workspace_tools::infrastructure::profiling::BaselineInfo {
                id: "baseline-1".to_string(),
                timestamp: metadata.profiling_date,
                workflow_type: metadata.workload_params.workflow_type.clone(),
                file_path: PathBuf::from("baseline-1.json"),
            })
        }

        fn load_baseline(&self, baseline_id: &str) -> Result<BaselineMetrics> {
            Ok(BaselineMetrics {
                id: baseline_id.to_string(),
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
                function_metrics: vec![
                    FunctionMetrics {
                        function_name: "function1".to_string(),
                        cpu_time_ms: 5000.0,
                        call_count: 100,
                        memory_bytes: 1024 * 1024,
                        percentage_of_total: 50.0,
                    },
                    FunctionMetrics {
                        function_name: "function2".to_string(),
                        cpu_time_ms: 2500.0,
                        call_count: 50,
                        memory_bytes: 512 * 1024,
                        percentage_of_total: 25.0,
                    },
                ],
                total_execution_time: Duration::from_secs(10),
            })
        }

        fn list_baselines(
            &self,
        ) -> Result<Vec<workspace_tools::infrastructure::profiling::BaselineInfo>> {
            Ok(vec![
                workspace_tools::infrastructure::profiling::BaselineInfo {
                    id: "baseline-1".to_string(),
                    timestamp: Utc::now(),
                    workflow_type: "test".to_string(),
                    file_path: PathBuf::from("baseline-1.json"),
                },
            ])
        }

        fn store_in_version_control(
            &self,
            _baseline: &BaselineMetrics,
            _vcs_path: &Path,
        ) -> Result<()> {
            Ok(())
        }

        fn compare_baseline(
            &self,
            current: &AnalysisResult,
            baseline: &BaselineMetrics,
        ) -> Result<ComparisonResult> {
            let mut improvements = Vec::new();
            let mut regressions = Vec::new();

            for current_metric in &current.function_metrics {
                if let Some(baseline_metric) = baseline
                    .function_metrics
                    .iter()
                    .find(|m| m.function_name == current_metric.function_name)
                {
                    let improvement_pct = ((baseline_metric.cpu_time_ms
                        - current_metric.cpu_time_ms)
                        / baseline_metric.cpu_time_ms)
                        * 100.0;

                    if improvement_pct > 0.1 {
                        improvements.push(FunctionImprovement {
                            function_name: current_metric.function_name.clone(),
                            baseline_time_ms: baseline_metric.cpu_time_ms,
                            current_time_ms: current_metric.cpu_time_ms,
                            improvement_percentage: improvement_pct,
                        });
                    } else if improvement_pct < -0.1 {
                        regressions.push(FunctionRegression {
                            function_name: current_metric.function_name.clone(),
                            baseline_time_ms: baseline_metric.cpu_time_ms,
                            current_time_ms: current_metric.cpu_time_ms,
                            regression_percentage: -improvement_pct,
                        });
                    }
                }
            }

            let overall_improvement = if !baseline.function_metrics.is_empty() {
                let baseline_total: f64 = baseline
                    .function_metrics
                    .iter()
                    .map(|m| m.cpu_time_ms)
                    .sum();
                let current_total: f64 =
                    current.function_metrics.iter().map(|m| m.cpu_time_ms).sum();
                ((baseline_total - current_total) / baseline_total) * 100.0
            } else {
                0.0
            };

            Ok(ComparisonResult {
                baseline_id: baseline.id.clone(),
                improvements,
                regressions,
                overall_improvement_percentage: overall_improvement,
            })
        }
    }

    #[test]
    fn test_pipeline_creation() {
        let config = ProfilingConfig::default();
        let pipeline = ProfilingPipeline::new(config);
        assert_eq!(pipeline.config().sample_rate, 99);
    }

    #[test]
    fn test_pipeline_with_custom_components() {
        use workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler;

        let config = ProfilingConfig::default();
        let profiler = PerfProfiler::new(config.output_directory.clone());
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        assert_eq!(pipeline.config().sample_rate, 99);
    }

    #[test]
    fn test_pipeline_analyze() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        let data = ProfilingData {
            session_id: "session-1".to_string(),
            raw_data: vec![1, 2, 3],
            perf_output: "test".to_string(),
            collection_duration: Duration::from_secs(5),
        };

        let analysis = pipeline.analyze(&data).expect("analysis failed");
        assert_eq!(analysis.function_metrics.len(), 4);
        assert_eq!(analysis.bottlenecks.len(), 2);
    }

    #[test]
    fn test_pipeline_generate_reports() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let (summary, detailed) = pipeline
            .generate_reports(&analysis, None)
            .expect("report generation failed");
        assert!(summary.contains("Summary"));
        assert!(detailed.contains("Detailed"));
    }

    #[test]
    fn test_pipeline_record_baseline() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let metadata = BaselineMetadata {
            profiling_date: Utc::now(),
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
            profiling_command: "cargo test".to_string(),
            notes: "Test baseline".to_string(),
        };

        let baseline_info = pipeline
            .record_baseline(&analysis, &metadata)
            .expect("baseline recording failed");
        assert_eq!(baseline_info.id, "baseline-1");
    }

    #[test]
    fn test_pipeline_compare_baseline() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![
                FunctionMetrics {
                    function_name: "function1".to_string(),
                    cpu_time_ms: 4500.0,
                    call_count: 100,
                    memory_bytes: 1024 * 1024,
                    percentage_of_total: 45.0,
                },
                FunctionMetrics {
                    function_name: "function2".to_string(),
                    cpu_time_ms: 2500.0,
                    call_count: 50,
                    memory_bytes: 512 * 1024,
                    percentage_of_total: 25.0,
                },
            ],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let comparison = pipeline
            .compare_baseline(&analysis, "baseline-1")
            .expect("baseline comparison failed");
        assert_eq!(comparison.baseline_id, "baseline-1");
        assert!(!comparison.improvements.is_empty());
    }

    #[test]
    fn test_pipeline_list_baselines() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        let baselines = pipeline.list_baselines().expect("list baselines failed");
        assert_eq!(baselines.len(), 1);
        assert_eq!(baselines[0].id, "baseline-1");
    }

    #[test]
    fn test_pipeline_regression_detection() {
        let config = ProfilingConfig::default();
        let profiler = workspace_tools::infrastructure::profiling::profiler_impl::PerfProfiler::new(
            config.output_directory.clone(),
        );
        let analyzer = Box::new(MockAnalyzer);
        let reporter = Box::new(MockReporter);
        let baseline_manager = Box::new(MockBaselineManager);

        let pipeline = ProfilingPipeline::with_components(
            config,
            profiler,
            analyzer,
            reporter,
            baseline_manager,
        );

        // Create analysis with regression (slower than baseline)
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(12),
            function_metrics: vec![
                FunctionMetrics {
                    function_name: "function1".to_string(),
                    cpu_time_ms: 6000.0, // Slower than baseline (5000)
                    call_count: 100,
                    memory_bytes: 1024 * 1024,
                    percentage_of_total: 50.0,
                },
                FunctionMetrics {
                    function_name: "function2".to_string(),
                    cpu_time_ms: 2500.0,
                    call_count: 50,
                    memory_bytes: 512 * 1024,
                    percentage_of_total: 25.0,
                },
            ],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let comparison = pipeline
            .compare_baseline(&analysis, "baseline-1")
            .expect("baseline comparison failed");
        assert!(!comparison.regressions.is_empty());
    }
}
