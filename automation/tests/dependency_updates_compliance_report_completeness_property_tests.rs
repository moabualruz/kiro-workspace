//! Property-based tests for compliance report completeness
//!
//! **Feature: f20-dependency-security, Property 4: Compliance Report Completeness**
//! **Validates: Requirements F20-4.1, F20-4.2, F20-4.3**
//!
//! Property: For any compliance verification run, the generated report SHALL include:
//! pass/fail status for all checked standards, identification of specific standards violated,
//! and remediation steps for each violation.

use proptest::prelude::*;
use workspace_tools::infrastructure::dependency_updates::{
    prelude::*,
    types::Dependency,
};

/// Strategy for generating valid dependency names
fn dependency_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_-]{0,20}".prop_map(|s| s.to_string())
}

/// Strategy for generating valid semantic versions
fn version_strategy() -> impl Strategy<Value = String> {
    (1..10u32, 0..20u32, 0..20u32)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Strategy for generating dependencies
fn dependency_strategy() -> impl Strategy<Value = Dependency> {
    (
        dependency_name_strategy(),
        version_strategy(),
        version_strategy(),
        any::<bool>(),
    )
        .prop_map(|(name, current, latest, is_direct)| {
            Dependency::new(name, current, latest, is_direct)
        })
}

proptest! {
    /// Property: Compliance report includes all checked standards
    ///
    /// For any set of dependencies, the generated compliance report
    /// SHALL include all standards that were checked.
    #[test]
    fn prop_compliance_report_includes_all_standards(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let checker = DefaultComplianceChecker::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Verify report includes all standards
        assert!(!report.standards_checked.is_empty(), "Standards checked should not be empty");
        assert!(
            report.standards_checked.contains(&"no-vulnerabilities".to_string()),
            "Should check no-vulnerabilities standard"
        );
        assert!(
            report.standards_checked.contains(&"maintained-crates".to_string()),
            "Should check maintained-crates standard"
        );
        assert!(
            report.standards_checked.contains(&"documented-crates".to_string()),
            "Should check documented-crates standard"
        );
    }

    /// Property: Compliance report includes results for all standards
    ///
    /// For any compliance check, the report SHALL include a result
    /// for each standard that was checked.
    #[test]
    fn prop_compliance_report_has_result_for_each_standard(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let checker = DefaultComplianceChecker::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Verify each standard has a result
        assert_eq!(
            report.results.len(),
            report.standards_checked.len(),
            "Should have a result for each standard checked"
        );

        for result in &report.results {
            assert!(
                report.standards_checked.contains(&result.standard),
                "Result standard should be in standards_checked"
            );
        }
    }

    /// Property: Compliance report includes remediation steps
    ///
    /// For any compliance check, the report SHALL include remediation
    /// steps for each result.
    #[test]
    fn prop_compliance_report_includes_remediation_steps(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let checker = DefaultComplianceChecker::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Verify each result has remediation steps
        for result in &report.results {
            assert!(
                !result.remediation_steps.is_empty(),
                "Result for {} should have remediation steps",
                result.standard
            );
        }
    }

    /// Property: Compliance report has overall status
    ///
    /// For any compliance check, the report SHALL have an overall
    /// compliance status that reflects the combined status of all results.
    #[test]
    fn prop_compliance_report_has_overall_status(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let checker = DefaultComplianceChecker::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Verify overall status is set
        match report.overall_status {
            ComplianceStatus::Pass | ComplianceStatus::Fail | ComplianceStatus::PartialPass => {
                // Valid status
            }
        }

        // Verify overall status is consistent with results
        let all_pass = report.results.iter().all(|r| r.status == ComplianceStatus::Pass);
        let any_fail = report.results.iter().any(|r| r.status == ComplianceStatus::Fail);

        if all_pass {
            assert_eq!(
                report.overall_status,
                ComplianceStatus::Pass,
                "Overall status should be Pass when all results pass"
            );
        } else if any_fail {
            assert_eq!(
                report.overall_status,
                ComplianceStatus::Fail,
                "Overall status should be Fail when any result fails"
            );
        }
    }

    /// Property: Compliance report includes dependencies count
    ///
    /// For any compliance check, the report SHALL include the count
    /// of dependencies that were checked.
    #[test]
    fn prop_compliance_report_includes_dependencies_count(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let checker = DefaultComplianceChecker::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Verify dependencies count matches
        assert_eq!(
            report.dependencies_checked,
            dependencies.len(),
            "Dependencies checked should match input count"
        );
    }

    /// Property: Markdown report includes all standards
    ///
    /// For any compliance report, the generated markdown SHALL include
    /// all standards that were checked.
    #[test]
    fn prop_markdown_includes_all_standards(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let reporter = DefaultComplianceReporter::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        let markdown = reporter
            .generate_report(&report)
            .expect("Markdown generation should succeed");

        // Verify all standards are in the markdown
        assert!(markdown.contains("Security Compliance Report"), "Missing report title");
        assert!(markdown.contains("Standards Checked"), "Missing standards section");
        assert!(
            markdown.contains("no-vulnerabilities"),
            "Should include no-vulnerabilities standard"
        );
        assert!(
            markdown.contains("maintained-crates"),
            "Should include maintained-crates standard"
        );
        assert!(
            markdown.contains("documented-crates"),
            "Should include documented-crates standard"
        );
    }

    /// Property: Markdown report includes compliance results
    ///
    /// For any compliance report, the generated markdown SHALL include
    /// the status of each compliance check.
    #[test]
    fn prop_markdown_includes_compliance_results(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let reporter = DefaultComplianceReporter::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        let markdown = reporter
            .generate_report(&report)
            .expect("Markdown generation should succeed");

        // Verify compliance results section exists
        assert!(markdown.contains("Compliance Results"), "Missing compliance results section");

        // Verify each result is documented
        for result in &report.results {
            assert!(
                markdown.contains(&result.standard),
                "Markdown should include standard: {}",
                result.standard
            );
            assert!(
                markdown.contains(&result.status.to_string()),
                "Markdown should include status for {}",
                result.standard
            );
        }
    }

    /// Property: JSON report is valid and roundtrips
    ///
    /// For any compliance report, the generated JSON SHALL be valid JSON
    /// that can be deserialized back to a ComplianceReport with the same data.
    #[test]
    fn prop_json_report_roundtrips(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let reporter = DefaultComplianceReporter::new();

        let original_report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        let json = reporter
            .generate_json_report(&original_report)
            .expect("JSON generation should succeed");

        // Verify JSON is valid
        let deserialized: ComplianceReport = serde_json::from_str(&json)
            .expect("JSON should deserialize to ComplianceReport");

        // Verify key fields match
        assert_eq!(
            original_report.report_id,
            deserialized.report_id,
            "Report ID should match"
        );
        assert_eq!(
            original_report.dependencies_checked,
            deserialized.dependencies_checked,
            "Dependencies checked should match"
        );
        assert_eq!(
            original_report.standards_checked.len(),
            deserialized.standards_checked.len(),
            "Standards checked count should match"
        );
        assert_eq!(
            original_report.results.len(),
            deserialized.results.len(),
            "Results count should match"
        );
        assert_eq!(
            original_report.overall_status,
            deserialized.overall_status,
            "Overall status should match"
        );
    }

    /// Property: Certificate generation only succeeds when all checks pass
    ///
    /// For any compliance report, certificate generation SHALL only succeed
    /// when the overall status is Pass.
    #[test]
    fn prop_certificate_generation_requires_all_pass(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let generator = DefaultCertificateGenerator::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Try to generate certificate
        let result = generator.generate(&report);

        // If all checks pass, certificate should be generated
        if report.overall_status == ComplianceStatus::Pass {
            assert!(
                result.is_ok(),
                "Certificate generation should succeed when all checks pass"
            );
            let cert = result.unwrap();
            assert!(cert.is_valid(), "Generated certificate should be valid");
        } else {
            assert!(
                result.is_err(),
                "Certificate generation should fail when checks don't all pass"
            );
        }
    }

    /// Property: Certificate includes all verified standards
    ///
    /// For any compliance report that passes all checks, the generated
    /// certificate SHALL include all standards that were verified.
    #[test]
    fn prop_certificate_includes_all_standards(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let generator = DefaultCertificateGenerator::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        // Only test if all checks pass
        if report.overall_status == ComplianceStatus::Pass {
            let cert = generator
                .generate(&report)
                .expect("Certificate generation should succeed");

            // Verify all standards are in the certificate
            for standard in &report.standards_checked {
                assert!(
                    cert.standards_verified.contains(standard),
                    "Certificate should include standard: {}",
                    standard
                );
            }
        }
    }

    /// Property: Markdown report includes remediation steps
    ///
    /// For any compliance report, the generated markdown SHALL include
    /// remediation steps for each result.
    #[test]
    fn prop_markdown_includes_remediation_steps(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
    ) {
        let checker = DefaultComplianceChecker::new();
        let reporter = DefaultComplianceReporter::new();

        let report = checker
            .check_all(&dependencies)
            .expect("Compliance check should succeed");

        let markdown = reporter
            .generate_report(&report)
            .expect("Markdown generation should succeed");

        // Verify remediation steps are included
        for result in &report.results {
            if !result.remediation_steps.is_empty() {
                assert!(
                    markdown.contains("Remediation Steps"),
                    "Markdown should include remediation steps section"
                );
                for step in &result.remediation_steps {
                    assert!(
                        markdown.contains(step),
                        "Markdown should include remediation step: {}",
                        step
                    );
                }
            }
        }
    }
}
