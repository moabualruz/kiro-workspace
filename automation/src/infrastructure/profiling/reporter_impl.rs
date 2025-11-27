//! Concrete Reporter implementation
//!
//! This module provides the concrete implementation of the Reporter trait
//! for generating profiling reports, visualizations, and documentation.

use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    AnalysisResult, BaselineMetrics, FunctionMetrics, OptimizationRecommendation, ProfilingConfig,
    ProfilingData, ProfilingDocumentation,
};
use crate::infrastructure::profiling::reporter::Reporter;
use chrono::Utc;
use std::path::Path;

/// Concrete Reporter implementation
#[derive(Debug, Clone)]
pub struct ConcreteReporter {
    /// Configuration for report generation
    config: ProfilingConfig,
}

impl ConcreteReporter {
    /// Create a new reporter with default configuration
    pub fn new() -> Self {
        Self {
            config: ProfilingConfig::default(),
        }
    }

    /// Create a new reporter with custom configuration
    pub fn with_config(config: ProfilingConfig) -> Self {
        Self { config }
    }

    /// Generate flamegraph SVG content from profiling data
    fn generate_flamegraph_svg(&self, data: &ProfilingData) -> String {
        // Generate a basic SVG flamegraph structure
        // In a real implementation, this would parse perf data and generate proper flamegraph
        let timestamp = Utc::now().to_rfc3339();
        let mut svg = String::new();
        svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"600\" viewBox=\"0 0 1200 600\">\n");
        svg.push_str("  <defs>\n");
        svg.push_str("    <style type=\"text/css\">\n");
        svg.push_str("      .frame { cursor: pointer; }\n");
        svg.push_str("      .frame:hover { stroke: black; stroke-width: 0.5; }\n");
        svg.push_str("      text { font-family: Verdana, Arial, sans-serif; font-size: 12px; }\n");
        svg.push_str("    </style>\n");
        svg.push_str("  </defs>\n");
        svg.push_str("  <rect x=\"0\" y=\"0\" width=\"1200\" height=\"600\" fill=\"white\"/>\n");
        svg.push_str(&format!("  <text x=\"10\" y=\"20\" font-size=\"16\" font-weight=\"bold\">Flamegraph - {}</text>\n", timestamp));
        svg.push_str(&format!(
            "  <text x=\"10\" y=\"40\" font-size=\"12\">Session: {}</text>\n",
            data.session_id
        ));
        svg.push_str(&format!(
            "  <text x=\"10\" y=\"60\" font-size=\"12\">Duration: {:?}</text>\n",
            data.collection_duration
        ));
        svg.push_str("  <!-- Flamegraph frames would be rendered here -->\n");
        svg.push_str("  <rect x=\"10\" y=\"100\" width=\"1180\" height=\"50\" fill=\"#ff7f0e\" class=\"frame\"/>\n");
        svg.push_str("  <text x=\"20\" y=\"130\">Root execution</text>\n");
        svg.push('\n');
        svg.push_str("</svg>\n");
        svg
    }

    /// Format function metrics as a markdown table
    fn format_metrics_table(&self, metrics: &[FunctionMetrics]) -> String {
        let mut table =
            String::from("| Function | CPU Time (ms) | Calls | Memory (KB) | % of Total |\n");
        table.push_str("|----------|---------------|-------|-------------|------------|\n");

        for metric in metrics {
            let memory_kb = metric.memory_bytes / 1024;
            table.push_str(&format!(
                "| {} | {:.2} | {} | {} | {:.2}% |\n",
                metric.function_name,
                metric.cpu_time_ms,
                metric.call_count,
                memory_kb,
                metric.percentage_of_total
            ));
        }

        table
    }

    /// Format bottleneck information as markdown
    fn format_bottlenecks(&self, analysis: &AnalysisResult) -> String {
        let mut content = String::from("## Identified Bottlenecks\n\n");

        if analysis.bottlenecks.is_empty() {
            content.push_str("No significant bottlenecks identified.\n");
            return content;
        }

        for (idx, bottleneck) in analysis.bottlenecks.iter().enumerate() {
            content.push_str(&format!(
                "### Bottleneck {}: {} ({:.2}% of total time)\n\n",
                idx + 1,
                bottleneck.function_name,
                bottleneck.cpu_percentage
            ));

            if !bottleneck.call_chain.is_empty() {
                content.push_str("**Call Chain:**\n");
                content.push_str(&format!(
                    "```\n{}\n```\n\n",
                    bottleneck.call_chain.join(" → ")
                ));
            }

            if !bottleneck.optimization_suggestions.is_empty() {
                content.push_str("**Optimization Suggestions:**\n");
                for suggestion in &bottleneck.optimization_suggestions {
                    content.push_str(&format!("- {}\n", suggestion));
                }
                content.push('\n');
            }
        }

        content
    }

    /// Format recommendations as markdown
    fn format_recommendations(&self, recommendations: &[OptimizationRecommendation]) -> String {
        let mut content = String::from("## Optimization Recommendations\n\n");

        if recommendations.is_empty() {
            content.push_str("No recommendations at this time.\n");
            return content;
        }

        for (idx, rec) in recommendations.iter().enumerate() {
            content.push_str(&format!(
                "### Recommendation {}: {}\n\n",
                idx + 1,
                rec.strategy
            ));
            content.push_str(&format!("**Description:** {}\n\n", rec.description));
            content.push_str(&format!(
                "**Estimated Impact:** {}\n\n",
                rec.estimated_impact
            ));
            content.push_str(&format!(
                "**Implementation Effort:** {}\n\n",
                rec.implementation_effort
            ));
        }

        content
    }

    /// Format baseline comparison as markdown
    fn format_baseline_comparison(&self, baseline: &BaselineMetrics) -> String {
        let mut content = String::from("## Baseline Comparison\n\n");
        content.push_str(&format!("**Baseline ID:** {}\n\n", baseline.id));
        content.push_str(&format!("**Baseline Date:** {}\n\n", baseline.timestamp));
        content.push_str(&format!(
            "**Baseline Total Time:** {:.2}ms\n\n",
            baseline.total_execution_time.as_secs_f64() * 1000.0
        ));
        content
    }
}

