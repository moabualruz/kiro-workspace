//! Unit tests for dependency updates report generator
//!
//! Tests the report generator functionality including:
//! - Report structure and completeness
//! - Markdown formatting
//! - JSON export
//! - Summary generation

use workspace_tools::infrastructure::dependency_updates::{
    prelude::*,
    types::{BreakingChangeCategory, DependencyUpdateDetail},
};

#[test]
fn test_report_generator_creation() {
    let generator = DefaultReportGenerator::new();
    // Verify generator can be created
    assert_eq!(std::mem::size_of_val(&generator), 0); // Zero-sized type
}

#[test]
fn test_generate_report_empty() {
    let generator = DefaultReportGenerator::new();
    let report = generator
        .generate_report(&[], &[], &[], BuildStatus::Success, TestStatus::AllPassed)
        .expect("Report generation should succeed");

    assert_eq!(report.dependencies_scanned, 0);
    assert_eq!(report.dependencies_updated, 0);
    assert_eq!(report.breaking_changes_found, 0);
    assert_eq!(report.build_status, BuildStatus::Success);
    assert_eq!(report.test_status, TestStatus::AllPassed);
    assert!(report.details.is_empty());
}

#[test]
fn test_generate_report_with_single_dependency() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);

    let report = generator
        .generate_report(
            &[dep],
            &[],
            &[],
            BuildStatus::Success,
            TestStatus::AllPassed,
        )
        .expect("Report generation should succeed");

    assert_eq!(report.dependencies_scanned, 1);
    assert_eq!(report.dependencies_updated, 1);
    assert_eq!(report.breaking_changes_found, 0);
}

#[test]
fn test_generate_report_with_multiple_dependencies() {
    let generator = DefaultReportGenerator::new();
    let deps = vec![
        Dependency::new("serde", "1.0.0", "1.1.0", true),
        Dependency::new("tokio", "1.0.0", "1.0.0", true), // No update
        Dependency::new("regex", "1.5.0", "1.6.0", false), // Transitive
    ];

    let report = generator
        .generate_report(&deps, &[], &[], BuildStatus::Success, TestStatus::AllPassed)
        .expect("Report generation should succeed");

    assert_eq!(report.dependencies_scanned, 3);
    assert_eq!(report.dependencies_updated, 2); // serde and regex
}

#[test]
fn test_generate_report_with_breaking_changes() {
    let generator = DefaultReportGenerator::new();
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed");

    let report = generator
        .generate_report(
            &[],
            &[change],
            &[],
            BuildStatus::Success,
            TestStatus::AllPassed,
        )
        .expect("Report generation should succeed");

    assert_eq!(report.breaking_changes_found, 1);
}

#[test]
fn test_generate_report_with_build_failure() {
    let generator = DefaultReportGenerator::new();
    let build_status = BuildStatus::Failed(vec!["error: cannot find function".to_string()]);

    let report = generator
        .generate_report(&[], &[], &[], build_status, TestStatus::AllPassed)
        .expect("Report generation should succeed");

    assert_eq!(
        report.build_status,
        BuildStatus::Failed(vec!["error: cannot find function".to_string()])
    );
}

#[test]
fn test_generate_report_with_test_failure() {
    let generator = DefaultReportGenerator::new();
    let test_status = TestStatus::SomeFailed(vec!["test_serialization failed".to_string()]);

    let report = generator
        .generate_report(&[], &[], &[], BuildStatus::Success, test_status)
        .expect("Report generation should succeed");

    assert_eq!(
        report.test_status,
        TestStatus::SomeFailed(vec!["test_serialization failed".to_string()])
    );
}

#[test]
fn test_generate_markdown_empty_report() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new();

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    // Verify structure
    assert!(markdown.contains("# Dependency Update Report"));
    assert!(markdown.contains("## Summary"));
    assert!(markdown.contains("## Build Status"));
    assert!(markdown.contains("## Test Status"));
}

#[test]
fn test_generate_markdown_includes_timestamp() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new();

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("**Generated**:"));
}

#[test]
fn test_generate_markdown_includes_summary_statistics() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new()
        .with_dependencies_scanned(10)
        .with_dependencies_updated(5)
        .with_breaking_changes_found(2);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("- **Dependencies Scanned**: 10"));
    assert!(markdown.contains("- **Dependencies Updated**: 5"));
    assert!(markdown.contains("- **Breaking Changes Found**: 2"));
}

