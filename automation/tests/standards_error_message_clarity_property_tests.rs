use proptest::prelude::*;
use workspace_tools::standards::{
    StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::violation_reporting::DefaultMultiViolationReporter;
use workspace_tools::standards::remediation::DefaultRemediationEngine;
use workspace_tools::standards::violation_formatting::DefaultViolationFormatter;
use workspace_tools::standards::violation_reporting::MultiViolationReporter;
use workspace_tools::standards::remediation::RemediationEngine;
use workspace_tools::standards::violation_formatting::ViolationFormatter;

// Strategy for generating valid file paths
fn arb_file_path() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("test.ts".to_string()),
        Just("src/main.rs".to_string()),
        Just("lib/utils.py".to_string()),
        Just("src/services/user.service.ts".to_string()),
        Just("main.go".to_string()),
        Just("App.java".to_string()),
        Just("index.tsx".to_string()),
        Just("helpers.js".to_string()),
    ]
}

// Strategy for generating violation messages
fn arb_violation_message() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("Variable names must use camelCase".to_string()),
        Just("Function names must use snake_case".to_string()),
        Just("Class names must use PascalCase".to_string()),
        Just("Line exceeds maximum length of 120 characters".to_string()),
        Just("Missing documentation for public function".to_string()),
        Just("Indentation must be 2 spaces".to_string()),
        Just("Trailing whitespace detected".to_string()),
    ]
}

// Strategy for generating standard IDs
fn arb_standard_id() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("naming".to_string()),
        Just("formatting".to_string()),
        Just("documentation".to_string()),
        Just("style".to_string()),
    ]
}

// Strategy for generating violations
fn arb_violation() -> impl Strategy<Value = StandardViolation> {
    (
        arb_standard_id(),
        arb_violation_message(),
        arb_file_path(),
        1usize..1000,
        1usize..200,
    )
        .prop_map(|(standard_id, message, file, line, column)| {
            let location = CodeLocation::new(file, line, column, "code snippet".to_string());
            StandardViolation::new(
                standard_id.clone(),
                format!("{} Standard", standard_id),
                "test-rule".to_string(),
                ViolationSeverity::Warning,
                location,
                message,
                "code snippet".to_string(),
            )
        })
}

// Property 1: Error messages must include standard name
// For any violation, the formatted error message should include the standard name
proptest! {
    #[test]
    fn prop_error_message_includes_standard_name(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new();
        let message = formatter.format_violation(&violation, 1);

        // The formatted message should include the standard ID
        prop_assert!(
            message.contains(&violation.standard_id),
            "Error message should include standard ID: {}",
            violation.standard_id
        );
    }
}

// Property 2: Error messages must include violation location
// For any violation, the formatted error message should include file, line, and column
proptest! {
    #[test]
    fn prop_error_message_includes_location(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new();
        let message = formatter.format_violation(&violation, 1);

        // The formatted message should include file location
        prop_assert!(
            message.contains(&violation.location.file),
            "Error message should include file: {}",
            violation.location.file
        );

        // The formatted message should include line number
        prop_assert!(
            message.contains(&violation.location.line.to_string()),
            "Error message should include line number: {}",
            violation.location.line
        );

        // The formatted message should include column number
        prop_assert!(
            message.contains(&violation.location.column.to_string()),
            "Error message should include column number: {}",
            violation.location.column
        );
    }
}

// Property 3: Error messages must include violation message
// For any violation, the formatted error message should include the violation message
proptest! {
    #[test]
    fn prop_error_message_includes_violation_message(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new();
        let message = formatter.format_violation(&violation, 1);

        // The formatted message should include the violation message
        prop_assert!(
            message.contains(&violation.message),
            "Error message should include violation message: {}",
            violation.message
        );
    }
}

// Property 4: Remediation suggestions should be generated for all violations
// For any violation, the remediation engine should generate a suggestion
proptest! {
    #[test]
    fn prop_remediation_suggestion_generated(violation in arb_violation()) {
        let engine = DefaultRemediationEngine::new();
        let suggestion = engine.generate_suggestion(&violation);

        // A suggestion should be generated for any violation
        prop_assert!(
            suggestion.is_some(),
            "Remediation engine should generate suggestion for violation: {}",
            violation.message
        );
    }
}

// Property 5: Multi-violation reports must include all violations
// For any set of violations, the report should include all of them
proptest! {
    #[test]
    fn prop_multi_violation_report_includes_all_violations(
        violations in prop::collection::vec(arb_violation(), 1..10)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let report = reporter.generate_report(&violations);

        // The report should include the total violation count
        prop_assert!(
            report.contains(&violations.len().to_string()),
            "Report should include total violation count: {}",
            violations.len()
        );

        // The report should include each violation's standard ID
        for violation in &violations {
            prop_assert!(
                report.contains(&violation.standard_id),
                "Report should include standard ID: {}",
                violation.standard_id
            );
        }
    }
}

// Property 6: Multi-violation reports must organize by severity
// For any set of violations with different severities, they should be organized by severity
proptest! {
    #[test]
    fn prop_multi_violation_report_organized_by_severity(
        violations in prop::collection::vec(arb_violation(), 1..10)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let report = reporter.generate_report(&violations);

        // The report should contain severity groupings
        prop_assert!(
            report.contains("Violations by Severity"),
            "Report should organize violations by severity"
        );
    }
}

