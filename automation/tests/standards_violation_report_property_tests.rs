//! Property-based tests for violation report completeness and metadata inclusion
//!
//! **Feature: standards-validation, Property 3: Violation Report Completeness**
//! **Feature: standards-validation, Property 4: Violation Metadata Inclusion**
//!
//! These tests verify the correctness properties of violation reporting:
//! - Property 3: Violation Report Completeness - All violations should be included in the report
//! - Property 4: Violation Metadata Inclusion - All violations should include required metadata

use proptest::prelude::*;
use std::collections::HashMap;
use workspace_tools::standards::enforcement_types::{CodeLocation, ViolationSeverity};
use workspace_tools::standards::validation_models::{Violation, ViolationReport};

// ============================================================================
// Generators for property-based testing
// ============================================================================

/// Generate a random CodeLocation
fn arb_code_location() -> impl Strategy<Value = CodeLocation> {
    (
        "src/[a-z_]{1,20}\\.rs",
        1usize..1000,
        1usize..100,
        "[a-z_]{1,20}\\s*=\\s*[0-9]{1,3}",
    )
        .prop_map(|(file, line, column, context)| {
            CodeLocation::new(file.to_string(), line, column, context.to_string())
        })
}

/// Generate a random ViolationSeverity
fn arb_violation_severity() -> impl Strategy<Value = ViolationSeverity> {
    prop_oneof![
        Just(ViolationSeverity::Critical),
        Just(ViolationSeverity::Error),
        Just(ViolationSeverity::Warning),
        Just(ViolationSeverity::Info),
    ]
}

/// Generate a random Violation
fn arb_violation() -> impl Strategy<Value = Violation> {
    (
        "[a-z_]{1,20}",
        "[a-z_]{1,20}",
        "[a-z_]{1,20}",
        arb_code_location(),
        "[a-z_]{1,50}",
        "[a-z_]{1,50}",
        arb_violation_severity(),
    )
        .prop_map(
            |(rule_id, rule_name, message, location, code_snippet, _file, severity)| {
                Violation::new(
                    rule_id.to_string(),
                    rule_name.to_string(),
                    severity,
                    location,
                    message.to_string(),
                    code_snippet.to_string(),
                )
            },
        )
}

// ============================================================================
// Property 3: Violation Report Completeness
// ============================================================================
//
// For any validation result, the generated report SHALL include all detected
// violations, categorized by severity and file, with violation count matching
// the actual violations found.
//
// Test Strategy: Generate a collection of violations and verify that:
// 1. All violations are included in the report
// 2. Violations are correctly categorized by severity
// 3. Violations are correctly categorized by file
// 4. Total violation count matches the number of violations added
// 5. Severity counts are accurate

