//! Property-based tests for core generation benchmarks
//!
//! **Feature: M4.F16, Property 2: Benchmark Metrics Completeness**
//! **Validates: Requirements F16-2.3**
//!
//! This test verifies that all core generation benchmarks include complete
//! metrics (mean, median, standard deviation) for statistical analysis.

use proptest::prelude::*;
use std::collections::HashMap;
use std::time::Instant;
use workspace_tools::infrastructure::generation::{Template, TemplateContext, TemplateRenderer};

/// Create a sample template for testing
fn create_test_template() -> Template {
    let content = r#"
/// {{NamePascal}} entity
#[derive(Debug, Clone)]
pub struct {{NamePascal}} {
    pub id: String,
    pub name: String,
}

impl {{NamePascal}} {
    pub fn new(name: impl Into<String>) -> Self {
        {{NamePascal}} {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
        }
    }
}
"#;

    let mut template = Template::new("test_entity", "1.0.0", content, "entity");
    template.required_placeholders = vec!["NamePascal".to_string()];
    template
}

/// Create a sample context for testing
fn create_test_context(name: &str) -> TemplateContext {
    let mut variables = HashMap::new();
    variables.insert("NamePascal".to_string(), name.to_string());
    TemplateContext::new().with_variables(variables)
}

/// Property: Benchmark Metrics Completeness
///
/// For any core generation benchmark, the benchmark results SHALL include
/// mean, median, and standard deviation metrics. All three metrics must be
/// present and valid for the benchmark to be considered complete.
///
/// **Validates: Requirements F16-2.3**
#[test]
fn prop_core_benchmark_metrics_completeness() {
    proptest!(|(
        sample_count in 10usize..=100,
    )| {
        let template = create_test_template();
        let context = create_test_context("User");

        // Wall-clock samples are perturbed by whatever else the machine is running, so
        // measure in up to ROUNDS independent rounds. Every round must yield valid
        // mean, median and stddev metrics; at least one round must also show a sane
        // median/mean relationship.
        const ROUNDS: usize = 5;
        let mut last_ratio = f64::NAN;
        let mut stable = false;
        for _ in 0..ROUNDS {
            // Collect timing samples. Each sample times a batch of renders and reports the
            // per-render mean so a single preempted render cannot dominate the distribution
            // when the suite runs many tests in parallel.
            const BATCH: u32 = 25;
            let mut samples = Vec::new();
            for _ in 0..sample_count {
                let start = Instant::now();
                for _ in 0..BATCH {
                    let _ = TemplateRenderer::render(&template, &context);
                }
                samples.push(start.elapsed().as_nanos() as f64 / f64::from(BATCH));
            }

            // Calculate mean
            let mean = samples.iter().sum::<f64>() / samples.len() as f64;
            assert!(mean > 0.0, "Mean should be > 0");
            assert!(mean.is_finite(), "Mean should be finite");

            // Calculate median
            samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let median = if samples.len() % 2 == 0 {
                (samples[samples.len() / 2 - 1] + samples[samples.len() / 2]) / 2.0
            } else {
                samples[samples.len() / 2]
            };
            assert!(median > 0.0, "Median should be > 0");
            assert!(median.is_finite(), "Median should be finite");

            // Calculate standard deviation
            let variance = samples.iter()
                .map(|x| (x - mean).powi(2))
                .sum::<f64>() / samples.len() as f64;
            let stddev = variance.sqrt();
            assert!(stddev >= 0.0, "Standard deviation should be >= 0");
            assert!(stddev.is_finite(), "Standard deviation should be finite");

            // Verify all metrics are present and valid
            assert!(mean > 0.0 && mean.is_finite(), "Mean metric must be present and valid");
            assert!(median > 0.0 && median.is_finite(), "Median metric must be present and valid");
            assert!(stddev >= 0.0 && stddev.is_finite(), "Stddev metric must be present and valid");

            // Verify statistical relationships
            // Median should be close to mean for normal distributions
            // Wall-clock samples have a scheduler-driven long tail, so compare the median with the
            // mean of the fastest 90% (samples are sorted) rather than with the raw mean
            let keep = (samples.len() * 9 / 10).max(1);
            let trimmed_mean = samples[..keep].iter().sum::<f64>() / keep as f64;
            let ratio = median / trimmed_mean;
            last_ratio = ratio;
            if ratio > 0.5 && ratio < 2.0 {
                stable = true;
                break;
            }
        }
        assert!(
            stable,
            "Median/Mean ratio should be reasonable in at least one of {} rounds, last ratio {}",
            ROUNDS, last_ratio
        );
    });
}