// Property 7: Multi-violation reports must organize by standard
// For any set of violations from different standards, they should be organized by standard
proptest! {
    #[test]
    fn prop_multi_violation_report_organized_by_standard(
        violations in prop::collection::vec(arb_violation(), 1..10)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let report = reporter.generate_report(&violations);

        // The report should contain standard groupings
        prop_assert!(
            report.contains("Violations by Standard"),
            "Report should organize violations by standard"
        );
    }
}

// Property 8: Error message formatting should be consistent
// For any violation, formatting it multiple times should produce the same result
proptest! {
    #[test]
    fn prop_error_message_formatting_is_consistent(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new();
        let message1 = formatter.format_violation(&violation, 1);
        let message2 = formatter.format_violation(&violation, 1);

        // Formatting the same violation twice should produce identical results
        prop_assert_eq!(
            message1, message2,
            "Error message formatting should be consistent"
        );
    }
}

// Property 9: Summary should accurately count violations by severity
// For any set of violations, the summary should correctly count each severity level
proptest! {
    #[test]
    fn prop_summary_counts_violations_correctly(
        violations in prop::collection::vec(arb_violation(), 1..10)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let summary = reporter.generate_summary(&violations);

        // Total violations should match the input count
        prop_assert_eq!(
            summary.total_violations,
            violations.len(),
            "Summary should count total violations correctly"
        );

        // Sum of severity counts should equal total
        let severity_sum = summary.critical_count
            + summary.error_count
            + summary.warning_count
            + summary.info_count;
        prop_assert_eq!(
            severity_sum,
            violations.len(),
            "Sum of severity counts should equal total violations"
        );
    }
}

// Property 10: Formatter should handle empty violations gracefully
// For an empty violation list, the formatter should return a sensible message
proptest! {
    #[test]
    fn prop_formatter_handles_empty_violations(_unit in Just(())) {
        let formatter = DefaultViolationFormatter::new();
        let message = formatter.format_violations(&[]);

        // Should return a sensible message for empty violations
        prop_assert!(
            message.contains("No violations") || message.is_empty(),
            "Formatter should handle empty violations gracefully"
        );
    }
}

// Property 11: Remediation suggestions should be non-empty strings
// For any violation, generated suggestions should be non-empty
proptest! {
    #[test]
    fn prop_remediation_suggestions_are_non_empty(violation in arb_violation()) {
        let engine = DefaultRemediationEngine::new();
        if let Some(suggestion) = engine.generate_suggestion(&violation) {
            // Suggestion should not be empty
            prop_assert!(
                !suggestion.trim().is_empty(),
                "Remediation suggestion should not be empty"
            );

            // Suggestion should be reasonably short (< 500 chars)
            prop_assert!(
                suggestion.len() < 500,
                "Remediation suggestion should be reasonably short"
            );
        }
    }
}

// Property 12: Error messages should include code snippets when available
// For any violation with a code snippet, the formatted message should include it
proptest! {
    #[test]
    fn prop_error_message_includes_code_snippet(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new().with_snippets(true);
        let message = formatter.format_violation(&violation, 1);

        // If code snippet is provided, it should be in the message
        if !violation.code_snippet.is_empty() {
            prop_assert!(
                message.contains("Code:") || message.contains(&violation.code_snippet),
                "Error message should include code snippet when available"
            );
        }
    }
}

// Property 13: Pagination should work correctly
// For any set of violations, pagination should split them correctly
proptest! {
    #[test]
    fn prop_pagination_splits_violations_correctly(
        violations in prop::collection::vec(arb_violation(), 1..50)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let total_pages = reporter.get_total_pages(&violations);

        // Total pages should be at least 1
        prop_assert!(
            total_pages >= 1,
            "Total pages should be at least 1"
        );

        // For 20 violations per page, pages should be calculated correctly
        let expected_pages = (violations.len() + 19) / 20;
        prop_assert_eq!(
            total_pages,
            expected_pages,
            "Pagination should calculate pages correctly"
        );
    }
}

// Property 14: Grouped violations should preserve all violations
// For any set of violations, grouping should not lose any violations
proptest! {
    #[test]
    fn prop_grouping_preserves_all_violations(
        violations in prop::collection::vec(arb_violation(), 1..10)
    ) {
        let reporter = DefaultMultiViolationReporter::new();
        let groups_by_standard = reporter.group_by_standard(&violations);

        // Count total violations in groups
        let total_in_groups: usize = groups_by_standard
            .iter()
            .map(|(_, group)| group.len())
            .sum();

        // Should match original count
        prop_assert_eq!(
            total_in_groups,
            violations.len(),
            "Grouping should preserve all violations"
        );
    }
}

// Property 15: Error message clarity - all required information present
// For any violation, the error message should contain all required information
proptest! {
    #[test]
    fn prop_error_message_has_all_required_info(violation in arb_violation()) {
        let formatter = DefaultViolationFormatter::new();
        let message = formatter.format_violation(&violation, 1);

        // Check for required information
        let has_standard = message.contains(&violation.standard_id);
        let has_location = message.contains(&violation.location.file)
            && message.contains(&violation.location.line.to_string());
        let has_message = message.contains(&violation.message);

        prop_assert!(
            has_standard && has_location && has_message,
            "Error message should include standard, location, and message"
        );
    }
}
