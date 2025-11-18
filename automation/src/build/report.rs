use crate::build::metrics::BuildMetrics;
use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;
use std::path::Path;

/// Generator for build reports in various formats
pub struct ReportGenerator {
    /// Build metrics to generate reports from
    metrics: BuildMetrics,
}

impl ReportGenerator {
    /// Create a new ReportGenerator with the given metrics
    ///
    /// # Arguments
    ///
    /// * `metrics` - The build metrics to generate reports from
    ///
    /// # Examples
    ///
    /// ```
    /// use automation::build::metrics::BuildMetrics;
    /// use automation::build::report::ReportGenerator;
    /// use std::time::Duration;
    ///
    /// let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
    /// let generator = ReportGenerator::new(metrics);
    /// ```
    pub fn new(metrics: BuildMetrics) -> Self {
        Self { metrics }
    }

    /// Get a reference to the metrics
    pub fn metrics(&self) -> &BuildMetrics {
        &self.metrics
    }

    /// Generate a JSON report and write it to the specified path
    ///
    /// # Arguments
    ///
    /// * `output_path` - Path where the JSON report should be written
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The metrics cannot be serialized to JSON
    /// - The parent directory doesn't exist and cannot be created
    /// - The file cannot be written
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use automation::build::metrics::BuildMetrics;
    /// use automation::build::report::ReportGenerator;
    /// use std::path::Path;
    /// use std::time::Duration;
    ///
    /// let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
    /// let generator = ReportGenerator::new(metrics);
    /// generator.generate_json(Path::new("build-report.json")).unwrap();
    /// ```
    pub fn generate_json(&self, output_path: &Path) -> Result<()> {
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }

        // Serialize metrics to pretty JSON
        let json = serde_json::to_string_pretty(&self.metrics)
            .context("Failed to serialize build metrics to JSON")?;

        // Write to file
        fs::write(output_path, json).with_context(|| {
            format!("Failed to write JSON report to: {}", output_path.display())
        })?;

