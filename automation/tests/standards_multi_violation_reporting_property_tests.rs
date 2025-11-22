//! Property-based tests for multi-violation reporting
//!
//! **Feature: standards-enforcement, Property 6: Multi-Violation Reporting**
//!
//! These tests verify the correctness properties of multi-violation reporting:
//! - Property 6: Multi-Violation Reporting - All violations should be reported in a single message organized by severity

use workspace_tools::standards::enforcement_types::{
    CodeLocation, StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::multi_violation_reporter::{
    DefaultMultiViolationReporter, MultiViolationReportConfig, MultiViolationReporter,
};
use workspace_tools::standards::organization::{
    DefaultViolationOrganizer, ViolationOrganizer, ViolationsByFile, ViolationsBySeverity,
    ViolationsByStandard,
};
use workspace_tools::standards::summary_generator::{
    AffectedFilesSummary, CompleteSummary, DefaultSummaryGenerator, RemediationSummary,
    SeverityBreakdown, SummaryGenerator, ViolationCountsSummary,
};

// ============================================================================
// Property 6: Multi-Violation Reporting
// ============================================================================
//
// **Property**: *For any* code with multiple standard violations, all violations
// should be reported in a single error message organized by severity (critical first,
// then errors, then warnings, then info).
//
// **Validates: Requirements F4-2-4.3**
//
// Test Strategy: Generate violations with different severities and verify that:
// 1. All violations are included in the report
// 2. Violations are organized by severity
// 3. Severity order is correct (critical first)
// 4. Violations within each severity are properly grouped

fn create_test_violation(
    standard_id: &str,
    severity: ViolationSeverity,
    message: &str,
    file: &str,
    line: usize,
) -> StandardViolation {
    let location = CodeLocation::new(file.to_string(), line, 10, "let x = 5;".to_string());
    StandardViolation::new(
        standard_id.to_string(),
        "Test Standard".to_string(),
        "test-rule".to_string(),
        severity,
        location,
        message.to_string(),
        "let x = 5;".to_string(),
    )
}

// ============================================================================
// Test 1: All violations are included in report
// ============================================================================

#[test]
fn property_all_violations_included_in_report() {
    // Create violations with different severities
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Info,
            "Violation 4",
            "file2.rs",
            55,
        ),
    ];

    let reporter = DefaultMultiViolationReporter::new();
    let report = reporter.generate_report(&violations);

    // Verify all violations are mentioned in the report
    assert!(
        report.contains("Violation 1"),
        "Critical violation should be in report"
    );
    assert!(
        report.contains("Violation 2"),
        "Error violation should be in report"
    );
    assert!(
        report.contains("Violation 3"),
        "Warning violation should be in report"
    );
    assert!(
        report.contains("Violation 4"),
        "Info violation should be in report"
    );

    // Verify summary counts are correct
    assert!(
        report.contains("4 total violations"),
        "Report should show total count"
    );
    assert!(
        report.contains("1 critical"),
        "Report should show critical count"
    );
}

// ============================================================================
// Test 2: Violations are organized by severity
// ============================================================================

#[test]
fn property_violations_organized_by_severity() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Info,
            "Info violation",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Critical,
            "Critical violation",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Warning violation",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Error,
            "Error violation",
            "file2.rs",
            55,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    let grouped = organizer.group_by_severity(&violations);

    // Verify all severity groups exist
    assert!(grouped.get_severity(ViolationSeverity::Critical).is_some());
    assert!(grouped.get_severity(ViolationSeverity::Error).is_some());
    assert!(grouped.get_severity(ViolationSeverity::Warning).is_some());
    assert!(grouped.get_severity(ViolationSeverity::Info).is_some());

    // Verify counts are correct
    assert_eq!(grouped.count_for_severity(ViolationSeverity::Critical), 1);
    assert_eq!(grouped.count_for_severity(ViolationSeverity::Error), 1);
    assert_eq!(grouped.count_for_severity(ViolationSeverity::Warning), 1);
    assert_eq!(grouped.count_for_severity(ViolationSeverity::Info), 1);
}

// ============================================================================
// Test 3: Severity order is correct (critical first)
// ============================================================================

