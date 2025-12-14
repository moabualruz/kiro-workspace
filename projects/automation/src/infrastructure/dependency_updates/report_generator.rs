//! Report generation for dependency updates
//!
//! This module provides functionality to compile audit results, updates, and verification
//! results into comprehensive reports in multiple formats (JSON, Markdown).
//!
//! ## Overview
//!
//! The report generator creates comprehensive reports that include:
//!
//! - Summary of all dependencies scanned and updated
//! - List of breaking changes with migration guidance
//! - Build and test results
//! - Detailed information about each dependency update
//! - Recommendations for next steps
//!
//! ## Supported Formats
//!
//! ### JSON Format
//! Machine-readable format suitable for:
//! - Programmatic processing
//! - CI/CD integration
//! - Automated analysis
//! - Archival and comparison
//!
//! ### Markdown Format
//! Human-readable format suitable for:
//! - Team review and discussion
//! - Documentation and sharing
//! - Pull request descriptions
//! - Changelog generation
//!
//! ## Usage
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::{
//!     DefaultReportGenerator, Dependency, BreakingChange, BuildStatus, TestStatus
//! };
//!
//! let generator = DefaultReportGenerator::new();
//! let report = generator.generate_report(
//!     &dependencies,
//!     &breaking_changes,
//!     &details,
//!     BuildStatus::Success,
//!     TestStatus::AllPassed,
//! )?;
//!
//! // Generate JSON
//! let json = generator.generate_json(&report)?;
//! println!("{}", json);
//!
//! // Generate Markdown
//! let markdown = generator.generate_markdown(&report)?;
//! println!("{}", markdown);
//! ```
//!
//! ## Report Structure
//!
//! ### Summary Section
//! - Total dependencies scanned
//! - Number of dependencies with available updates
//! - Number of breaking changes detected
//! - Build and test status
//!
//! ### Dependency List
//! - Current version
//! - Latest available version
//! - Whether it's a direct or transitive dependency
//! - Features enabled
//!
//! ### Breaking Changes
//! - Dependency name and versions affected
//! - Category (API Change, Behavior Change, Feature Removal, Dependency Change)
//! - Severity (Low, Medium, High, Critical)
//! - Description of the change
//! - Migration guide with code examples
//!
//! ### Build Results
//! - Success or failure status
//! - Compilation errors (if any)
//! - Warnings (if any)
//! - Build duration
//!
//! ### Test Results
//! - Number of tests passed/failed
//! - Failed test names (if any)
//! - Test execution duration
//!
//! ## Error Handling
//!
//! The report generator provides detailed error messages for:
//! - Invalid report data
//! - Serialization failures
//! - File write errors

use crate::infrastructure::dependency_updates::error::Result;
use crate::infrastructure::dependency_updates::types::{
    BreakingChange, BuildStatus, Dependency, DependencyUpdateDetail, TestStatus, UpdateReport,
};

/// Trait for generating dependency update reports
pub trait ReportGenerator {
    /// Generate a report from audit, update, and verification results
    fn generate_report(
        &self,
        dependencies: &[Dependency],
        breaking_changes: &[BreakingChange],
        details: &[DependencyUpdateDetail],
        build_status: BuildStatus,
        test_status: TestStatus,
    ) -> Result<UpdateReport>;

    /// Generate a markdown formatted report
    fn generate_markdown(&self, report: &UpdateReport) -> Result<String>;

    /// Generate a JSON formatted report
    fn generate_json(&self, report: &UpdateReport) -> Result<String>;
}

/// Default implementation of report generator
pub struct DefaultReportGenerator;

impl DefaultReportGenerator {
    /// Creates a new default report generator
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportGenerator for DefaultReportGenerator {
    fn generate_report(
        &self,
        dependencies: &[Dependency],
        breaking_changes: &[BreakingChange],
        details: &[DependencyUpdateDetail],
        build_status: BuildStatus,
        test_status: TestStatus,
    ) -> Result<UpdateReport> {
        let dependencies_scanned = dependencies.len();
        let dependencies_updated = dependencies.iter().filter(|d| d.has_update()).count();
        let breaking_changes_found = breaking_changes.len();

        let mut report = UpdateReport::new()
            .with_dependencies_scanned(dependencies_scanned)
            .with_dependencies_updated(dependencies_updated)
            .with_breaking_changes_found(breaking_changes_found)
            .with_build_status(build_status)
            .with_test_status(test_status);

        for detail in details {
            report = report.add_detail(detail.clone());
        }

        Ok(report)
    }

    fn generate_markdown(&self, report: &UpdateReport) -> Result<String> {
        let mut markdown = String::new();

        // Header
        markdown.push_str("# Dependency Update Report\n\n");

        // Timestamp
        markdown.push_str(&format!(
            "**Generated**: {}\n\n",
            report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        ));

        // Summary Section
        markdown.push_str("## Summary\n\n");
        markdown.push_str(&format!(
            "- **Dependencies Scanned**: {}\n",
            report.dependencies_scanned
        ));
        markdown.push_str(&format!(
            "- **Dependencies Updated**: {}\n",
            report.dependencies_updated
        ));
        markdown.push_str(&format!(
            "- **Breaking Changes Found**: {}\n",
            report.breaking_changes_found
        ));
        markdown.push_str(&format!(
            "- **Build Status**: {}\n",
            format_build_status(&report.build_status)
        ));
        markdown.push_str(&format!(
            "- **Test Status**: {}\n\n",
            format_test_status(&report.test_status)
        ));

        // Dependency Updates Section
        if !report.details.is_empty() {
            markdown.push_str("## Dependency Updates\n\n");

            for detail in &report.details {
                markdown.push_str(&format!("### {}\n\n", detail.dependency.name));

                markdown.push_str(&format!(
                    "- **Current Version**: {}\n",
                    detail.dependency.current_version
                ));
                markdown.push_str(&format!(
                    "- **Latest Version**: {}\n",
                    detail.dependency.latest_version
                ));
                markdown.push_str(&format!(
                    "- **Type**: {}\n",
                    if detail.dependency.is_direct {
                        "Direct"
                    } else {
                        "Transitive"
                    }
                ));

                if !detail.dependency.features.is_empty() {
                    markdown.push_str(&format!(
                        "- **Features**: {}\n",
                        detail.dependency.features.join(", ")
                    ));
                }

                if detail.dependency.yanked {
                    markdown.push_str("- **Status**: ⚠️ Yanked\n");
                }

                if !detail.breaking_changes.is_empty() {
                    markdown.push_str("\n#### Breaking Changes\n\n");
                    for change in &detail.breaking_changes {
                        markdown.push_str(&format!(
                            "- **{}**: {}\n",
                            change.category_display(),
                            change.description
                        ));
                        markdown.push_str(&format!(
                            "  - **Severity**: {}\n",
                            change.severity_display()
                        ));
                        if !change.migration_guide.is_empty() {
                            markdown.push_str(&format!(
                                "  - **Migration Guide**: {}\n",
                                change.migration_guide
                            ));
                        }
                    }
                }

                if let Some(error) = &detail.error {
                    markdown.push_str(&format!("\n⚠️ **Error**: {}\n", error));
                }

                markdown.push('\n');
            }
        }

        // Build Status Section
        markdown.push_str("## Build Status\n\n");
        match &report.build_status {
            BuildStatus::Success => {
                markdown.push_str("✅ Build succeeded\n\n");
            },
            BuildStatus::Failed(errors) => {
                markdown.push_str("❌ Build failed with the following errors:\n\n");
                for error in errors {
                    markdown.push_str(&format!("- {}\n", error));
                }
                markdown.push('\n');
            },
        }

        // Test Status Section
        markdown.push_str("## Test Status\n\n");
        match &report.test_status {
            TestStatus::AllPassed => {
                markdown.push_str("✅ All tests passed\n\n");
            },
            TestStatus::SomeFailed(failures) => {
                markdown.push_str("❌ Some tests failed:\n\n");
                for failure in failures {
                    markdown.push_str(&format!("- {}\n", failure));
                }
                markdown.push('\n');
            },
        }

        // Migration Steps Section
        if report.breaking_changes_found > 0 {
            markdown.push_str("## Migration Steps\n\n");
            markdown.push_str("The following breaking changes require attention:\n\n");

            let mut step = 1;
            for detail in &report.details {
                for change in &detail.breaking_changes {
                    markdown.push_str(&format!(
                        "{}. **{}** ({}): {}\n",
                        step, detail.dependency.name, change.from_version, change.description
                    ));
                    if !change.migration_guide.is_empty() {
                        markdown.push_str(&format!("   - {}\n", change.migration_guide));
                    }
                    markdown.push('\n');
                    step += 1;
                }
            }
        }

        Ok(markdown)
    }

    fn generate_json(&self, report: &UpdateReport) -> Result<String> {
        serde_json::to_string_pretty(report).map_err(|e| {
            crate::infrastructure::dependency_updates::error::Error::ReportGeneration(format!(
                "Failed to serialize report to JSON: {}",
                e
            ))
        })
    }
}

/// Helper function to format build status for display
fn format_build_status(status: &BuildStatus) -> String {
    match status {
        BuildStatus::Success => "✅ Success".to_string(),
        BuildStatus::Failed(errors) => format!("❌ Failed ({} errors)", errors.len()),
    }
}

/// Helper function to format test status for display
fn format_test_status(status: &TestStatus) -> String {
    match status {
        TestStatus::AllPassed => "✅ All Passed".to_string(),
        TestStatus::SomeFailed(failures) => format!("❌ Failed ({} failures)", failures.len()),
    }
}

/// Extension trait for BreakingChange to provide display methods
trait BreakingChangeDisplay {
    fn category_display(&self) -> String;
    fn severity_display(&self) -> String;
}

impl BreakingChangeDisplay for BreakingChange {
    fn category_display(&self) -> String {
        match self.category {
            crate::infrastructure::dependency_updates::types::BreakingChangeCategory::ApiChange => {
                "API Change".to_string()
            }
            crate::infrastructure::dependency_updates::types::BreakingChangeCategory::BehaviorChange => {
                "Behavior Change".to_string()
            }
            crate::infrastructure::dependency_updates::types::BreakingChangeCategory::FeatureRemoval => {
                "Feature Removal".to_string()
            }
            crate::infrastructure::dependency_updates::types::BreakingChangeCategory::DependencyChange => {
                "Dependency Change".to_string()
            }
        }
    }

    fn severity_display(&self) -> String {
        match self.severity {
            crate::infrastructure::dependency_updates::types::Severity::Low => "Low".to_string(),
            crate::infrastructure::dependency_updates::types::Severity::Medium => {
                "Medium".to_string()
            },
            crate::infrastructure::dependency_updates::types::Severity::High => "High".to_string(),
            crate::infrastructure::dependency_updates::types::Severity::Critical => {
                "Critical".to_string()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::dependency_updates::types::{
        BreakingChangeCategory, DependencyUpdateDetail, Severity,
    };

    #[test]
    fn test_report_generator_creation() {
        let generator = DefaultReportGenerator::new();
        assert_eq!(std::mem::size_of_val(&generator), 0); // Zero-sized type
    }

    #[test]
    fn test_generate_report_empty() {
        let generator = DefaultReportGenerator::new();
        let report = generator
            .generate_report(&[], &[], &[], BuildStatus::Success, TestStatus::AllPassed)
            .unwrap();

        assert_eq!(report.dependencies_scanned, 0);
        assert_eq!(report.dependencies_updated, 0);
        assert_eq!(report.breaking_changes_found, 0);
        assert_eq!(report.build_status, BuildStatus::Success);
        assert_eq!(report.test_status, TestStatus::AllPassed);
    }

    #[test]
    fn test_generate_report_with_dependencies() {
        let generator = DefaultReportGenerator::new();
        let deps = vec![
            Dependency::new("serde", "1.0.0", "1.1.0", true),
            Dependency::new("tokio", "1.0.0", "1.0.0", true),
        ];

        let report = generator
            .generate_report(&deps, &[], &[], BuildStatus::Success, TestStatus::AllPassed)
            .unwrap();

        assert_eq!(report.dependencies_scanned, 2);
        assert_eq!(report.dependencies_updated, 1); // Only serde has update
    }

    #[test]
    fn test_generate_markdown_empty_report() {
        let generator = DefaultReportGenerator::new();
        let report = UpdateReport::new();

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("# Dependency Update Report"));
        assert!(markdown.contains("## Summary"));
        assert!(markdown.contains("## Build Status"));
        assert!(markdown.contains("## Test Status"));
    }

    #[test]
    fn test_generate_markdown_with_dependencies() {
        let generator = DefaultReportGenerator::new();
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        let detail = DependencyUpdateDetail::new(dep);

        let report = UpdateReport::new()
            .with_dependencies_scanned(1)
            .with_dependencies_updated(1)
            .add_detail(detail);

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("serde"));
        assert!(markdown.contains("1.0.0"));
        assert!(markdown.contains("1.1.0"));
        assert!(markdown.contains("## Dependency Updates"));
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

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("Breaking Changes"));
        assert!(markdown.contains("API Change"));
        assert!(markdown.contains("High"));
        assert!(markdown.contains("Update your code to use new API"));
        assert!(markdown.contains("## Migration Steps"));
    }

    #[test]
    fn test_generate_markdown_with_build_failure() {
        let generator = DefaultReportGenerator::new();
        let build_status = BuildStatus::Failed(vec![
            "error: cannot find function `old_function`".to_string()
        ]);

        let report = UpdateReport::new().with_build_status(build_status);

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("❌ Build failed"));
        assert!(markdown.contains("cannot find function"));
    }

    #[test]
    fn test_generate_markdown_with_test_failure() {
        let generator = DefaultReportGenerator::new();
        let test_status = TestStatus::SomeFailed(vec!["test_serialization failed".to_string()]);

        let report = UpdateReport::new().with_test_status(test_status);

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("❌ Some tests failed"));
        assert!(markdown.contains("test_serialization failed"));
    }

    #[test]
    fn test_generate_json_empty_report() {
        let generator = DefaultReportGenerator::new();
        let report = UpdateReport::new();

        let json = generator.generate_json(&report).unwrap();

        assert!(json.contains("\"dependencies_scanned\"") && json.contains("0"));
        assert!(json.contains("\"dependencies_updated\"") && json.contains("0"));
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

        let json = generator.generate_json(&report).unwrap();

        assert!(json.contains("\"name\"") && json.contains("serde"));
        assert!(json.contains("\"current_version\"") && json.contains("1.0.0"));
        assert!(json.contains("\"latest_version\"") && json.contains("1.1.0"));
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

        let json = generator.generate_json(&original_report).unwrap();
        let deserialized: UpdateReport = serde_json::from_str(&json).unwrap();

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
    fn test_markdown_includes_all_required_sections() {
        let generator = DefaultReportGenerator::new();
        let report = UpdateReport::new();

        let markdown = generator.generate_markdown(&report).unwrap();

        // Verify all required sections are present
        assert!(markdown.contains("# Dependency Update Report"));
        assert!(markdown.contains("**Generated**:"));
        assert!(markdown.contains("## Summary"));
        assert!(markdown.contains("- **Dependencies Scanned**:"));
        assert!(markdown.contains("- **Dependencies Updated**:"));
        assert!(markdown.contains("- **Breaking Changes Found**:"));
        assert!(markdown.contains("- **Build Status**:"));
        assert!(markdown.contains("- **Test Status**:"));
        assert!(markdown.contains("## Build Status"));
        assert!(markdown.contains("## Test Status"));
    }

    #[test]
    fn test_markdown_with_yanked_version() {
        let generator = DefaultReportGenerator::new();
        let mut dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        dep.yanked = true;

        let detail = DependencyUpdateDetail::new(dep);
        let report = UpdateReport::new().add_detail(detail);

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("⚠️ Yanked"));
    }

    #[test]
    fn test_markdown_with_features() {
        let generator = DefaultReportGenerator::new();
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
            .with_features(vec!["derive".to_string(), "json".to_string()]);

        let detail = DependencyUpdateDetail::new(dep);
        let report = UpdateReport::new().add_detail(detail);

        let markdown = generator.generate_markdown(&report).unwrap();

        assert!(markdown.contains("- **Features**: derive, json"));
    }
}