impl Default for ConcreteReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl Reporter for ConcreteReporter {
    fn generate_flamegraph(&self, data: &ProfilingData, output_path: &Path) -> Result<()> {
        // Generate flamegraph SVG content
        let svg_content = self.generate_flamegraph_svg(data);

        // Write to file
        std::fs::write(output_path, svg_content).map_err(|e| {
            crate::infrastructure::profiling::error::ProfilingError::ReportGenerationFailed(
                format!("Failed to write flamegraph: {}", e),
            )
        })?;

        Ok(())
    }

    fn generate_summary_report(&self, analysis: &AnalysisResult) -> Result<String> {
        let mut report = String::new();

        // Header
        report.push_str("# Profiling Summary Report\n\n");
        report.push_str(&format!("**Generated:** {}\n\n", Utc::now().to_rfc3339()));

        // Overall metrics
        report.push_str("## Overall Metrics\n\n");
        report.push_str(&format!(
            "- **Total Execution Time:** {:.2}ms\n",
            analysis.total_execution_time.as_secs_f64() * 1000.0
        ));
        report.push_str(&format!(
            "- **Functions Analyzed:** {}\n",
            analysis.function_metrics.len()
        ));
        report.push_str(&format!(
            "- **Bottlenecks Identified:** {}\n",
            analysis.bottlenecks.len()
        ));
        report.push_str(&format!(
            "- **Recommendations:** {}\n\n",
            analysis.recommendations.len()
        ));

        // Top 10 functions
        report.push_str("## Top 10 Most Time-Consuming Functions\n\n");
        report.push_str(&self.format_metrics_table(&analysis.top_10_functions));
        report.push('\n');

        // Bottlenecks
        report.push_str(&self.format_bottlenecks(analysis));

        // Recommendations
        report.push_str(&self.format_recommendations(&analysis.recommendations));

        Ok(report)
    }

    fn generate_detailed_report(
        &self,
        analysis: &AnalysisResult,
        baseline: Option<&BaselineMetrics>,
    ) -> Result<String> {
        let mut report = String::new();

        // Header
        report.push_str("# Detailed Profiling Report\n\n");
        report.push_str(&format!("**Generated:** {}\n\n", Utc::now().to_rfc3339()));

        // Overall metrics
        report.push_str("## Overall Metrics\n\n");
        report.push_str(&format!(
            "- **Total Execution Time:** {:.2}ms\n",
            analysis.total_execution_time.as_secs_f64() * 1000.0
        ));
        report.push_str(&format!(
            "- **Functions Analyzed:** {}\n",
            analysis.function_metrics.len()
        ));
        report.push_str(&format!(
            "- **Bottlenecks Identified:** {}\n",
            analysis.bottlenecks.len()
        ));
        report.push_str(&format!(
            "- **Recommendations:** {}\n\n",
            analysis.recommendations.len()
        ));

        // All function metrics
        report.push_str("## All Function Metrics\n\n");
        report.push_str(&self.format_metrics_table(&analysis.function_metrics));
        report.push('\n');

        // Bottlenecks with call chains
        report.push_str(&self.format_bottlenecks(analysis));

        // Recommendations
        report.push_str(&self.format_recommendations(&analysis.recommendations));

        // Baseline comparison if available
        if let Some(baseline) = baseline {
            report.push_str(&self.format_baseline_comparison(baseline));
        }

        Ok(report)
    }

