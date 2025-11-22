use crate::infrastructure::standards::enforcement_types::{StandardViolation, ViolationSeverity};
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
    fn group_by_standard(
        &self,
        violations: &[StandardViolation],
    ) -> Vec<(String, Vec<StandardViolation>)>;
    fn group_by_severity(
        &self,
        violations: &[StandardViolation],
    ) -> HashMap<ViolationSeverity, Vec<StandardViolation>>;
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
                output.push_str(&format!(
                    "       {} | {}\n",
                    violation.location.line + idx,
                    line
                ));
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
                            violation.location.file,
                            violation.location.line,
                            violation.location.column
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
        let end_idx = std::cmp::min(
            start_idx + self.config.violations_per_page,
            violations.len(),
        );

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

    fn group_by_standard(
        &self,
        violations: &[StandardViolation],
    ) -> Vec<(String, Vec<StandardViolation>)> {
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

    fn group_by_severity(
        &self,
        violations: &[StandardViolation],
    ) -> HashMap<ViolationSeverity, Vec<StandardViolation>> {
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