#[test]
fn property_severity_order_critical_first() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Info,
            "Info violation",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Critical,
            "Critical violation",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Warning violation",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Error,
            "Error violation",
            "file2.rs",
            55,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    let grouped = organizer.group_by_severity(&violations);
    let ordered = grouped.in_severity_order();

    // Verify order: Critical -> Error -> Warning -> Info
    assert_eq!(ordered[0].0, ViolationSeverity::Critical);
    assert_eq!(ordered[1].0, ViolationSeverity::Error);
    assert_eq!(ordered[2].0, ViolationSeverity::Warning);
    assert_eq!(ordered[3].0, ViolationSeverity::Info);
}

// ============================================================================
// Test 4: Violations sorted by severity in list
// ============================================================================

#[test]
fn property_violations_sorted_by_severity() {
    let mut violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Info,
            "Info violation",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Critical,
            "Critical violation",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Warning violation",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Error,
            "Error violation",
            "file2.rs",
            55,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    organizer.sort_by_severity(&mut violations);

    // Verify order after sorting
    assert_eq!(violations[0].severity, ViolationSeverity::Critical);
    assert_eq!(violations[1].severity, ViolationSeverity::Error);
    assert_eq!(violations[2].severity, ViolationSeverity::Warning);
    assert_eq!(violations[3].severity, ViolationSeverity::Info);
}

// ============================================================================
// Test 5: Violations grouped by standard
// ============================================================================

#[test]
fn property_violations_grouped_by_standard() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "naming",
            ViolationSeverity::Warning,
            "Violation 3",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Info,
            "Violation 4",
            "file2.rs",
            55,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    let grouped = organizer.group_by_standard(&violations);

    // Verify grouping
    assert_eq!(grouped.count_for_standard("naming"), 2);
    assert_eq!(grouped.count_for_standard("formatting"), 1);
    assert_eq!(grouped.count_for_standard("documentation"), 1);

    // Verify all violations are accounted for
    let total: usize = grouped.groups.iter().map(|(_, v)| v.len()).sum();
    assert_eq!(total, 4);
}

// ============================================================================
// Test 6: Violations grouped by file
// ============================================================================

#[test]
fn property_violations_grouped_by_file() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Info,
            "Violation 4",
            "file2.rs",
            55,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    let grouped = organizer.group_by_file(&violations);

    // Verify grouping
    assert_eq!(grouped.count_for_file("file1.rs"), 2);
    assert_eq!(grouped.count_for_file("file2.rs"), 2);

    // Verify all violations are accounted for
    let total: usize = grouped.groups.iter().map(|(_, v)| v.len()).sum();
    assert_eq!(total, 4);
}

// ============================================================================
// Test 7: Summary statistics are accurate
// ============================================================================

#[test]
fn property_summary_statistics_accurate() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file2.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Info,
            "Violation 4",
            "file2.rs",
            55,
        ),
    ];

    let generator = DefaultSummaryGenerator::new();
    let summary = generator.generate_complete_summary(&violations);

    // Verify counts
    assert_eq!(summary.violation_counts.total_violations, 4);
    assert_eq!(summary.severity_breakdown.critical_count, 1);
    assert_eq!(summary.severity_breakdown.error_count, 1);
    assert_eq!(summary.severity_breakdown.warning_count, 1);
    assert_eq!(summary.severity_breakdown.info_count, 1);
    assert_eq!(summary.affected_files.total_files, 2);
}

// ============================================================================
// Test 8: Pagination works correctly
// ============================================================================

#[test]
fn property_pagination_includes_all_violations() {
    let mut violations = Vec::new();
    for i in 0..50 {
        violations.push(create_test_violation(
            "naming",
            ViolationSeverity::Warning,
            &format!("Violation {}", i),
            "file.rs",
            42 + i,
        ));
    }

    let reporter = DefaultMultiViolationReporter::new();
    let total_pages = reporter.get_total_pages(&violations);

    // Verify all violations are covered by pagination
    let mut total_violations_in_pages = 0;
    for page in 1..=total_pages {
        let report = reporter.generate_paginated_report(&violations, page);
        // Count violations in this page (rough count by looking for "Violation")
        let count = report.matches("Violation").count();
        total_violations_in_pages += count;
    }

    // Should have at least covered all violations
    assert!(total_violations_in_pages >= violations.len());
}

// ============================================================================
// Test 9: Empty violations handled correctly
// ============================================================================

#[test]
fn property_empty_violations_handled() {
    let violations: Vec<StandardViolation> = vec![];

    let reporter = DefaultMultiViolationReporter::new();
    let report = reporter.generate_report(&violations);

    assert_eq!(report, "No violations detected.");

    let generator = DefaultSummaryGenerator::new();
    let summary = generator.generate_complete_summary(&violations);

    assert_eq!(summary.violation_counts.total_violations, 0);
    assert_eq!(summary.severity_breakdown.critical_count, 0);
}

