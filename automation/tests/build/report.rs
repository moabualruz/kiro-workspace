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
        use crate::build::metrics::MetricsCollector;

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