#[test]
fn test_generate_markdown_with_single_dependency() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .with_dependencies_updated(1)
        .add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("## Dependency Updates"));
    assert!(markdown.contains("### serde"));
    assert!(markdown.contains("- **Current Version**: 1.0.0"));
    assert!(markdown.contains("- **Latest Version**: 1.1.0"));
    assert!(markdown.contains("- **Type**: Direct"));
}

#[test]
fn test_generate_markdown_with_transitive_dependency() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("regex", "1.5.0", "1.6.0", false);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new().add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("- **Type**: Transitive"));
}

#[test]
fn test_generate_markdown_with_features() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
        .with_features(vec!["derive".to_string(), "json".to_string()]);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new().add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("- **Features**: derive, json"));
}

#[test]
fn test_generate_markdown_with_yanked_version() {
    let generator = DefaultReportGenerator::new();
    let mut dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    dep.yanked = true;
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new().add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("- **Status**: ⚠️ Yanked"));
}

#[test]
fn test_generate_markdown_with_breaking_changes() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "2.0.0", true);
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_category(BreakingChangeCategory::ApiChange)
        .with_severity(Severity::High)
        .with_migration_guide("Update your code to use new API");

    let detail = DependencyUpdateDetail::new(dep).add_breaking_change(change);

    let report = UpdateReport::new()
        .with_breaking_changes_found(1)
        .add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("#### Breaking Changes"));
    assert!(markdown.contains("- **API Change**: API changed"));
    assert!(markdown.contains("- **Severity**: High"));
    assert!(markdown.contains("- **Migration Guide**: Update your code to use new API"));
}

#[test]
fn test_generate_markdown_with_migration_steps() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "2.0.0", true);
    let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_migration_guide("Update your code");

    let detail = DependencyUpdateDetail::new(dep).add_breaking_change(change);

    let report = UpdateReport::new()
        .with_breaking_changes_found(1)
        .add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("## Migration Steps"));
    assert!(markdown.contains("1. **serde** (1.0.0): API changed"));
    assert!(markdown.contains("- Update your code"));
}

#[test]
fn test_generate_markdown_with_build_success() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new().with_build_status(BuildStatus::Success);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("✅ Build succeeded"));
}

#[test]
fn test_generate_markdown_with_build_failure() {
    let generator = DefaultReportGenerator::new();
    let build_status = BuildStatus::Failed(vec![
        "error: cannot find function `old_function`".to_string(),
        "error: type mismatch".to_string(),
    ]);

    let report = UpdateReport::new().with_build_status(build_status);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("❌ Build failed with the following errors:"));
    assert!(markdown.contains("- error: cannot find function `old_function`"));
    assert!(markdown.contains("- error: type mismatch"));
}

#[test]
fn test_generate_markdown_with_test_success() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new().with_test_status(TestStatus::AllPassed);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("✅ All tests passed"));
}

#[test]
fn test_generate_markdown_with_test_failure() {
    let generator = DefaultReportGenerator::new();
    let test_status = TestStatus::SomeFailed(vec![
        "test_serialization failed".to_string(),
        "test_deserialization failed".to_string(),
    ]);

    let report = UpdateReport::new().with_test_status(test_status);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("❌ Some tests failed:"));
    assert!(markdown.contains("- test_serialization failed"));
    assert!(markdown.contains("- test_deserialization failed"));
}

#[test]
fn test_generate_json_empty_report() {
    let generator = DefaultReportGenerator::new();
    let report = UpdateReport::new();

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    // Verify it's valid JSON
    let parsed: UpdateReport =
        serde_json::from_str(&json).expect("JSON should deserialize to UpdateReport");

    assert_eq!(parsed.dependencies_scanned, 0);
}

#[test]
fn test_generate_json_with_dependencies() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .with_dependencies_updated(1)
        .add_detail(detail);

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    // Verify JSON is valid and contains expected data
    let parsed: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    assert_eq!(parsed.dependencies_scanned, 1);
    assert_eq!(parsed.dependencies_updated, 1);
    assert_eq!(parsed.details.len(), 1);
    assert_eq!(parsed.details[0].dependency.name, "serde");
    assert_eq!(parsed.details[0].dependency.current_version, "1.0.0");
    assert_eq!(parsed.details[0].dependency.latest_version, "1.1.0");
}