    fn generate_documentation(&self, _config: &ProfilingConfig) -> Result<ProfilingDocumentation> {
        let setup_guide = r#"# Profiling Setup Guide

## Installation

### Linux (Ubuntu/Debian)

```bash
# Install flamegraph
cargo install flamegraph

# Install perf tools
sudo apt-get install linux-tools-generic

# Verify installation
perf --version
flamegraph --version
```

### macOS

```bash
# Install flamegraph
cargo install flamegraph

# Install perf (via Homebrew)
brew install perf

# Verify installation
perf --version
flamegraph --version
```

## Configuration

Set the following environment variables:

```bash
export PROFILING_ENABLED=1
export PROFILING_SAMPLE_RATE=99
export PROFILING_OUTPUT_DIR=./profiling/reports
```

## Validation

Run the profiling validation to ensure tools are properly configured:

```bash
cargo test profiling::tests::test_profiler_validation
```
"#
        .to_string();

        let usage_examples = vec![r#"# Profiling a Workflow

## Example 1: Profile Generation Workflow

```bash
# Run profiling on generation workflow
cargo run --release -- profile --workflow generation --iterations 10

# Output files:
# - profiling/reports/generation-flamegraph.svg
# - profiling/reports/generation-summary.md
# - profiling/reports/generation-detailed.md
```

## Example 2: Profile with Baseline Comparison

```bash
# Record baseline
cargo run --release -- profile --workflow generation --baseline record

# Later, compare against baseline
cargo run --release -- profile --workflow generation --baseline compare
```

## Example 3: Profile with Custom Parameters

```bash
# Profile with custom workload
cargo run --release -- profile \
  --workflow generation \
  --input-size 5000 \
  --iterations 20 \
  --concurrency 4
```
"#
        .to_string()];

        let troubleshooting_guide = r#"# Troubleshooting Guide

## Common Issues

### Issue: "perf: command not found"

**Solution:** Install perf tools for your platform:

```bash
# Ubuntu/Debian
sudo apt-get install linux-tools-generic

# macOS
brew install perf

# Fedora/RHEL
sudo dnf install perf
```

### Issue: "Permission denied" when running perf

**Solution:** Either run with sudo or configure perf permissions:

```bash
# Option 1: Run with sudo
sudo cargo run --release -- profile --workflow generation

# Option 2: Configure perf permissions (Linux)
echo 0 | sudo tee /proc/sys/kernel/perf_event_paranoid
```

### Issue: Flamegraph not generated

**Solution:** Ensure flamegraph is installed and perf data was collected:

```bash
# Verify flamegraph installation
cargo install flamegraph

# Check perf data collection
ls -la profiling/reports/perf.data
```

### Issue: Low profiling data quality

**Solution:** Increase sample rate or run longer workloads:

```bash
# Increase sample rate (higher = more samples)
export PROFILING_SAMPLE_RATE=999

# Run with more iterations
cargo run --release -- profile --workflow generation --iterations 50
```

## Performance Impact

Profiling adds approximately 5-10% overhead to execution time. This is expected and normal.

If overhead is excessive:
1. Reduce sample rate
2. Profile shorter workloads
3. Use sampling-based profiling instead of instrumentation
"#
        .to_string();

        let best_practices = r#"# Profiling Best Practices

## Before Profiling

1. **Warm up the system:** Run the workflow once before profiling to ensure caches are populated
2. **Minimize background processes:** Close unnecessary applications to reduce noise
3. **Use release builds:** Always profile with `--release` for accurate results
4. **Establish baselines:** Record baseline metrics before making optimizations

## During Profiling

1. **Profile realistic workloads:** Use representative input sizes and parameters
2. **Run multiple iterations:** Collect multiple samples for statistical significance
3. **Monitor system resources:** Watch CPU, memory, and I/O during profiling
4. **Document conditions:** Record system configuration and workload parameters

## After Profiling

1. **Review bottlenecks:** Focus on functions consuming >5% of total time
2. **Analyze call chains:** Understand how bottlenecks are reached
3. **Prioritize optimizations:** Start with highest-impact recommendations
4. **Measure improvements:** Compare against baseline after optimizations
5. **Iterate:** Repeat profiling to verify improvements and identify new bottlenecks

## Optimization Strategies

### Caching
- Identify repeated computations
- Cache results of expensive operations
- Use memoization for pure functions
- Expected improvement: 10-50%

### Algorithm Improvement
- Analyze algorithmic complexity
- Consider alternative algorithms
- Optimize data structures
- Expected improvement: 20-100%

### Parallelization
- Identify parallelizable operations
- Use thread pools or async/await
- Balance parallelization overhead
- Expected improvement: 2-8x (depending on core count)

### Memory Optimization
- Reduce allocations
- Use stack allocation where possible
- Optimize data layout
- Expected improvement: 5-20%

### I/O Optimization
- Batch I/O operations
- Use asynchronous I/O
- Optimize file access patterns
- Expected improvement: 10-50%
"#
        .to_string();

        Ok(ProfilingDocumentation {
            setup_guide,
            usage_examples,
            troubleshooting_guide,
            best_practices,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_reporter_creation() {
        let reporter = ConcreteReporter::new();
        assert!(reporter.config.enable_flamegraph);
        assert!(reporter.config.enable_memory_profiling);
    }

    #[test]
    fn test_reporter_with_config() {
        let config = ProfilingConfig {
            enable_flamegraph: false,
            enable_memory_profiling: false,
            sample_rate: 50,
            output_directory: std::path::PathBuf::from("test"),
        };
        let reporter = ConcreteReporter::with_config(config.clone());
        assert!(!reporter.config.enable_flamegraph);
        assert_eq!(reporter.config.sample_rate, 50);
    }

    #[test]
    fn test_format_metrics_table() {
        let reporter = ConcreteReporter::new();
        let metrics = vec![
            FunctionMetrics {
                function_name: "func1".to_string(),
                cpu_time_ms: 100.0,
                call_count: 10,
                memory_bytes: 1024,
                percentage_of_total: 50.0,
            },
            FunctionMetrics {
                function_name: "func2".to_string(),
                cpu_time_ms: 50.0,
                call_count: 5,
                memory_bytes: 512,
                percentage_of_total: 25.0,
            },
        ];

        let table = reporter.format_metrics_table(&metrics);
        assert!(table.contains("func1"));
        assert!(table.contains("func2"));
        assert!(table.contains("100.00"));
        assert!(table.contains("50.00"));
    }

    #[test]
    fn test_generate_summary_report() {
        let reporter = ConcreteReporter::new();
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(10),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let report = reporter.generate_summary_report(&analysis).unwrap();
        assert!(report.contains("Profiling Summary Report"));
        assert!(report.contains("10000.00ms"));
        assert!(report.contains("Top 10"));
    }

    #[test]
    fn test_generate_detailed_report() {
        let reporter = ConcreteReporter::new();
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(5),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let report = reporter.generate_detailed_report(&analysis, None).unwrap();
        assert!(report.contains("Detailed Profiling Report"));
        assert!(report.contains("5000.00ms"));
    }

    #[test]
    fn test_generate_documentation() {
        let reporter = ConcreteReporter::new();
        let config = ProfilingConfig::default();

        let docs = reporter.generate_documentation(&config).unwrap();
        assert!(!docs.setup_guide.is_empty());
        assert!(!docs.usage_examples.is_empty());
        assert!(!docs.troubleshooting_guide.is_empty());
        assert!(!docs.best_practices.is_empty());
    }

    #[test]
    fn test_generate_flamegraph_svg() {
        let reporter = ConcreteReporter::new();
        let data = ProfilingData {
            session_id: "test-session".to_string(),
            raw_data: vec![],
            perf_output: "test output".to_string(),
            collection_duration: Duration::from_secs(1),
        };

        let svg = reporter.generate_flamegraph_svg(&data);
        assert!(svg.contains("<?xml"));
        assert!(svg.contains("test-session"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn test_format_bottlenecks_empty() {
        let reporter = ConcreteReporter::new();
        let analysis = AnalysisResult {
            total_execution_time: Duration::from_secs(1),
            function_metrics: vec![],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        };

        let formatted = reporter.format_bottlenecks(&analysis);
        assert!(formatted.contains("No significant bottlenecks"));
    }

    #[test]
    fn test_format_recommendations_empty() {
        let reporter = ConcreteReporter::new();
        let recommendations = vec![];

        let formatted = reporter.format_recommendations(&recommendations);
        assert!(formatted.contains("No recommendations"));
    }

    #[test]
    fn test_reporter_default() {
        let reporter = ConcreteReporter::default();
        assert!(reporter.config.enable_flamegraph);
    }
}
