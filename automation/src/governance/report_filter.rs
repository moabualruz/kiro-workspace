//! Report Filtering
//!
//! This module provides filtering capabilities for compliance reports,
//! supporting filtering by project, standard, and date range.

use super::compliance_reporting::*;

/// Error type for filtering operations
#[derive(Debug, Clone)]
pub enum FilterError {
    /// Invalid filter parameters
    InvalidFilters(String),
    /// No results found
    NoResults,
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for FilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FilterError::InvalidFilters(msg) => write!(f, "Invalid filters: {}", msg),
            FilterError::NoResults => write!(f, "No results found"),
            FilterError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for FilterError {}

pub type FilterResult<T> = Result<T, FilterError>;

/// Report filter
pub struct ReportFilter;

impl ReportFilter {
    /// Validate filter parameters
    pub fn validate_filters(filters: &ReportFilters) -> FilterResult<()> {
        if let Some(ref date_range) = filters.date_range {
            if date_range.start > date_range.end {
                return Err(FilterError::InvalidFilters(
                    "Start date must be before end date".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Filter report by projects
    pub fn filter_by_projects(
        report: &ComplianceReport,
        project_ids: &[String],
    ) -> FilterResult<ComplianceReport> {
        if project_ids.is_empty() {
            return Ok(report.clone());
        }

        let filtered_projects: Vec<ProjectCompliance> = report
            .projects
            .iter()
            .filter(|p| project_ids.contains(&p.project_id))
            .cloned()
            .collect();

        if filtered_projects.is_empty() {
            return Err(FilterError::NoResults);
        }

        let mut filtered_report = report.clone();
        filtered_report.projects = filtered_projects;

        // Recalculate aggregates
        Self::recalculate_aggregates(&mut filtered_report);

        Ok(filtered_report)
    }

    /// Filter report by standards
    pub fn filter_by_standards(
        report: &ComplianceReport,
        standard_ids: &[String],
    ) -> FilterResult<ComplianceReport> {
        if standard_ids.is_empty() {
            return Ok(report.clone());
        }

        let mut filtered_report = report.clone();

        // Filter violations by standard in each project
        for project in &mut filtered_report.projects {
            project.violations_by_standard.retain(|standard, _| {
                standard_ids.contains(standard)
            });

            // Recalculate violation count
            let new_count: usize = project.violations_by_standard.values().sum();
            project.violation_count = new_count;

            // Recalculate compliance percentage
            project.compliance_percentage =
                Self::calculate_compliance_percentage(new_count, 100);
        }

        // Remove projects with no violations
        filtered_report
            .projects
            .retain(|p| p.violation_count > 0);

        if filtered_report.projects.is_empty() {
            return Err(FilterError::NoResults);
        }

        // Recalculate aggregates
        Self::recalculate_aggregates(&mut filtered_report);

        Ok(filtered_report)
    }

    /// Filter report by date range
    pub fn filter_by_date_range(
        report: &ComplianceReport,
        date_range: &DateRange,
    ) -> FilterResult<ComplianceReport> {
        // Check if report is within date range
        if !date_range.contains(report.generated_at) {
            return Err(FilterError::NoResults);
        }

        Ok(report.clone())
    }

    /// Apply all filters to a report
    pub fn apply_filters(
        report: &ComplianceReport,
        filters: &ReportFilters,
    ) -> FilterResult<ComplianceReport> {
        // Validate filters
        Self::validate_filters(filters)?;

        let mut filtered_report = report.clone();

        // Apply project filter
        if let Some(ref projects) = filters.projects {
            filtered_report = Self::filter_by_projects(&filtered_report, projects)?;
        }

        // Apply standard filter
        if let Some(ref standards) = filters.standards {
            filtered_report = Self::filter_by_standards(&filtered_report, standards)?;
        }

        // Apply date range filter
        if let Some(ref date_range) = filters.date_range {
            filtered_report = Self::filter_by_date_range(&filtered_report, date_range)?;
        }

        Ok(filtered_report)
    }

    /// Filter violations by criteria
    pub fn filter_violations(
        violations: &[Violation],
        filters: &ViolationFilters,
    ) -> Vec<Violation> {
        violations
            .iter()
            .filter(|v| {
                // Filter by standards
                if let Some(ref standards) = filters.standards {
                    if !standards.contains(&v.standard_id) {
                        return false;
                    }
                }

                // Filter by severities
                if let Some(ref severities) = filters.severities {
                    if !severities.contains(&v.severity) {
                        return false;
                    }
                }

                // Filter by violation types
                if let Some(ref types) = filters.violation_types {
                    // For now, we use rule_id as violation type
                    if !types.contains(&v.rule_id) {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect()
    }

    /// Recalculate report aggregates after filtering
    fn recalculate_aggregates(report: &mut ComplianceReport) {
        // Clear aggregates
        report.violations_by_standard.clear();
        report.violations_by_severity.clear();

        // Recalculate from projects
        for project in &report.projects {
            for (standard, count) in &project.violations_by_standard {
                *report
                    .violations_by_standard
                    .entry(standard.clone())
                    .or_insert(0) += count;
            }

            for (severity, count) in &project.violations_by_severity {
                *report
                    .violations_by_severity
                    .entry(severity.clone())
                    .or_insert(0) += count;
            }
        }

        // Recalculate overall compliance
        report.overall_compliance = Self::calculate_overall_compliance(&report.projects);

        // Recalculate remediation summary
        report.remediation_summary = Self::calculate_remediation_summary(&report.projects);
    }

    /// Calculate compliance percentage
    fn calculate_compliance_percentage(violations: usize, total_possible: usize) -> f32 {
        if total_possible == 0 {
            return 100.0;
        }

        let violation_ratio = violations as f32 / total_possible as f32;
        ((1.0 - violation_ratio) * 100.0).max(0.0).min(100.0)
    }

    /// Calculate overall compliance
    fn calculate_overall_compliance(projects: &[ProjectCompliance]) -> f32 {
        if projects.is_empty() {
            return 100.0;
        }

        let total_compliance: f32 = projects.iter().map(|p| p.compliance_percentage).sum();
        total_compliance / projects.len() as f32
    }

    /// Calculate remediation summary
    fn calculate_remediation_summary(projects: &[ProjectCompliance]) -> RemediationSummary {
        let mut summary = RemediationSummary::new();

        for project in projects {
            summary.total_resolved += project.remediation_status.resolved;
            summary.total_pending += project.remediation_status.pending;
            summary.total_blocked += project.remediation_status.blocked;
        }

        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_report() -> ComplianceReport {
        let mut report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

        let mut violations_by_standard = HashMap::new();
        violations_by_standard.insert("std-001".to_string(), 5);
        violations_by_standard.insert("std-002".to_string(), 3);

        let mut violations_by_severity = HashMap::new();
        violations_by_severity.insert("High".to_string(), 4);
        violations_by_severity.insert("Medium".to_string(), 4);

        let project = ProjectCompliance {
            project_id: "proj-001".to_string(),
            project_name: "Project 1".to_string(),
            compliance_percentage: 80.0,
            violation_count: 8,
            violations_by_severity: violations_by_severity.clone(),
            violations_by_standard: violations_by_standard.clone(),
            remediation_status: RemediationStatus {
                resolved: 2,
                pending: 5,
                blocked: 1,
            },
            last_updated: chrono::Utc::now(),
        };

        report.projects.push(project);
        report.violations_by_standard = violations_by_standard;
        report.violations_by_severity = violations_by_severity;
        report.overall_compliance = 80.0;

        report
    }

    #[test]
    fn test_validate_filters_valid() {
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: None,
            standards: None,
            date_range: Some(DateRange::new(
                now - chrono::Duration::days(7),
                now,
            )),
        };

        assert!(ReportFilter::validate_filters(&filters).is_ok());
    }

    #[test]
    fn test_validate_filters_invalid_date_range() {
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: None,
            standards: None,
            date_range: Some(DateRange::new(now, now - chrono::Duration::days(7))),
        };

        assert!(ReportFilter::validate_filters(&filters).is_err());
    }

    #[test]
    fn test_filter_by_projects_match() {
        let report = create_test_report();
        let project_ids = vec!["proj-001".to_string()];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.projects[0].project_id, "proj-001");
    }

    #[test]
    fn test_filter_by_projects_no_match() {
        let report = create_test_report();
        let project_ids = vec!["proj-999".to_string()];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_err());
    }

    #[test]
    fn test_filter_by_projects_empty() {
        let report = create_test_report();
        let project_ids = vec![];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
    }

    #[test]
    fn test_filter_by_standards() {
        let report = create_test_report();
        let standard_ids = vec!["std-001".to_string()];

        let result = ReportFilter::filter_by_standards(&report, &standard_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.violations_by_standard.get("std-001"), Some(&5));
        assert_eq!(filtered.violations_by_standard.get("std-002"), None);
    }

    #[test]
    fn test_filter_by_standards_no_match() {
        let report = create_test_report();
        let standard_ids = vec!["std-999".to_string()];

        let result = ReportFilter::filter_by_standards(&report, &standard_ids);
        assert!(result.is_err());
    }

    #[test]
    fn test_filter_by_date_range_match() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let date_range = DateRange::new(
            now - chrono::Duration::days(1),
            now + chrono::Duration::days(1),
        );

        let result = ReportFilter::filter_by_date_range(&report, &date_range);
        assert!(result.is_ok());
    }

    #[test]
    fn test_filter_by_date_range_no_match() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let date_range = DateRange::new(
            now + chrono::Duration::days(1),
            now + chrono::Duration::days(2),
        );

        let result = ReportFilter::filter_by_date_range(&report, &date_range);
        assert!(result.is_err());
    }

    #[test]
    fn test_apply_filters_all() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: Some(vec!["proj-001".to_string()]),
            standards: Some(vec!["std-001".to_string()]),
            date_range: Some(DateRange::new(
                now - chrono::Duration::days(1),
                now + chrono::Duration::days(1),
            )),
        };

        let result = ReportFilter::apply_filters(&report, &filters);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.violations_by_standard.get("std-001"), Some(&5));
    }

    #[test]
    fn test_filter_violations_by_standard() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Medium,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: None,
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].standard_id, "std-001");
    }

    #[test]
    fn test_filter_violations_by_severity() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Low,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: None,
            severities: Some(vec![Severity::Critical]),
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].severity, Severity::Critical);
    }

    #[test]
    fn test_filter_violations_multiple_criteria() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v3".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-003".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: Some(vec![Severity::Critical]),
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 2);
    }
}
