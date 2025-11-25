//! Property-based tests for dependency updates report completeness
//!
//! **Feature: f6-dependency-updates, Property 7: Report Completeness**
//! **Validates: Requirements F6-4.4**
//!
//! Property: For any dependency update operation, the generated report SHALL include:
//! dependency list, version changes, breaking changes identified, migration steps, and test results.

use proptest::prelude::*;
use workspace_tools::infrastructure::dependency_updates::{
    prelude::*,
    types::{BreakingChangeCategory, DependencyUpdateDetail},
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

/// Strategy for generating breaking changes
fn breaking_change_strategy() -> impl Strategy<Value = BreakingChange> {
    (
        dependency_name_strategy(),
        version_strategy(),
        version_strategy(),
        ".*",
    )
        .prop_map(|(name, from, to, desc)| {
            BreakingChange::new(name, from, to, desc)
                .with_category(BreakingChangeCategory::ApiChange)
        })
}

/// Strategy for generating dependency update details
fn dependency_update_detail_strategy() -> impl Strategy<Value = DependencyUpdateDetail> {
    (
        dependency_strategy(),
        prop::option::of(breaking_change_strategy()),
    )
        .prop_map(|(dep, breaking_change)| {
            let mut detail = DependencyUpdateDetail::new(dep);
            if let Some(change) = breaking_change {
                detail = detail.add_breaking_change(change);
            }
            detail
        })
}

proptest! {
    /// Property: Report includes all required sections
    ///
    /// For any set of dependencies and breaking changes, the generated report
    /// SHALL include all required sections: dependency list, version changes,
    /// breaking changes, migration steps, and test results.
    #[test]
    fn prop_report_includes_all_required_sections(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
        breaking_changes in prop::collection::vec(breaking_change_strategy(), 0..5),
        details in prop::collection::vec(dependency_update_detail_strategy(), 0..10),
    ) {
        let generator = DefaultReportGenerator::new();

        let report = generator
            .generate_report(
                &dependencies,
                &breaking_changes,
                &details,
                BuildStatus::Success,
                TestStatus::AllPassed,
            )
            .expect("Report generation should succeed");

        // Verify report includes all required fields
        assert_eq!(report.dependencies_scanned, dependencies.len());
        assert_eq!(report.breaking_changes_found, breaking_changes.len());
        assert_eq!(report.details.len(), details.len());
        assert_eq!(report.build_status, BuildStatus::Success);
        assert_eq!(report.test_status, TestStatus::AllPassed);
    }

    /// Property: Markdown report includes all required sections
    ///
    /// For any update report, the generated markdown SHALL include:
    /// - Header with title
    /// - Summary section with statistics
    /// - Dependency updates section (if any)
    /// - Build status section
    /// - Test status section
    /// - Migration steps section (if breaking changes exist)
    #[test]
    fn prop_markdown_includes_all_required_sections(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
        breaking_changes in prop::collection::vec(breaking_change_strategy(), 0..3),
        details in prop::collection::vec(dependency_update_detail_strategy(), 0..5),
    ) {
        let generator = DefaultReportGenerator::new();

        let report = generator
            .generate_report(
                &dependencies,
                &breaking_changes,
                &details,
                BuildStatus::Success,
                TestStatus::AllPassed,
            )
            .expect("Report generation should succeed");

        let markdown = generator
            .generate_markdown(&report)
            .expect("Markdown generation should succeed");

        // Verify all required sections are present
        assert!(markdown.contains("# Dependency Update Report"), "Missing report title");
        assert!(markdown.contains("## Summary"), "Missing summary section");
        assert!(markdown.contains("- **Dependencies Scanned**:"), "Missing dependencies scanned");
        assert!(markdown.contains("- **Dependencies Updated**:"), "Missing dependencies updated");
        assert!(markdown.contains("- **Breaking Changes Found**:"), "Missing breaking changes count");
        assert!(markdown.contains("- **Build Status**:"), "Missing build status");
        assert!(markdown.contains("- **Test Status**:"), "Missing test status");
        assert!(markdown.contains("## Build Status"), "Missing build status section");
        assert!(markdown.contains("## Test Status"), "Missing test status section");

        // If there are breaking changes, migration steps should be present
        if !breaking_changes.is_empty() {
            assert!(markdown.contains("## Migration Steps"), "Missing migration steps section");
        }
    }

    /// Property: JSON report is valid and roundtrips
    ///
    /// For any update report, the generated JSON SHALL be valid JSON that
    /// can be deserialized back to an UpdateReport with the same data.
    #[test]
    fn prop_json_report_roundtrips(
        dependencies in prop::collection::vec(dependency_strategy(), 0..5),
        breaking_changes in prop::collection::vec(breaking_change_strategy(), 0..3),
        details in prop::collection::vec(dependency_update_detail_strategy(), 0..5),
    ) {
        let generator = DefaultReportGenerator::new();

        let original_report = generator
            .generate_report(
                &dependencies,
                &breaking_changes,
                &details,
                BuildStatus::Success,
                TestStatus::AllPassed,
            )
            .expect("Report generation should succeed");

        let json = generator
            .generate_json(&original_report)
            .expect("JSON generation should succeed");

        // Verify JSON is valid
        let deserialized: UpdateReport = serde_json::from_str(&json)
            .expect("JSON should deserialize to UpdateReport");

        // Verify key fields match
        assert_eq!(
            original_report.dependencies_scanned,
            deserialized.dependencies_scanned,
            "Dependencies scanned should match"
        );
        assert_eq!(
            original_report.dependencies_updated,
            deserialized.dependencies_updated,
            "Dependencies updated should match"
        );
        assert_eq!(
            original_report.breaking_changes_found,
            deserialized.breaking_changes_found,
            "Breaking changes found should match"
        );
        assert_eq!(
            original_report.details.len(),
            deserialized.details.len(),
            "Details length should match"
        );
    }

    /// Property: Report correctly counts updated dependencies
    ///
    /// For any set of dependencies, the report SHALL count only those
    /// dependencies where current_version != latest_version as updated.
    #[test]
    fn prop_report_counts_updated_dependencies_correctly(
        dependencies in prop::collection::vec(dependency_strategy(), 0..10),
    ) {
        let generator = DefaultReportGenerator::new();

        let report = generator
            .generate_report(
                &dependencies,
                &[],
                &[],
                BuildStatus::Success,
                TestStatus::AllPassed,
            )
            .expect("Report generation should succeed");

        let expected_updated = dependencies
            .iter()
            .filter(|d| d.has_update())
            .count();

        assert_eq!(
            report.dependencies_updated, expected_updated,
            "Updated count should match dependencies with updates"
        );
    }

    /// Property: Markdown includes dependency details
    ///
    /// For any dependency in the report, the markdown SHALL include
    /// the dependency name, current version, and latest version.
    #[test]
    fn prop_markdown_includes_dependency_details(
        dependencies in prop::collection::vec(dependency_strategy(), 1..5),
    ) {
        let generator = DefaultReportGenerator::new();

        let details: Vec<_> = dependencies
            .iter()
            .map(|d| DependencyUpdateDetail::new(d.clone()))
            .collect();

        let report = UpdateReport::new()
            .with_dependencies_scanned(dependencies.len())
            .with_dependencies_updated(
                dependencies.iter().filter(|d| d.has_update()).count()
            );

        let mut report = report;
        for detail in &details {
            report = report.add_detail(detail.clone());
        }

        let markdown = generator
            .generate_markdown(&report)
            .expect("Markdown generation should succeed");

        // Verify each dependency's details are in the markdown
        for dep in &dependencies {
            assert!(
                markdown.contains(&dep.name),
                "Markdown should include dependency name: {}",
                dep.name
            );
            assert!(
                markdown.contains(&dep.current_version),
                "Markdown should include current version: {}",
                dep.current_version
            );
            assert!(
                markdown.contains(&dep.latest_version),
                "Markdown should include latest version: {}",
                dep.latest_version
            );
        }
    }

    /// Property: Report handles build failures correctly
    ///
    /// For any report with build failures, the markdown SHALL include
    /// the build failure status and error messages.
    #[test]
    fn prop_report_includes_build_failures(
        errors in prop::collection::vec(".*", 1..3),
    ) {
        let generator = DefaultReportGenerator::new();
        let build_status = BuildStatus::Failed(errors.clone());

        let report = UpdateReport::new()
            .with_build_status(build_status);

        let markdown = generator
            .generate_markdown(&report)
            .expect("Markdown generation should succeed");

        // Verify build failure is indicated
        assert!(
            markdown.contains("❌ Build failed"),
            "Markdown should indicate build failure"
        );

        // Verify error messages are included
        for error in &errors {
            assert!(
                markdown.contains(error),
                "Markdown should include error message: {}",
                error
            );
        }
    }

    /// Property: Report handles test failures correctly
    ///
    /// For any report with test failures, the markdown SHALL include
    /// the test failure status and failure messages.
    #[test]
    fn prop_report_includes_test_failures(
        failures in prop::collection::vec(".*", 1..3),
    ) {
        let generator = DefaultReportGenerator::new();
        let test_status = TestStatus::SomeFailed(failures.clone());

        let report = UpdateReport::new()
            .with_test_status(test_status);

        let markdown = generator
            .generate_markdown(&report)
            .expect("Markdown generation should succeed");

        // Verify test failure is indicated
        assert!(
            markdown.contains("❌ Some tests failed"),
            "Markdown should indicate test failures"
        );

        // Verify failure messages are included
        for failure in &failures {
            assert!(
                markdown.contains(failure),
                "Markdown should include failure message: {}",
                failure
            );
        }
    }

    /// Property: Report includes breaking change details
    ///
    /// For any breaking change in the report, the markdown SHALL include
    /// the dependency name, version range, description, and migration guide.
    #[test]
    fn prop_markdown_includes_breaking_change_details(
        breaking_changes in prop::collection::vec(breaking_change_strategy(), 1..3),
    ) {
        let generator = DefaultReportGenerator::new();

        let details: Vec<_> = breaking_changes
            .iter()
            .map(|change| {
                let dep = Dependency::new(
                    &change.dependency,
                    &change.from_version,
                    &change.to_version,
                    true,
                );
                DependencyUpdateDetail::new(dep)
                    .add_breaking_change(change.clone())
            })
            .collect();

        let mut report = UpdateReport::new()
            .with_breaking_changes_found(breaking_changes.len());

        for detail in &details {
            report = report.add_detail(detail.clone());
        }

        let markdown = generator
            .generate_markdown(&report)
            .expect("Markdown generation should succeed");

        // Verify breaking changes section exists
        assert!(
            markdown.contains("## Migration Steps"),
            "Markdown should include migration steps section"
        );

        // Verify each breaking change is documented
        for change in &breaking_changes {
            assert!(
                markdown.contains(&change.dependency),
                "Markdown should include breaking change dependency: {}",
                change.dependency
            );
            assert!(
                markdown.contains(&change.description),
                "Markdown should include breaking change description: {}",
                change.description
            );
        }
    }
}
