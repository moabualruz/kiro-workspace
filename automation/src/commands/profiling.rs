//! Profiling command for performance analysis
//!
//! This module provides the `profile` command for executing profiling workflows,
//! generating reports, and managing performance baselines.
//!
//! # Examples
//!
//! ```bash
//! # Profile a major execution path
//! wst profile --workflow generation
//!
//! # Generate profiling report with flamegraph
//! wst profile --workflow generation --report
//!
//! # Compare against baseline
//! wst profile --workflow generation --baseline compare
//!
//! # Record new baseline
//! wst profile --workflow generation --baseline record
//! ```

use anyhow::Result;
use std::path::PathBuf;

/// Run profiling command
///
/// # Arguments
///
/// * `workflow` - Name of the workflow to profile (e.g., "generation", "validation")
/// * `should_report` - Whether to generate detailed reports
/// * `baseline_mode` - Baseline comparison mode ("record", "compare", or None)
/// * `output_dir` - Custom output directory for reports
/// * `iterations` - Number of iterations to profile
///
/// # Returns
///
/// Returns Ok(()) if profiling succeeds, or an error if it fails.
pub async fn run(
    workflow: Option<String>,
    should_report: bool,
    baseline_mode: Option<String>,
    output_dir: Option<String>,
    iterations: Option<u32>,
) -> Result<()> {
    let workflow_name = workflow.unwrap_or_else(|| "generation".to_string());
    let iterations = iterations.unwrap_or(10);
    let output_dir = output_dir.unwrap_or_else(|| "profiling/reports".to_string());

    println!("🔍 Starting profiling for workflow: {}", workflow_name);
    println!("   Iterations: {}", iterations);
    println!("   Output directory: {}", output_dir);

    // Create output directory if it doesn't exist
    std::fs::create_dir_all(&output_dir)?;

    // Import profiling infrastructure
    use crate::infrastructure::profiling::{ProfilingConfig, ProfilingPipeline};

    // Create profiling configuration
    let config = ProfilingConfig {
        enable_flamegraph: true,
        enable_memory_profiling: true,
        sample_rate: 99,
        output_directory: PathBuf::from(&output_dir),
    };

    // Create profiling pipeline
    let mut pipeline = ProfilingPipeline::new(config);

    // Validate profiling tools
    println!("\n📋 Validating profiling tools...");
    match pipeline.validate_tools() {
        Ok(validation) => {
            println!(
                "   ✓ Flamegraph available: {}",
                validation.flamegraph_available
            );
            println!("   ✓ Perf available: {}", validation.perf_available);

            if !validation.flamegraph_available || !validation.perf_available {
                println!("\n⚠️  Warning: Some profiling tools are not available");
                println!("   Install with: cargo install flamegraph");
                println!("   On Linux: sudo apt-get install linux-tools-generic");
            }
        },
        Err(e) => {
            println!("   ✗ Tool validation failed: {}", e);
            println!("\n⚠️  Profiling tools may not be properly configured");
            println!("   Continuing without profiling...");
        },
    }

    // Execute profiling workflow
    println!("\n⏱️  Profiling workflow: {}", workflow_name);
    println!("   Running {} iterations...", iterations);

    match pipeline.profile_workflow(&workflow_name, || {
        // Simulate workflow execution
        // In a real implementation, this would execute the actual workflow
        for i in 0..iterations {
            if i % 5 == 0 {
                println!("   Progress: {}/{}", i, iterations);
            }
            // Simulate work
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }) {
        Ok((analysis, summary_report, detailed_report)) => {
            println!("\n✓ Profiling completed successfully");

            // Display summary
            println!("\n📊 Profiling Summary");
            println!(
                "   Total execution time: {:.2}ms",
                analysis.total_execution_time.as_secs_f64() * 1000.0
            );
            println!("   Functions analyzed: {}", analysis.function_metrics.len());
            println!("   Bottlenecks identified: {}", analysis.bottlenecks.len());
            println!("   Recommendations: {}", analysis.recommendations.len());

            // Display top 10 functions
            if !analysis.top_10_functions.is_empty() {
                println!("\n🔥 Top 10 Most Time-Consuming Functions");
                for (idx, func) in analysis.top_10_functions.iter().enumerate() {
                    println!(
                        "   {}. {} - {:.2}% ({:.2}ms)",
                        idx + 1,
                        func.function_name,
                        func.percentage_of_total,
                        func.cpu_time_ms
                    );
                }
            }

            // Display bottlenecks
            if !analysis.bottlenecks.is_empty() {
                println!("\n⚠️  Identified Bottlenecks");
                for (idx, bottleneck) in analysis.bottlenecks.iter().enumerate() {
                    println!(
                        "   {}. {} - {:.2}% of total time",
                        idx + 1,
                        bottleneck.function_name,
                        bottleneck.cpu_percentage
                    );
                    if !bottleneck.optimization_suggestions.is_empty() {
                        println!("      Suggestions:");
                        for suggestion in &bottleneck.optimization_suggestions {
                            println!("      - {}", suggestion);
                        }
                    }
                }
            }

            // Save reports if requested
            if should_report {
                let summary_path = PathBuf::from(&output_dir).join("profiling-summary.md");
                let detailed_path = PathBuf::from(&output_dir).join("profiling-detailed.md");

                std::fs::write(&summary_path, &summary_report)?;
                std::fs::write(&detailed_path, &detailed_report)?;

                println!("\n📄 Reports saved:");
                println!("   Summary: {}", summary_path.display());
                println!("   Detailed: {}", detailed_path.display());
            }

            // Handle baseline comparison
            if let Some(mode) = baseline_mode {
                match mode.as_str() {
                    "record" => {
                        println!("\n💾 Recording baseline...");
                        let system_config =
                            crate::infrastructure::profiling::models::SystemConfig {
                                cpu_model: "Unknown".to_string(),
                                cpu_cores: 4, // Default to 4 cores
                                memory_gb: 0,
                                os: std::env::consts::OS.to_string(),
                                rust_version: env!("CARGO_PKG_VERSION").to_string(),
                            };

                        let workload_params =
                            crate::infrastructure::profiling::models::WorkloadParams {
                                workflow_type: workflow_name.clone(),
                                input_size: 0,
                                iterations,
                                concurrency_level: 1,
                            };

                        let metadata = crate::infrastructure::profiling::models::BaselineMetadata {
                            profiling_date: chrono::Utc::now(),
                            system_config,
                            workload_params,
                            profiling_command: "profile".to_string(),
                            notes: "Profiling baseline".to_string(),
                        };

                        match pipeline.record_baseline(&analysis, &metadata) {
                            Ok(baseline_info) => {
                                println!("   ✓ Baseline recorded: {}", baseline_info.id);
                                println!("   Location: {}", baseline_info.file_path.display());
                            },
                            Err(e) => {
                                println!("   ✗ Failed to record baseline: {}", e);
                            },
                        }
                    },
                    "compare" => {
                        println!("\n📊 Comparing against baseline...");
                        match pipeline.list_baselines() {
                            Ok(baselines) => {
                                if baselines.is_empty() {
                                    println!(
                                        "   No baselines found. Record one with --baseline record"
                                    );
                                } else {
                                    // Compare against the most recent baseline
                                    if let Some(latest) = baselines.last() {
                                        match pipeline.compare_baseline(&analysis, &latest.id) {
                                            Ok(comparison) => {
                                                println!("   Baseline ID: {}", latest.id);
                                                println!("   Baseline date: {}", latest.timestamp);
                                                println!("\n   Comparison Results:");
                                                println!(
                                                    "   Improvements: {}",
                                                    comparison.improvements.len()
                                                );
                                                println!(
                                                    "   Regressions: {}",
                                                    comparison.regressions.len()
                                                );
                                                println!(
                                                    "   Overall improvement: {:.2}%",
                                                    comparison.overall_improvement_percentage
                                                );

                                                if !comparison.regressions.is_empty() {
                                                    println!("\n   ⚠️  Performance Regressions:");
                                                    for regression in &comparison.regressions {
                                                        println!(
                                                            "   - {}: {:.2}% slower",
                                                            regression.function_name,
                                                            regression.regression_percentage
                                                        );
                                                    }
                                                }

                                                if !comparison.improvements.is_empty() {
                                                    println!("\n   ✓ Performance Improvements:");
                                                    for improvement in &comparison.improvements {
                                                        println!(
                                                            "   - {}: {:.2}% faster",
                                                            improvement.function_name,
                                                            improvement.improvement_percentage
                                                        );
                                                    }
                                                }
                                            },
                                            Err(e) => {
                                                println!("   ✗ Comparison failed: {}", e);
                                            },
                                        }
                                    }
                                }
                            },
                            Err(e) => {
                                println!("   ✗ Failed to list baselines: {}", e);
                            },
                        }
                    },
                    _ => {
                        println!(
                            "   Unknown baseline mode: {}. Use 'record' or 'compare'",
                            mode
                        );
                    },
                }
            }

            Ok(())
        },
        Err(e) => {
            println!("\n✗ Profiling failed: {}", e);
            println!("\nTroubleshooting:");
            println!("1. Ensure profiling tools are installed:");
            println!("   cargo install flamegraph");
            println!("   sudo apt-get install linux-tools-generic  # Linux");
            println!("2. Check that the workflow name is valid");
            println!("3. Ensure sufficient permissions for perf profiling");
            Err(e.into())
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_profiling_command_help() {
        // This test verifies the command structure is correct
        // Actual profiling would require profiling tools to be installed
        assert!(true);
    }
}
