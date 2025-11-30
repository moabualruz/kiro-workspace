//! Property-based tests for Error Reporter
//!
//! **Feature: f22-quality-checks, Property 4: Error Messages Are Actionable**
//! **Validates: Requirements F22-1.2, F22-2.2, F22-3.2, F22-4.2**

use std::path::PathBuf;
use std::time::Duration;
use workspace_tools::infrastructure::quality_checks::{
    CheckResult, CheckType, DefaultErrorReporter, ErrorReporter, QualityCheckResult, Severity,
    Violation,
};

#[test]
fn test_reporter_formats_json() {
    // Property 4: Error Messages Are Actionable
    // For any quality check result, the error reporter SHALL format it as JSON
    // with all necessary information for automated processing.

    let reporter = DefaultErrorReporter::new();

    let result = QualityCheckResult::new(
        CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
    );

    let json = reporter.format_json(&result);

    // Verify JSON contains required fields
    assert!(
        json.contains("overall_status"),
        "JSON should contain overall_status"
    );
    assert!(json.contains("checks"), "JSON should contain checks");
    assert!(
        json.contains("total_violations"),
        "JSON should contain total_violations"
    );
}

#[test]
fn test_reporter_formats_text() {
    // Property 4 (extended): Error messages are human-readable
    // For any quality check result, the error reporter SHALL format it as
    // human-readable text with clear structure.

    let reporter = DefaultErrorReporter::new();

    let result = QualityCheckResult::new(
        CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
    );

    let text = reporter.format_text(&result);

    // Verify text contains required sections
    assert!(
        text.contains("Quality Check Results"),
        "Text should contain title"
    );
    assert!(
        text.contains("Summary"),
        "Text should contain summary section"
    );
}

#[test]
fn test_reporter_formats_console() {
    // Property 4 (extended): Error messages include visual indicators
    // For any quality check result, the error reporter SHALL format it for
    // console output with visual indicators.

    let reporter = DefaultErrorReporter::new();

    let result = QualityCheckResult::new(
        CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
    );

    let console = reporter.format_console(&result);

    // Verify console output contains visual indicators
    assert!(
        console.contains("✓"),
        "Console should contain success indicator"
    );
    assert!(
        console.contains("Quality Check Results"),
        "Console should contain title"
    );
}

#[test]
fn test_reporter_includes_violation_details() {
    // Property 4 (extended): Violations include actionable details
    // For any violation, the error reporter SHALL include file location,
    // line number, and remediation suggestion.

    let reporter = DefaultErrorReporter::new();

    let mut formatting_result = CheckResult::new(CheckType::Formatting);
    formatting_result.violations.push(
        Violation::new(
            PathBuf::from("src/main.rs"),
            Severity::Error,
            "File not formatted",
        )
        .with_line(42)
        .with_suggestion("Run 'rustfmt src/main.rs'"),
    );

    let result = QualityCheckResult::new(
        formatting_result,
        CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
        CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
    );

    let text = reporter.format_text(&result);

    // Verify violation details are included
    assert!(text.contains("src/main.rs"), "Should include file path");
    assert!(text.contains("42"), "Should include line number");
    assert!(
        text.contains("rustfmt"),
        "Should include remediation suggestion"
    );
}
