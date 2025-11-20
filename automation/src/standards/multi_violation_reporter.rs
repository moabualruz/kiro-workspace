use crate::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct MultiViolationReportConfig {
    pub max_detailed_violations: usize,
    pub enable_pagination: bool,
    pub violations_per_page: usize,
    pub group_by_standard: bool,
    pub sort_by_severity: bool,
}

impl Default for MultiViolationReportConfig {
    fn default() -> Self {
        Self {
            max_detailed_violations: 100,
            enable_pagination: true,
            violations_per_page: 20,
            group_by_standard: true,
            sort_by_severity: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ViolationSummary {
    pub total_violations: usize,
    pub critical_count: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub affected_files: usize,
    pub affected_standards: usize,
}

impl ViolationSummary {
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut critical_count = 0;
        let mut error_count = 0;
        let mut warning_count = 0;
        let mut info_count = 0;
        let mut affected_files = std::collections::HashSet::new();
        let mut affected_standards = std::collections::HashSet::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical => critical_count += 1,
                ViolationSeverity::Error => error_count += 1,
                ViolationSeverity::Warning => warning_count += 1,
                ViolationSeverity::Info => info_count += 1,
            }
            affected_files.insert(violation.location.file.clone());
            affected_standards.insert(violation.standard_id.clone());
        }

        Self {
            total_violations: violations.len(),
            critical_count,
            error_count,
            warning_count,
            info_count,
            affected_files: affected_files.len(),
            affected_standards: affected_standards.len(),
        }
    }
}

pub trait MultiViolationReporter: Send + Sync {
    fn generate_report(&self, violations: &[StandardViolation]) -> String;
    fn generate_paginated_report(&self, violations: &[StandardViolation], page: usize) -> String;
    fn get_total_pages(&self, violations: &[StandardViolation]) -> usize;
    fn group_by_standard(&self, violations: &[StandardViolation]) -> Vec<(String, Vec<StandardViolation>)>;
    fn group_by_severity(&self, violations: &[StandardViolation]) -> HashMap<ViolationSeverity, Vec<StandardViolation>>;
    fn generate_summary(&self, violations: &[StandardViolation]) -> ViolationSummary;
}

pub struct DefaultMultiViolationReporter {
    config: MultiViolationReportConfig,
}

impl DefaultMultiViolationReporter {
    pub fn new() -> Self {
        Self {
            config: MultiViolationReportConfig::default(),
        }
    }

    pub fn with_config(config: MultiViolationReportConfig) -> Self {
        Self { config }
    }

    fn format_violation_detail(&self, violation: &StandardViolation, index: usize) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "  {}. [{}] {}\n",
            index, violation.standard_id, violation.message
        ));
        output.push_str(&format!(
            "     Location: {}:{}:{}\n",
            violation.location.file, violation.location.line, violation.location.column
        ));

        if !violation.code_snippet.is_empty() {
            output.push_str("     Code:\n");
            for (idx, line) in violation.code_snippet.lines().enumerate() {
                output.push_str(&format!("       {} | {}\n", violation.location.line + idx, line));
            }
        }

        if let Some(suggestion) = &violation.remediation_suggestion {
            output.push_str(&format!("     Suggestion: {}\n", suggestion));
        }

        output.push('\n');
        output
    }

    fn format_grouped_by_standard(&self, violations: &[StandardViolation]) -> String {
        let mut output = String::new();
        let groups = self.group_by_standard(violations);

        for (standard_id, group_violations) in groups {
            output.push_str(&format!("Standard: {}\n", standard_id));
            output.push_str(&format!("Violations: {}\n", group_violations.len()));

            for (idx, violation) in group_violations.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. {} ({})\n",
                    idx + 1,
                    violation.message,
                    violation.severity
                ));
                output.push_str(&format!(
                    "     Location: {}:{}:{}\n",
                    violation.location.file, violation.location.line, violation.location.column
                ));
            }

            output.push('\n');
        }

        output
    }

    fn format_grouped_by_severity(&self, violations: &[StandardViolation]) -> String {
        let mut output = String::new();
        let groups = self.group_by_severity(violations);

        let severity_order = vec![
            ViolationSeverity::Critical,
            ViolationSeverity::Error,
            ViolationSeverity::Warning,
            ViolationSeverity::Info,
        ];

        for severity in severity_order {
            if let Some(group_violations) = groups.get(&severity) {
                if !group_violations.is_empty() {
                    output.push_str(&format!("{} ({}):\n", severity, group_violations.len()));
                    for (idx, violation) in group_violations.iter().enumerate() {
                        output.push_str(&format!(
                            "  {}. [{}] {}\n",
                            idx + 1,
                            violation.standard_id,
                            violation.message
                        ));
                        output.push_str(&format!(
                            "     Location: {}:{}:{}\n",
                            violation.location.file, violation.location.line, violation.location.column
                        ));
                    }
                    output.push('\n');
                }
            }
        }

        output
    }
}