#[test]
fn test_generate_json_roundtrip() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep);

    let original_report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .with_dependencies_updated(1)
        .add_detail(detail);

    let json = generator
        .generate_json(&original_report)
        .expect("JSON generation should succeed");

    let deserialized: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    assert_eq!(
        original_report.dependencies_scanned,
        deserialized.dependencies_scanned
    );
    assert_eq!(
        original_report.dependencies_updated,
        deserialized.dependencies_updated
    );
    assert_eq!(original_report.details.len(), deserialized.details.len());
}

#[test]
fn test_generate_json_with_breaking_changes() {
    let generator = DefaultReportGenerator::new();
    let _change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
        .with_category(BreakingChangeCategory::ApiChange)
        .with_severity(Severity::High);

    let report = UpdateReport::new().with_breaking_changes_found(1);

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    // Verify JSON is valid and contains expected data
    let parsed: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    assert_eq!(parsed.breaking_changes_found, 1);
}

#[test]
fn test_generate_json_with_build_failure() {
    let generator = DefaultReportGenerator::new();
    let build_status = BuildStatus::Failed(vec!["error: test".to_string()]);

    let report = UpdateReport::new().with_build_status(build_status);

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    let parsed: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    match parsed.build_status {
        BuildStatus::Failed(errors) => {
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0], "error: test");
        },
        _ => panic!("Expected build failure"),
    }
}

#[test]
fn test_generate_json_with_test_failure() {
    let generator = DefaultReportGenerator::new();
    let test_status = TestStatus::SomeFailed(vec!["test failed".to_string()]);

    let report = UpdateReport::new().with_test_status(test_status);

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    let parsed: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    match parsed.test_status {
        TestStatus::SomeFailed(failures) => {
            assert_eq!(failures.len(), 1);
            assert_eq!(failures[0], "test failed");
        },
        _ => panic!("Expected test failure"),
    }
}

#[test]
fn test_markdown_formatting_consistency() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    // Verify markdown structure
    let lines: Vec<&str> = markdown.lines().collect();
    assert!(!lines.is_empty());

    // Verify headers are present
    let has_main_header = lines.iter().any(|l| l.starts_with("# "));
    let has_sections = lines.iter().any(|l| l.starts_with("## "));
    assert!(has_main_header, "Should have main header");
    assert!(has_sections, "Should have section headers");
}

#[test]
fn test_report_with_multiple_breaking_changes() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "2.0.0", true);
    let change1 = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed");
    let change2 = BreakingChange::new("serde", "1.0.0", "2.0.0", "Behavior changed")
        .with_category(BreakingChangeCategory::BehaviorChange);

    let detail = DependencyUpdateDetail::new(dep)
        .add_breaking_change(change1)
        .add_breaking_change(change2);

    let report = UpdateReport::new()
        .with_breaking_changes_found(2)
        .add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("API Change"));
    assert!(markdown.contains("Behavior Change"));
}

#[test]
fn test_report_with_dependency_error() {
    let generator = DefaultReportGenerator::new();
    let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
    let detail = DependencyUpdateDetail::new(dep).with_error("Update failed: version conflict");

    let report = UpdateReport::new().add_detail(detail);

    let markdown = generator
        .generate_markdown(&report)
        .expect("Markdown generation should succeed");

    assert!(markdown.contains("⚠️ **Error**: Update failed: version conflict"));
}

#[test]
fn test_json_preserves_all_fields() {
    let generator = DefaultReportGenerator::new();
    let dep =
        Dependency::new("serde", "1.0.0", "1.1.0", true).with_features(vec!["derive".to_string()]);
    let detail = DependencyUpdateDetail::new(dep);

    let report = UpdateReport::new()
        .with_dependencies_scanned(1)
        .with_dependencies_updated(1)
        .add_detail(detail);

    let json = generator
        .generate_json(&report)
        .expect("JSON generation should succeed");

    let parsed: UpdateReport = serde_json::from_str(&json).expect("JSON should deserialize");

    assert_eq!(parsed.details[0].dependency.features.len(), 1);
    assert_eq!(parsed.details[0].dependency.features[0], "derive");
}