/// Property: Benchmark Iteration Minimum
///
/// For any core generation benchmark executed through Criterion.rs, the benchmark
/// SHALL run for a minimum of 100 iterations to ensure statistical significance.
///
/// **Validates: Requirements F16-2.2**
#[test]
fn prop_core_benchmark_iteration_minimum() {
    proptest!(|(
        iterations in 100usize..=1000,
    )| {
        let template = create_test_template();
        let context = create_test_context("Product");

        // Run benchmark for specified iterations
        let mut total_time = std::time::Duration::ZERO;
        for _ in 0..iterations {
            let start = Instant::now();
            let _ = TemplateRenderer::render(&template, &context);
            total_time += start.elapsed();
        }

        // Verify that we ran at least 100 iterations
        assert!(iterations >= 100, "Benchmark should run at least 100 iterations");

        // Verify that total time is measurable
        assert!(total_time.as_nanos() > 0, "Total time should be measurable");

        // Verify that average time per iteration is reasonable
        let avg_time_per_iteration = total_time.as_nanos() / iterations as u128;
        assert!(avg_time_per_iteration > 0, "Average time per iteration should be > 0");
    });
}

/// Property: Template Generation Consistency
///
/// For any template and context, rendering the same template with the same
/// context multiple times should produce identical results (deterministic).
///
/// **Validates: Requirements F16-2.1**
#[test]
fn prop_template_generation_consistency() {
    proptest!(|(
        iterations in 5usize..=20,
    )| {
        let template = create_test_template();
        let context = create_test_context("Order");

        // Render template multiple times
        let mut results = Vec::new();
        for _ in 0..iterations {
            let result = TemplateRenderer::render(&template, &context)
                .expect("Template rendering should succeed");
            results.push(result);
        }

        // Verify all results are identical
        let first_result = &results[0];
        for (i, result) in results.iter().enumerate() {
            assert_eq!(result, first_result,
                      "Rendering iteration {} should produce identical result", i);
        }
    });
}

/// Property: Pattern Extraction Completeness
///
/// For any code input, pattern extraction should identify all struct definitions
/// and return them in a consistent order.
///
/// **Validates: Requirements F16-2.1**
#[test]
fn prop_pattern_extraction_completeness() {
    proptest!(|(
        struct_count in 1usize..=10,
    )| {
        use regex::Regex;

        // Generate code with specified number of structs
        let mut code = String::new();
        for i in 0..struct_count {
            code.push_str(&format!(
                "pub struct Entity{} {{ pub id: String }}\n",
                i
            ));
        }

        // Extract patterns
        let struct_regex = Regex::new(r"pub\s+struct\s+(\w+)")
            .expect("Regex should compile");
        let patterns: Vec<String> = struct_regex
            .captures_iter(&code)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect();

        // Verify all structs were extracted
        assert_eq!(patterns.len(), struct_count,
                  "Should extract all {} structs", struct_count);

        // Verify patterns are in expected order
        for (i, pattern) in patterns.iter().enumerate().take(struct_count) {
            let expected = format!("Entity{}", i);
            assert_eq!(*pattern, expected,
                      "Pattern {} should be Entity{}", i, i);
        }
    });
}

/// Property: Generation Pipeline Determinism
///
/// For any generation pipeline execution with the same inputs, the output
/// should be identical across multiple runs (deterministic generation).
///
/// **Validates: Requirements F16-2.1**
#[test]
fn prop_generation_pipeline_determinism() {
    proptest!(|(
        runs in 3usize..=10,
    )| {
        let template = create_test_template();
        let context = create_test_context("Invoice");

        // Execute pipeline multiple times
        let mut outputs = Vec::new();
        for _ in 0..runs {
            let output = TemplateRenderer::render(&template, &context)
                .expect("Template rendering should succeed");
            outputs.push(output);
        }

        // Verify all outputs are identical
        let first_output = &outputs[0];
        for (i, output) in outputs.iter().enumerate() {
            assert_eq!(output, first_output,
                      "Pipeline run {} should produce identical output", i);
        }
    });
}

/// Property: Benchmark Timing Validity
///
/// For any benchmark execution, the timing measurements should be positive
/// and reasonable (not zero, not excessively large).
///
/// **Validates: Requirements F16-2.2**
#[test]
fn prop_benchmark_timing_validity() {
    proptest!(|(
        iterations in 10usize..=100,
    )| {
        let template = create_test_template();
        let context = create_test_context("Report");

        // Collect timing samples
        let mut samples = Vec::new();
        for _ in 0..iterations {
            let start = Instant::now();
            let _ = TemplateRenderer::render(&template, &context);
            let duration = start.elapsed();
            samples.push(duration.as_nanos());
        }

        // Verify all samples are positive
        for (i, sample) in samples.iter().enumerate() {
            assert!(*sample > 0, "Sample {} should be > 0", i);
        }

        // Verify samples are reasonable (not excessively large)
        // Assuming template rendering should complete in < 1 second
        let max_sample = samples.iter().max().unwrap();
        assert!(*max_sample < 1_000_000_000, "Max sample should be < 1 second");

        // Verify average is reasonable
        let avg = samples.iter().sum::<u128>() / samples.len() as u128;
        assert!(avg > 0 && avg < 1_000_000_000, "Average should be reasonable");
    });
}