impl Default for DefaultMultiViolationReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiViolationReporter for DefaultMultiViolationReporter {
    fn generate_report(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report\n");
        output.push_str("============================\n\n");

        let summary = self.generate_summary(violations);
        output.push_str(&format!(
            "Summary: {} total violations ({} critical, {} errors, {} warnings, {} info)\n",
            summary.total_violations,
            summary.critical_count,
            summary.error_count,
            summary.warning_count,
            summary.info_count
        ));
        output.push_str(&format!(
            "Affected files: {}, Affected standards: {}\n\n",
            summary.affected_files, summary.affected_standards
        ));

        output.push_str("Violations by Severity:\n");
        output.push_str("----------------------\n\n");
        output.push_str(&self.format_grouped_by_severity(violations));

        output.push_str("Violations by Standard:\n");
        output.push_str("----------------------\n\n");
        output.push_str(&self.format_grouped_by_standard(violations));

        output
    }

    fn generate_paginated_report(&self, violations: &[StandardViolation], page: usize) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let total_pages = self.get_total_pages(violations);
        if page == 0 || page > total_pages {
            return format!("Invalid page number. Total pages: {}", total_pages);
        }

        let start_idx = (page - 1) * self.config.violations_per_page;
        let end_idx = std::cmp::min(start_idx + self.config.violations_per_page, violations.len());

        let mut output = String::new();
        output.push_str(&format!(
            "Standards Enforcement Report (Page {} of {})\n",
            page, total_pages
        ));
        output.push_str("============================\n\n");

        let summary = self.generate_summary(violations);
        output.push_str(&format!(
            "Summary: {} total violations ({} critical, {} errors, {} warnings, {} info)\n",
            summary.total_violations,
            summary.critical_count,
            summary.error_count,
            summary.warning_count,
            summary.info_count
        ));
        output.push_str(&format!(
            "Showing violations {} to {} of {}\n\n",
            start_idx + 1,
            end_idx,
            violations.len()
        ));

        for (idx, violation) in violations[start_idx..end_idx].iter().enumerate() {
            output.push_str(&self.format_violation_detail(violation, start_idx + idx + 1));
        }

        output.push_str(&format!("Page {} of {}\n", page, total_pages));
        if page > 1 {
            output.push_str(&format!("Previous page: {}\n", page - 1));
        }
        if page < total_pages {
            output.push_str(&format!("Next page: {}\n", page + 1));
        }