        Ok(())
    }

    /// Print a summary of the build metrics to the console
    ///
    /// Displays:
    /// - Build status (success/failure with colored indicators)
    /// - Build duration (with percentage of threshold if applicable)
    /// - Warning count (with colored indicator)
    /// - Error count (with colored indicator)
    /// - Dependency information
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use automation::build::metrics::BuildMetrics;
    /// use automation::build::report::ReportGenerator;
    /// use std::time::Duration;
    ///
    /// let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
    /// let generator = ReportGenerator::new(metrics);
    /// generator.print_summary();
    /// ```
    pub fn print_summary(&self) {
        println!("\n{}", "Build Summary".bold().underline());
        println!("{}", "=".repeat(50));

        // Build status
        let status = if self.metrics.errors.total == 0 {
            "✓ PASSED".green().bold()
        } else {
            "✗ FAILED".red().bold()
        };
        println!("\n{}: {}", "Status".bold(), status);

        // Timestamp
        println!(
            "{}: {}",
            "Timestamp".bold(),
            self.metrics.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        );

        // Rust version
        println!("{}: {}", "Rust Version".bold(), self.metrics.rust_version);

        // Build duration with threshold comparison
        let duration_secs = self.metrics.build_duration_seconds;
        let threshold_secs = 120.0;
        let percentage = (duration_secs / threshold_secs) * 100.0;

        let duration_display = if duration_secs < threshold_secs {
            format!(
                "{:.1}s / {:.0}s ({:.1}%)",
                duration_secs, threshold_secs, percentage
            )
            .green()
        } else {
            format!(
                "{:.1}s / {:.0}s ({:.1}%)",
                duration_secs, threshold_secs, percentage
            )
            .red()
        };

        println!("{}: {}", "Build Duration".bold(), duration_display);

        // Warnings
        let warnings_display = if self.metrics.warnings.total == 0 {
            format!("{} ✓", self.metrics.warnings.total).green()
        } else {
            format!("{} ⚠", self.metrics.warnings.total).yellow()
        };
        println!("{}: {}", "Warnings".bold(), warnings_display);

        if !self.metrics.warnings.by_category.is_empty() {
            println!("  {}", "By category:".dimmed());
            for (category, count) in &self.metrics.warnings.by_category {
                println!("    {}: {}", category, count);
            }
        }

        // Errors
        let errors_display = if self.metrics.errors.total == 0 {
            format!("{} ✓", self.metrics.errors.total).green()
        } else {
            format!("{} ✗", self.metrics.errors.total).red()
        };
        println!("{}: {}", "Errors".bold(), errors_display);

        if self.metrics.errors.total > 0 {
            println!(
                "  {}: {}",
                "Compilation".dimmed(),
                self.metrics.errors.compilation
            );
            println!("  {}: {}", "Lint".dimmed(), self.metrics.errors.lint);
        }

        // Dependencies
        println!("\n{}", "Dependencies".bold());
        println!(
            "  {}: {}",
            "Total".dimmed(),
            self.metrics.dependencies.total
        );
        println!(
            "  {}: {}",
            "Direct".dimmed(),
            self.metrics.dependencies.direct
        );
        println!(
            "  {}: {}",
            "Transitive".dimmed(),
            self.metrics.dependencies.transitive
        );

        if !self.metrics.dependencies.duplicates.is_empty() {
            println!(
                "  {}: {}",
                "Duplicates".yellow(),
                self.metrics.dependencies.duplicates.len()
            );
            for dup in &self.metrics.dependencies.duplicates {
                println!("    {}: {:?}", dup.name, dup.versions);
            }
        }

        println!("\n{}", "=".repeat(50));
    }

    /// Generate an HTML dashboard report and write it to the specified path
    ///
    /// Creates a self-contained HTML file with:
    /// - Current build status and metrics
    /// - Visual indicators for success/failure
    /// - Formatted tables for warnings and errors
    /// - Dependency information
    ///
    /// # Arguments
    ///
    /// * `output_path` - Path where the HTML report should be written
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The parent directory doesn't exist and cannot be created
    /// - The file cannot be written
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use automation::build::metrics::BuildMetrics;
    /// use automation::build::report::ReportGenerator;
    /// use std::path::Path;
    /// use std::time::Duration;
    ///
    /// let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
    /// let generator = ReportGenerator::new(metrics);
    /// generator.generate_html(Path::new("build-report.html")).unwrap();
    /// ```
    pub fn generate_html(&self, output_path: &Path) -> Result<()> {
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }

        let html = self.generate_html_content();

        // Write to file
        fs::write(output_path, html).with_context(|| {
            format!("Failed to write HTML report to: {}", output_path.display())
        })?;

        Ok(())
    }

    /// Generate the HTML content for the dashboard
    fn generate_html_content(&self) -> String {
        let status_class = if self.metrics.errors.total == 0 {
            "success"
        } else {
            "failure"
        };
        let status_text = if self.metrics.errors.total == 0 {
            "✓ PASSED"
        } else {
            "✗ FAILED"
        };

        let duration_secs = self.metrics.build_duration_seconds;
        let threshold_secs = 120.0;
        let percentage = (duration_secs / threshold_secs) * 100.0;
        let duration_class = if duration_secs < threshold_secs {
            "success"
        } else {
            "failure"
        };

        let warnings_class = if self.metrics.warnings.total == 0 {
            "success"
        } else {
            "warning"
        };

        let errors_class = if self.metrics.errors.total == 0 {
            "success"
        } else {
            "failure"
        };

        let warnings_by_category = self
            .metrics
            .warnings
            .by_category
            .iter()
            .map(|(category, count)| {
                format!(
                    "<tr><td>{}</td><td class=\"number\">{}</td></tr>",
                    category, count
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let warnings_table = if !self.metrics.warnings.by_category.is_empty() {
            format!(
                r#"
                <h3>Warnings by Category</h3>
                <table>
                    <thead>
                        <tr>
                            <th>Category</th>
                            <th>Count</th>
                        </tr>
                    </thead>
                    <tbody>
                        {}
                    </tbody>
                </table>
                "#,
                warnings_by_category
            )
        } else {
            String::new()
        };

        let duplicates_rows = self
            .metrics
            .dependencies
            .duplicates
            .iter()
            .map(|dup| {
                format!(
                    "<tr><td>{}</td><td>{}</td></tr>",
                    dup.name,
                    dup.versions.join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let duplicates_table = if !self.metrics.dependencies.duplicates.is_empty() {
            format!(
                r#"
                <h3>Duplicate Dependencies</h3>
                <table>
                    <thead>
                        <tr>
                            <th>Package</th>
                            <th>Versions</th>
                        </tr>
                    </thead>
                    <tbody>
                        {}
                    </tbody>
                </table>
                "#,
                duplicates_rows
            )
        } else {
            String::new()
        };

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Build Report - {}</title>
    <style>
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
            line-height: 1.6;
            color: #333;
            background: #f5f5f5;
            padding: 20px;
        }}
        .container {{
            max-width: 1200px;
            margin: 0 auto;
            background: white;
            border-radius: 8px;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
            padding: 30px;
        }}
        h1 {{
            color: #2c3e50;
            margin-bottom: 10px;
            font-size: 2em;
        }}
        h2 {{
            color: #34495e;
            margin-top: 30px;
            margin-bottom: 15px;
            padding-bottom: 10px;
            border-bottom: 2px solid #ecf0f1;
        }}
        h3 {{
            color: #34495e;
            margin-top: 20px;
            margin-bottom: 10px;
        }}
        .status {{
            display: inline-block;
            padding: 10px 20px;
            border-radius: 4px;
            font-weight: bold;
            font-size: 1.2em;
            margin: 20px 0;
        }}
        .status.success {{
            background: #d4edda;
            color: #155724;
            border: 1px solid #c3e6cb;
        }}
        .status.failure {{
            background: #f8d7da;
            color: #721c24;
            border: 1px solid #f5c6cb;
        }}
        .metrics {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 20px;
            margin: 20px 0;
        }}
        .metric-card {{
            background: #f8f9fa;
            padding: 20px;
            border-radius: 6px;
            border-left: 4px solid #3498db;
        }}
        .metric-card.success {{
            border-left-color: #27ae60;
        }}
        .metric-card.warning {{
            border-left-color: #f39c12;
        }}
        .metric-card.failure {{
            border-left-color: #e74c3c;
        }}
        .metric-label {{
            font-size: 0.9em;
            color: #7f8c8d;
            text-transform: uppercase;
            letter-spacing: 0.5px;
        }}
        .metric-value {{
            font-size: 2em;
            font-weight: bold;
            color: #2c3e50;
            margin-top: 5px;
        }}
        .metric-detail {{
            font-size: 0.9em;
            color: #7f8c8d;
            margin-top: 5px;
        }}
        table {{
            width: 100%;
            border-collapse: collapse;
            margin: 15px 0;
        }}
        th, td {{
            padding: 12px;
            text-align: left;
            border-bottom: 1px solid #ecf0f1;
        }}
        th {{
            background: #34495e;
            color: white;
            font-weight: 600;
        }}
        tr:hover {{
            background: #f8f9fa;
        }}
        .number {{
            text-align: right;
            font-family: 'Courier New', monospace;
        }}
        .timestamp {{
            color: #7f8c8d;
            font-size: 0.9em;
            margin-bottom: 20px;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>Build Report</h1>
        <div class="timestamp">Generated: {}</div>
        
        <div class="status {}">{}</div>

        <h2>Build Metrics</h2>
        <div class="metrics">
            <div class="metric-card {}">
                <div class="metric-label">Build Duration</div>
                <div class="metric-value">{:.1}s</div>
                <div class="metric-detail">{:.1}% of 120s threshold</div>
            </div>
            
            <div class="metric-card {}">
                <div class="metric-label">Warnings</div>
                <div class="metric-value">{}</div>
                <div class="metric-detail">{}</div>
            </div>
            
            <div class="metric-card {}">
                <div class="metric-label">Errors</div>
                <div class="metric-value">{}</div>
                <div class="metric-detail">{} compilation, {} lint</div>
            </div>
            
            <div class="metric-card">
                <div class="metric-label">Rust Version</div>
                <div class="metric-value" style="font-size: 1.5em;">{}</div>
            </div>
        </div>

        {}

        <h2>Dependencies</h2>
        <div class="metrics">
            <div class="metric-card">
                <div class="metric-label">Total</div>
                <div class="metric-value">{}</div>
            </div>
            <div class="metric-card">
                <div class="metric-label">Direct</div>
                <div class="metric-value">{}</div>
            </div>
            <div class="metric-card">
                <div class="metric-label">Transitive</div>
                <div class="metric-value">{}</div>
            </div>
        </div>

        {}
    </div>
</body>
</html>"#,
            self.metrics.timestamp.format("%Y-%m-%d %H:%M:%S UTC"),
            self.metrics.timestamp.format("%Y-%m-%d %H:%M:%S UTC"),
            status_class,
            status_text,
            duration_class,
            duration_secs,
            percentage,
            warnings_class,
            self.metrics.warnings.total,
            if self.metrics.warnings.total == 0 {
                "No warnings"
            } else {
                "See details below"
            },
            errors_class,
            self.metrics.errors.total,
            self.metrics.errors.compilation,
            self.metrics.errors.lint,
            self.metrics.rust_version,
            warnings_table,
            self.metrics.dependencies.total,
            self.metrics.dependencies.direct,
            self.metrics.dependencies.transitive,
            duplicates_table,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tempfile::TempDir;

    #[test]
    fn test_report_generator_creation() {
        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        assert_eq!(generator.metrics().rust_version, "1.75.0");
        assert_eq!(generator.metrics().build_duration_seconds, 87.0);
    }

    #[test]
    fn test_generate_json_creates_file() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.json");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_json(&output_path).unwrap();

        assert!(output_path.exists());
    }

    #[test]
    fn test_generate_json_creates_parent_directory() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("logs").join("build-report.json");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_json(&output_path).unwrap();

        assert!(output_path.exists());
        assert!(output_path.parent().unwrap().exists());
    }

    #[test]
    fn test_generate_json_valid_format() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.json");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_json(&output_path).unwrap();

        // Read and parse the JSON to verify it's valid
        let content = fs::read_to_string(&output_path).unwrap();
        let parsed: BuildMetrics = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.rust_version, "1.75.0");
        assert_eq!(parsed.build_duration_seconds, 87.0);
    }

    #[test]
    fn test_generate_json_pretty_formatted() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.json");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_json(&output_path).unwrap();

        let content = fs::read_to_string(&output_path).unwrap();

        // Pretty JSON should have newlines and indentation
        assert!(content.contains('\n'));
        assert!(content.contains("  "));
    }

    #[test]
    fn test_print_summary_no_errors() {
        // This test just ensures print_summary doesn't panic
        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        // Should not panic
        generator.print_summary();
    }

    #[test]
    fn test_print_summary_with_warnings() {
        use crate::build::metrics::{DependencyInfo, MetricsCollector};

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_warning("dead_code".to_string());
        collector.record_build(Duration::from_secs(87), 2, 0);

        let metrics = collector.finalize();
        let generator = ReportGenerator::new(metrics);

        // Should not panic
        generator.print_summary();
    }

    #[test]
    fn test_print_summary_with_errors() {
        use crate::build::metrics::MetricsCollector;

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_compilation_error();
        collector.record_lint_error();
        collector.record_build(Duration::from_secs(87), 0, 2);

        let metrics = collector.finalize();
        let generator = ReportGenerator::new(metrics);

        // Should not panic
        generator.print_summary();
    }

    #[test]
    fn test_print_summary_with_dependencies() {
        use crate::build::metrics::{DependencyInfo, DuplicateDependency, MetricsCollector};

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        let duplicates = vec![DuplicateDependency::new(
            "serde".to_string(),
            vec!["1.0.0".to_string(), "1.1.0".to_string()],
        )];
        let dep_info = DependencyInfo::new(42, 15, 27, duplicates);
        collector.record_dependency_info(dep_info);
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();
        let generator = ReportGenerator::new(metrics);

        // Should not panic
        generator.print_summary();
    }

    #[test]
    fn test_generate_html_creates_file() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.html");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_html(&output_path).unwrap();

        assert!(output_path.exists());
    }

    #[test]
    fn test_generate_html_creates_parent_directory() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("reports").join("build-report.html");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_html(&output_path).unwrap();

        assert!(output_path.exists());
        assert!(output_path.parent().unwrap().exists());
    }

    #[test]
    fn test_generate_html_valid_structure() {
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.html");

        let metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        let generator = ReportGenerator::new(metrics);

        generator.generate_html(&output_path).unwrap();

        let content = fs::read_to_string(&output_path).unwrap();

        // Verify HTML structure
        assert!(content.contains("<!DOCTYPE html>"));
        assert!(content.contains("<html"));
        assert!(content.contains("<head>"));
        assert!(content.contains("<body>"));
        assert!(content.contains("Build Report"));
        assert!(content.contains("1.75.0"));
        assert!(content.contains("87"));
    }

    #[test]
    fn test_generate_html_with_warnings() {
        use crate::build::metrics::MetricsCollector;

        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.html");

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_warning("dead_code".to_string());
        collector.record_build(Duration::from_secs(87), 2, 0);

        let metrics = collector.finalize();
        let generator = ReportGenerator::new(metrics);

        generator.generate_html(&output_path).unwrap();

        let content = fs::read_to_string(&output_path).unwrap();

        // Verify warnings are included
        assert!(content.contains("Warnings by Category"));
        assert!(content.contains("unused_variable"));
        assert!(content.contains("dead_code"));
    }

    #[test]
    fn test_generate_html_with_duplicates() {
        use crate::build::metrics::{DependencyInfo, DuplicateDependency, MetricsCollector};

        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("build-report.html");

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        let duplicates = vec![DuplicateDependency::new(
            "serde".to_string(),
            vec!["1.0.0".to_string(), "1.1.0".to_string()],
        )];
        let dep_info = DependencyInfo::new(42, 15, 27, duplicates);
        collector.record_dependency_info(dep_info);
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();
        let generator = ReportGenerator::new(metrics);

        generator.generate_html(&output_path).unwrap();

        let content = fs::read_to_string(&output_path).unwrap();

        // Verify duplicates are included
        assert!(content.contains("Duplicate Dependencies"));
        assert!(content.contains("serde"));
        assert!(content.contains("1.0.0"));
        assert!(content.contains("1.1.0"));
    }

    #[test]
    fn test_snapshot_json_report_basic() {
        use chrono::TimeZone;

        // Create metrics with fixed timestamp for deterministic snapshot
        let mut metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        metrics.timestamp = chrono::Utc
            .with_ymd_and_hms(2024, 11, 18, 10, 30, 0)
            .unwrap();

        let generator = ReportGenerator::new(metrics);
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("report.json");

        generator.generate_json(&output_path).unwrap();
        let content = fs::read_to_string(&output_path).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&content).unwrap();

        insta::assert_json_snapshot!(json_value);
    }

    #[test]
    fn test_snapshot_json_report_with_warnings() {
        use crate::build::metrics::MetricsCollector;
        use chrono::TimeZone;

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_warning("dead_code".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_build(Duration::from_secs(87), 3, 0);

        let mut metrics = collector.finalize();
        metrics.timestamp = chrono::Utc
            .with_ymd_and_hms(2024, 11, 18, 10, 30, 0)
            .unwrap();

        let generator = ReportGenerator::new(metrics);
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("report.json");

        generator.generate_json(&output_path).unwrap();
        let content = fs::read_to_string(&output_path).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&content).unwrap();

        insta::assert_json_snapshot!(json_value);
    }

    #[test]
    fn test_snapshot_json_report_with_errors() {
        use crate::build::metrics::MetricsCollector;
        use chrono::TimeZone;

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_compilation_error();
        collector.record_compilation_error();
        collector.record_lint_error();
        collector.record_build(Duration::from_secs(87), 0, 3);

        let mut metrics = collector.finalize();
        metrics.timestamp = chrono::Utc
            .with_ymd_and_hms(2024, 11, 18, 10, 30, 0)
            .unwrap();

        let generator = ReportGenerator::new(metrics);
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("report.json");

        generator.generate_json(&output_path).unwrap();
        let content = fs::read_to_string(&output_path).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&content).unwrap();

        insta::assert_json_snapshot!(json_value);
    }

    #[test]
    fn test_snapshot_json_report_with_dependencies() {
        use crate::build::metrics::{DependencyInfo, DuplicateDependency, MetricsCollector};
        use chrono::TimeZone;

        let mut collector = MetricsCollector::new("1.75.0".to_string());
        let duplicates = vec![
            DuplicateDependency::new(
                "serde".to_string(),
                vec!["1.0.0".to_string(), "1.1.0".to_string()],
            ),
            DuplicateDependency::new(
                "tokio".to_string(),
                vec!["1.35.0".to_string(), "1.36.0".to_string()],
            ),
        ];
        let dep_info = DependencyInfo::new(42, 15, 27, duplicates);
        collector.record_dependency_info(dep_info);
        collector.record_build(Duration::from_secs(87), 0, 0);

        let mut metrics = collector.finalize();
        metrics.timestamp = chrono::Utc
            .with_ymd_and_hms(2024, 11, 18, 10, 30, 0)
            .unwrap();

        let generator = ReportGenerator::new(metrics);
        let temp_dir = TempDir::new().unwrap();
        let output_path = temp_dir.path().join("report.json");

        generator.generate_json(&output_path).unwrap();
        let content = fs::read_to_string(&output_path).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&content).unwrap();

        insta::assert_json_snapshot!(json_value);
    }

    #[test]
    fn test_snapshot_html_structure() {
        use chrono::TimeZone;

        // Create metrics with fixed timestamp for deterministic snapshot
        let mut metrics = BuildMetrics::new("1.75.0".to_string(), Duration::from_secs(87));
        metrics.timestamp = chrono::Utc
            .with_ymd_and_hms(2024, 11, 18, 10, 30, 0)
            .unwrap();

        let generator = ReportGenerator::new(metrics);
        let html = generator.generate_html_content();

        // Snapshot the HTML structure (not styling)
        // We'll verify key structural elements are present
        insta::assert_snapshot!(html);
    }
}