// ============================================================================
// Test 10: Large violation sets handled correctly
// ============================================================================

#[test]
fn property_large_violation_sets_handled() {
    let mut violations = Vec::new();

    // Create 100 violations with mixed severities
    for i in 0..100 {
        let severity = match i % 4 {
            0 => ViolationSeverity::Critical,
            1 => ViolationSeverity::Error,
            2 => ViolationSeverity::Warning,
            _ => ViolationSeverity::Info,
        };

        violations.push(create_test_violation(
            &format!("standard-{}", i % 10),
            severity,
            &format!("Violation {}", i),
            &format!("file-{}.rs", i % 5),
            42 + i,
        ));
    }

    let organizer = DefaultViolationOrganizer::new();
    let stats = organizer.calculate_statistics(&violations);

    // Verify statistics are correct
    assert_eq!(stats.total_violations, 100);
    assert_eq!(stats.critical_count, 25);
    assert_eq!(stats.error_count, 25);
    assert_eq!(stats.warning_count, 25);
    assert_eq!(stats.info_count, 25);
    assert_eq!(stats.affected_files, 5);
    assert_eq!(stats.affected_standards, 10);
}

// ============================================================================
// Test 11: Severity breakdown percentages are accurate
// ============================================================================

#[test]
fn property_severity_breakdown_percentages_accurate() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Critical,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file2.rs",
            50,
        ),
    ];

    let generator = DefaultSummaryGenerator::new();
    let breakdown = generator.generate_severity_breakdown(&violations);

    // Verify percentages (2 critical out of 3 = 66.67%)
    assert!((breakdown.critical_percentage - 66.67).abs() < 0.1);
    assert!((breakdown.warning_percentage - 33.33).abs() < 0.1);
}

// ============================================================================
// Test 12: Most affected file is correctly identified
// ============================================================================

#[test]
fn property_most_affected_file_identified() {
    let violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file1.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            45,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file1.rs",
            50,
        ),
        create_test_violation(
            "style",
            ViolationSeverity::Info,
            "Violation 4",
            "file2.rs",
            55,
        ),
    ];

    let generator = DefaultSummaryGenerator::new();
    let files = generator.generate_affected_files(&violations);

    assert_eq!(files.most_affected_file, Some("file1.rs".to_string()));
    assert_eq!(files.most_affected_file_count, 3);
}

// ============================================================================
// Test 13: Violations sorted by location
// ============================================================================

#[test]
fn property_violations_sorted_by_location() {
    let mut violations = vec![
        create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            "file2.rs",
            42,
        ),
        create_test_violation(
            "formatting",
            ViolationSeverity::Error,
            "Violation 2",
            "file1.rs",
            50,
        ),
        create_test_violation(
            "documentation",
            ViolationSeverity::Warning,
            "Violation 3",
            "file1.rs",
            45,
        ),
    ];

    let organizer = DefaultViolationOrganizer::new();
    organizer.sort_by_location(&mut violations);

    // Verify order: file1.rs line 45, file1.rs line 50, file2.rs line 42
    assert_eq!(violations[0].location.file, "file1.rs");
    assert_eq!(violations[0].location.line, 45);
    assert_eq!(violations[1].location.file, "file1.rs");
    assert_eq!(violations[1].location.line, 50);
    assert_eq!(violations[2].location.file, "file2.rs");
    assert_eq!(violations[2].location.line, 42);
}

// ============================================================================
// Test 14: Report generation with custom config
// ============================================================================

#[test]
fn property_report_generation_with_custom_config() {
    let mut violations = Vec::new();
    for i in 0..30 {
        violations.push(create_test_violation(
            "naming",
            ViolationSeverity::Warning,
            &format!("Violation {}", i),
            "file.rs",
            42 + i,
        ));
    }

    let config = MultiViolationReportConfig {
        max_detailed_violations: 100,
        enable_pagination: true,
        violations_per_page: 10,
        group_by_standard: true,
        sort_by_severity: true,
    };

    let reporter = DefaultMultiViolationReporter::with_config(config);
    let total_pages = reporter.get_total_pages(&violations);

    // With 30 violations and 10 per page, should have 3 pages
    assert_eq!(total_pages, 3);
}