#[test]
fn property_all_violations_included_in_report() {
    // Create a report and add violations
    let mut report = ViolationReport::new();

    let location1 = CodeLocation::new(
        "src/main.rs".to_string(),
        42,
        10,
        "let MyVar = 5;".to_string(),
    );

    let location2 = CodeLocation::new(
        "src/utils.rs".to_string(),
        15,
        5,
        "let AnotherVar = 10;".to_string(),
    );

    let violation1 = Violation::new(
        "naming-camel".to_string(),
        "Camel Case Naming".to_string(),
        ViolationSeverity::Warning,
        location1,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    let violation2 = Violation::new(
        "naming-camel".to_string(),
        "Camel Case Naming".to_string(),
        ViolationSeverity::Warning,
        location2,
        "Variable names must use camelCase".to_string(),
        "let AnotherVar = 10;".to_string(),
    );

    report.add_violation(violation1.clone());
    report.add_violation(violation2.clone());

    // Verify all violations are in the report
    assert_eq!(
        report.total_violations, 2,
        "Report should contain all violations"
    );
    assert_eq!(
        report.violations.len(),
        2,
        "Violations list should contain all violations"
    );

    // Verify violations are in the report
    assert!(
        report.violations.iter().any(|v| v.id == violation1.id),
        "First violation should be in report"
    );
    assert!(
        report.violations.iter().any(|v| v.id == violation2.id),
        "Second violation should be in report"
    );
}

proptest! {
    #[test]
    fn prop_all_violations_included_in_report(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Verify total count matches
        assert_eq!(
            report.total_violations,
            violations.len(),
            "Report should include all violations"
        );

        // Verify all violations are in the violations list
        assert_eq!(
            report.violations.len(),
            violations.len(),
            "Violations list should contain all violations"
        );

        // Verify each violation is in the report
        for violation in violations.iter() {
            assert!(
                report.violations.iter().any(|v| v.id == violation.id),
                "Violation {} should be in report",
                violation.id
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_violations_categorized_by_severity(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Count violations by severity in the original list
        let mut expected_counts: HashMap<String, usize> = HashMap::new();
        for violation in violations.iter() {
            let severity_str = violation.severity.to_string();
            *expected_counts.entry(severity_str).or_insert(0) += 1;
        }

        // Verify severity counts match
        for (severity, expected_count) in expected_counts.iter() {
            let actual_count = report
                .violations_by_severity
                .get(severity)
                .copied()
                .unwrap_or(0);
            assert_eq!(
                actual_count, *expected_count,
                "Severity {} count should match",
                severity
            );
        }

        // Verify total severity counts match total violations
        let total_by_severity: usize = report.violations_by_severity.values().sum();
        assert_eq!(
            total_by_severity, report.total_violations,
            "Sum of severity counts should equal total violations"
        );
    }
}

proptest! {
    #[test]
    fn prop_violations_categorized_by_file(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Count violations by file in the original list
        let mut expected_file_counts: HashMap<String, usize> = HashMap::new();
        for violation in violations.iter() {
            let file = violation.location.file.clone();
            *expected_file_counts.entry(file).or_insert(0) += 1;
        }

        // Verify file counts match
        for (file, expected_count) in expected_file_counts.iter() {
            let actual_count = report
                .violations_by_file
                .get(file)
                .map(|v| v.len())
                .unwrap_or(0);
            assert_eq!(
                actual_count, *expected_count,
                "File {} count should match",
                file
            );
        }

        // Verify total file violations match total violations
        let total_by_file: usize = report
            .violations_by_file
            .values()
            .map(|v| v.len())
            .sum();
        assert_eq!(
            total_by_file, report.total_violations,
            "Sum of file violations should equal total violations"
        );
    }
}

proptest! {
    #[test]
    fn prop_violations_categorized_by_rule(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Count violations by rule in the original list
        let mut expected_rule_counts: HashMap<String, usize> = HashMap::new();
        for violation in violations.iter() {
            let rule_id = violation.rule_id.clone();
            *expected_rule_counts.entry(rule_id).or_insert(0) += 1;
        }

        // Verify rule counts match
        for (rule_id, expected_count) in expected_rule_counts.iter() {
            let actual_count = report
                .violations_by_rule
                .get(rule_id)
                .map(|v| v.len())
                .unwrap_or(0);
            assert_eq!(
                actual_count, *expected_count,
                "Rule {} count should match",
                rule_id
            );
        }

        // Verify total rule violations match total violations
        let total_by_rule: usize = report
            .violations_by_rule
            .values()
            .map(|v| v.len())
            .sum();
        assert_eq!(
            total_by_rule, report.total_violations,
            "Sum of rule violations should equal total violations"
        );
    }
}

// ============================================================================
// Property 4: Violation Metadata Inclusion
// ============================================================================
//
// For any violation reported, the system SHALL include the violated standard
// rule name, rule identifier, and description of the violation.
//
// Test Strategy: Generate violations and verify that:
// 1. All violations have rule_id set
// 2. All violations have rule_name set
// 3. All violations have message set
// 4. All violations have location information
// 5. All violations have code_snippet set

#[test]
fn property_violation_has_required_metadata() {
    let location = CodeLocation::new(
        "src/main.rs".to_string(),
        42,
        10,
        "let MyVar = 5;".to_string(),
    );

    let violation = Violation::new(
        "naming-camel".to_string(),
        "Camel Case Naming".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    // Verify all required metadata is present
    assert!(!violation.rule_id.is_empty(), "Violation must have rule_id");
    assert!(
        !violation.rule_name.is_empty(),
        "Violation must have rule_name"
    );
    assert!(!violation.message.is_empty(), "Violation must have message");
    assert!(
        !violation.location.file.is_empty(),
        "Violation must have file"
    );
    assert!(
        violation.location.line > 0,
        "Violation must have line number"
    );
    assert!(
        violation.location.column > 0,
        "Violation must have column number"
    );
    assert!(
        !violation.code_snippet.is_empty(),
        "Violation must have code_snippet"
    );
}

proptest! {
    #[test]
    fn prop_all_violations_have_required_metadata(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        for violation in violations.iter() {
            // Verify rule_id is present and non-empty
            assert!(
                !violation.rule_id.is_empty(),
                "Violation must have non-empty rule_id"
            );

            // Verify rule_name is present and non-empty
            assert!(
                !violation.rule_name.is_empty(),
                "Violation must have non-empty rule_name"
            );

            // Verify message is present and non-empty
            assert!(
                !violation.message.is_empty(),
                "Violation must have non-empty message"
            );

            // Verify location information is present
            assert!(
                !violation.location.file.is_empty(),
                "Violation must have non-empty file"
            );
            assert!(
                violation.location.line > 0,
                "Violation must have positive line number"
            );
            assert!(
                violation.location.column > 0,
                "Violation must have positive column number"
            );

            // Verify code_snippet is present and non-empty
            assert!(
                !violation.code_snippet.is_empty(),
                "Violation must have non-empty code_snippet"
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_violation_metadata_preserved_in_report(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Verify metadata is preserved for each violation in the report
        for (i, original_violation) in violations.iter().enumerate() {
            let reported_violation = &report.violations[i];

            // Verify rule_id is preserved
            assert_eq!(
                reported_violation.rule_id, original_violation.rule_id,
                "rule_id should be preserved in report"
            );

            // Verify rule_name is preserved
            assert_eq!(
                reported_violation.rule_name, original_violation.rule_name,
                "rule_name should be preserved in report"
            );

            // Verify message is preserved
            assert_eq!(
                reported_violation.message, original_violation.message,
                "message should be preserved in report"
            );

            // Verify location is preserved
            assert_eq!(
                reported_violation.location.file, original_violation.location.file,
                "file should be preserved in report"
            );
            assert_eq!(
                reported_violation.location.line, original_violation.location.line,
                "line should be preserved in report"
            );
            assert_eq!(
                reported_violation.location.column, original_violation.location.column,
                "column should be preserved in report"
            );

            // Verify code_snippet is preserved
            assert_eq!(
                reported_violation.code_snippet, original_violation.code_snippet,
                "code_snippet should be preserved in report"
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_violation_report_has_accurate_statistics(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Verify total_violations count is accurate
        assert_eq!(
            report.total_violations,
            violations.len(),
            "total_violations should match number of violations added"
        );

        // Verify violations_by_severity is accurate
        let mut expected_severity_counts: HashMap<String, usize> = HashMap::new();
        for violation in violations.iter() {
            let severity_str = violation.severity.to_string();
            *expected_severity_counts.entry(severity_str).or_insert(0) += 1;
        }

        for (severity, expected_count) in expected_severity_counts.iter() {
            let actual_count = report
                .violations_by_severity
                .get(severity)
                .copied()
                .unwrap_or(0);
            assert_eq!(
                actual_count, *expected_count,
                "violations_by_severity[{}] should be accurate",
                severity
            );
        }

        // Verify violations_by_file is accurate
        let mut expected_file_violations: HashMap<String, Vec<String>> = HashMap::new();
        for violation in violations.iter() {
            expected_file_violations
                .entry(violation.location.file.clone())
                .or_insert_with(Vec::new)
                .push(violation.id.clone());
        }

        for (file, expected_ids) in expected_file_violations.iter() {
            let actual_violations = report
                .violations_by_file
                .get(file)
                .map(|v| v.iter().map(|v| v.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default();

            assert_eq!(
                actual_violations.len(),
                expected_ids.len(),
                "violations_by_file[{}] should have correct count",
                file
            );
        }

        // Verify violations_by_rule is accurate
        let mut expected_rule_violations: HashMap<String, Vec<String>> = HashMap::new();
        for violation in violations.iter() {
            expected_rule_violations
                .entry(violation.rule_id.clone())
                .or_insert_with(Vec::new)
                .push(violation.id.clone());
        }

        for (rule_id, expected_ids) in expected_rule_violations.iter() {
            let actual_violations = report
                .violations_by_rule
                .get(rule_id)
                .map(|v| v.iter().map(|v| v.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default();

            assert_eq!(
                actual_violations.len(),
                expected_ids.len(),
                "violations_by_rule[{}] should have correct count",
                rule_id
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_violation_report_sorting_by_severity(
        violations in prop::collection::vec(arb_violation(), 1..20)
    ) {
        let mut report = ViolationReport::new();

        // Add all violations to the report
        for violation in violations.iter() {
            report.add_violation(violation.clone());
        }

        // Sort violations by severity and location
        report.sort_by_severity_and_location();

        // Verify violations are sorted by severity (critical first)
        let mut prev_severity = ViolationSeverity::Critical;
        for violation in report.violations.iter() {
            // Severity should be in descending order (critical > error > warning > info)
            assert!(
                violation.severity <= prev_severity,
                "Violations should be sorted by severity (critical first)"
            );
            prev_severity = violation.severity.clone();
        }

        // Verify violations with same severity are sorted by location
        let mut prev_file = String::new();
        let mut prev_line = 0;
        let mut prev_severity_for_location = ViolationSeverity::Critical;
        for violation in report.violations.iter() {
            // When severity changes, reset the file and line tracking
            if violation.severity != prev_severity_for_location {
                prev_file = String::new();
                prev_line = 0;
                prev_severity_for_location = violation.severity.clone();
            }

            // Within the same severity level, check file and line ordering
            if violation.location.file == prev_file {
                assert!(
                    violation.location.line >= prev_line,
                    "Violations in same file should be sorted by line number"
                );
                prev_line = violation.location.line;
            } else {
                prev_file = violation.location.file.clone();
                prev_line = violation.location.line;
            }
        }
    }
}

#[test]
fn property_violation_report_deduplication() {
    let mut report = ViolationReport::new();

    let location = CodeLocation::new(
        "src/main.rs".to_string(),
        42,
        10,
        "let MyVar = 5;".to_string(),
    );

    let violation1 = Violation::new(
        "naming-camel".to_string(),
        "Camel Case Naming".to_string(),
        ViolationSeverity::Warning,
        location.clone(),
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    let violation2 = Violation::new(
        "naming-camel".to_string(),
        "Camel Case Naming".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    // Add the same violation twice
    report.add_violation(violation1);
    report.add_violation(violation2);

    // Both should be in the report (no automatic deduplication at add time)
    assert_eq!(
        report.total_violations, 2,
        "Report should contain both violations"
    );

    // But they should have the same ID
    assert_eq!(
        report.violations[0].id, report.violations[1].id,
        "Duplicate violations should have the same ID"
    );
}