        output
    }

    fn get_total_pages(&self, violations: &[StandardViolation]) -> usize {
        if violations.is_empty() {
            return 1;
        }
        (violations.len() + self.config.violations_per_page - 1) / self.config.violations_per_page
    }

    fn group_by_standard(&self, violations: &[StandardViolation]) -> Vec<(String, Vec<StandardViolation>)> {
        let mut groups: HashMap<String, Vec<StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }

    fn group_by_severity(&self, violations: &[StandardViolation]) -> HashMap<ViolationSeverity, Vec<StandardViolation>> {
        let mut groups: HashMap<ViolationSeverity, Vec<StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.severity)
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        groups
    }

    fn generate_summary(&self, violations: &[StandardViolation]) -> ViolationSummary {
        ViolationSummary::from_violations(violations)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
        line: usize,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            line,
            10,
            "let x = 5;".to_string(),
        );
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

    #[test]
    fn test_reporter_creation() {
        let reporter = DefaultMultiViolationReporter::new();
        assert_eq!(reporter.config.violations_per_page, 20);
        assert!(reporter.config.enable_pagination);
    }

    #[test]
    fn test_generate_report_empty() {
        let reporter = DefaultMultiViolationReporter::new();
        let result = reporter.generate_report(&[]);
        assert_eq!(result, "No violations detected.");
    }

    #[test]
    fn test_generate_report_single_violation() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
            42,
        )];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Standards Enforcement Report"));
        assert!(result.contains("Summary: 1 total violations"));
        assert!(result.contains("1 critical"));
    }

    #[test]
    fn test_generate_report_multiple_violations() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Variable names must use camelCase",
                42,
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Warning,
                "Line exceeds maximum length",
                45,
            ),
            create_test_violation(
                "documentation",
                ViolationSeverity::Info,
                "Missing documentation",
                50,
            ),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Summary: 3 total violations"));
        assert!(result.contains("1 critical"));
        assert!(result.contains("1 warning"));
        assert!(result.contains("1 info"));
        assert!(result.contains("Violations by Severity"));
        assert!(result.contains("Violations by Standard"));
    }

    #[test]
    fn test_group_by_standard() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let groups = reporter.group_by_standard(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "formatting");
        assert_eq!(groups[1].0, "naming");
        assert_eq!(groups[1].1.len(), 2);
    }

    #[test]
    fn test_group_by_severity() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", 55),
        ];

        let groups = reporter.group_by_severity(&violations);
        assert_eq!(groups.len(), 4);
        assert_eq!(groups.get(&ViolationSeverity::Critical).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Error).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Warning).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Info).unwrap().len(), 1);
    }

    #[test]
    fn test_generate_summary() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let summary = reporter.generate_summary(&violations);
        assert_eq!(summary.total_violations, 3);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.info_count, 0);
        assert_eq!(summary.affected_files, 1);
        assert_eq!(summary.affected_standards, 3);
    }

    #[test]
    fn test_pagination_total_pages() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 50 violations
        for i in 0..50 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        // With 20 violations per page, should have 3 pages
        let total_pages = reporter.get_total_pages(&violations);
        assert_eq!(total_pages, 3);
    }

    #[test]
    fn test_pagination_single_page() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
        ];

        let total_pages = reporter.get_total_pages(&violations);
        assert_eq!(total_pages, 1);
    }

    #[test]
    fn test_generate_paginated_report_page_1() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 25 violations
        for i in 0..25 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        let result = reporter.generate_paginated_report(&violations, 1);
        assert!(result.contains("Page 1 of 2"));
        assert!(result.contains("Showing violations 1 to 20 of 25"));
        assert!(result.contains("Next page: 2"));
        assert!(!result.contains("Previous page"));
    }

    #[test]
    fn test_generate_paginated_report_page_2() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 25 violations
        for i in 0..25 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        let result = reporter.generate_paginated_report(&violations, 2);
        assert!(result.contains("Page 2 of 2"));
        assert!(result.contains("Showing violations 21 to 25 of 25"));
        assert!(result.contains("Previous page: 1"));
        assert!(!result.contains("Next page"));
    }

    #[test]
    fn test_generate_paginated_report_invalid_page() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            42,
        )];

        let result = reporter.generate_paginated_report(&violations, 5);
        assert!(result.contains("Invalid page number"));
    }

    #[test]
    fn test_violation_summary_from_violations() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", 55),
        ];

        let summary = ViolationSummary::from_violations(&violations);
        assert_eq!(summary.total_violations, 4);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.info_count, 1);
    }

    #[test]
    fn test_custom_config() {
        let config = MultiViolationReportConfig {
            max_detailed_violations: 50,
            enable_pagination: true,
            violations_per_page: 10,
            group_by_standard: true,
            sort_by_severity: true,
        };

        let reporter = DefaultMultiViolationReporter::with_config(config);
        assert_eq!(reporter.config.violations_per_page, 10);
    }

    #[test]
    fn test_format_grouped_by_standard() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Violations by Standard"));
        assert!(result.contains("Standard: formatting"));
        assert!(result.contains("Standard: naming"));
    }

    #[test]
    fn test_format_grouped_by_severity() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Info, "Violation 3", 50),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Violations by Severity"));
        assert!(result.contains("critical"));
        assert!(result.contains("warning"));
        assert!(result.contains("info"));
    }
}
