//! Report Generator for compliance reporting
//!
//! This module provides the Report Generator component that aggregates violations
//! and calculates compliance metrics for comprehensive compliance reports.

use super::compliance_reporting::*;
use async_trait::async_trait;
use std::collections::HashMap;

/// Error type for report generation
#[derive(Debug, Clone)]
pub enum ReportGenerationError {
    /// No violations found
    NoViolationsFound,
    /// Invalid filter parameters
    InvalidFilters(String),
    /// Storage error
    StorageError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for ReportGenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReportGenerationError::NoViolationsFound => write!(f, "No violations found"),
            ReportGenerationError::InvalidFilters(msg) => write!(f, "Invalid filters: {}", msg),
            ReportGenerationError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            ReportGenerationError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for ReportGenerationError {}

pub type ReportGenerationResult<T> = Result<T, ReportGenerationError>;

/// Report Generator trait
#[async_trait]
pub trait ReportGenerator: Send + Sync {
    /// Generate a compliance report with aggregated violations
    async fn generate_report(
        &self,
        violations: Vec<Violation>,
        filters: ReportFilters,
    ) -> ReportGenerationResult<ComplianceReport>;

    /// Aggregate violations by project
    fn aggregate_by_project(
        &self,
        violations: Vec<Violation>,
    ) -> HashMap<String, Vec<Violation>>;

    /// Calculate compliance percentage
    fn calculate_compliance_percentage(
        &self,
        total_violations: usize,
        total_possible: usize,
    ) -> f32;

    /// Group violations by standard
    fn group_by_standard(
        &self,
        violations: &[Violation],
    ) -> HashMap<String, usize>;

    /// Group violations by severity
    fn group_by_severity(
        &self,
        violations: &[Violation],
    ) -> HashMap<String, usize>;
}

/// Default implementation of Report Generator
pub struct DefaultReportGenerator;

impl DefaultReportGenerator {
    /// Create a new report generator
    pub fn new() -> Self {
        DefaultReportGenerator
    }

    /// Validate report filters
    fn validate_filters(filters: &ReportFilters) -> ReportGenerationResult<()> {
        if let Some(ref date_range) = filters.date_range {
            if date_range.start > date_range.end {
                return Err(ReportGenerationError::InvalidFilters(
                    "Start date must be before end date".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Filter violations by criteria
    fn filter_violations(
        violations: Vec<Violation>,
        filters: &ReportFilters,
    ) -> Vec<Violation> {
        violations
            .into_iter()
            .filter(|v| {
                // Filter by standards if specified
                if let Some(ref standards) = filters.standards {
                    if !standards.contains(&v.standard_id) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    /// Calculate remediation status from violations
    fn calculate_remediation_status(
        violations: &[Violation],
    ) -> RemediationStatus {
        // In a real implementation, this would query the remediation status
        // from a database or tracking system. For now, we assume all are pending.
        RemediationStatus {
            resolved: 0,
            pending: violations.len(),
            blocked: 0,
        }
    }

    /// Calculate overall compliance percentage
    fn calculate_overall_compliance(projects: &[ProjectCompliance]) -> f32 {
        if projects.is_empty() {
            return 100.0;
        }

        let total_compliance: f32 = projects.iter().map(|p| p.compliance_percentage).sum();
        total_compliance / projects.len() as f32
    }

    /// Build remediation summary from projects
    fn build_remediation_summary(projects: &[ProjectCompliance]) -> RemediationSummary {
        let mut summary = RemediationSummary::new();

        for project in projects {
            summary.total_resolved += project.remediation_status.resolved;
            summary.total_pending += project.remediation_status.pending;
            summary.total_blocked += project.remediation_status.blocked;
        }

        summary
    }

    /// Aggregate violations by standard across all projects
    fn aggregate_violations_by_standard(
        projects: &[ProjectCompliance],
    ) -> HashMap<String, usize> {
        let mut aggregated = HashMap::new();

        for project in projects {
            for (standard, count) in &project.violations_by_standard {
                *aggregated.entry(standard.clone()).or_insert(0) += count;
            }
        }

        aggregated
    }

    /// Aggregate violations by severity across all projects
    fn aggregate_violations_by_severity(
        projects: &[ProjectCompliance],
    ) -> HashMap<String, usize> {
        let mut aggregated = HashMap::new();

        for project in projects {
            for (severity, count) in &project.violations_by_severity {
                *aggregated.entry(severity.clone()).or_insert(0) += count;
            }
        }

        aggregated
    }
}

impl Default for DefaultReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ReportGenerator for DefaultReportGenerator {
    async fn generate_report(
        &self,
        violations: Vec<Violation>,
        filters: ReportFilters,
    ) -> ReportGenerationResult<ComplianceReport> {
        // Validate filters
        Self::validate_filters(&filters)?;

        // Filter violations
        let filtered_violations = Self::filter_violations(violations, &filters);

        // Aggregate violations by project
        let violations_by_project = self.aggregate_by_project(filtered_violations.clone());

        // Build project compliance data
        let mut projects = Vec::new();

        for (project_id, project_violations) in violations_by_project {
            let violation_count = project_violations.len();

            // Calculate compliance percentage (100% - (violations / expected) * 100)
            // For now, we assume 100 expected violations per project as baseline
            let compliance_percentage = self.calculate_compliance_percentage(violation_count, 100);

            // Group violations by standard and severity
            let violations_by_standard = self.group_by_standard(&project_violations);
            let violations_by_severity = self.group_by_severity(&project_violations);

            // Calculate remediation status
            let remediation_status = Self::calculate_remediation_status(&project_violations);

            projects.push(ProjectCompliance {
                project_id: project_id.clone(),
                project_name: project_id, // In real implementation, fetch from project registry
                compliance_percentage,
                violation_count,
                violations_by_severity,
                violations_by_standard,
                remediation_status,
                last_updated: chrono::Utc::now(),
            });
        }

        // Calculate overall compliance
        let overall_compliance = Self::calculate_overall_compliance(&projects);

        // Build remediation summary
        let remediation_summary = Self::build_remediation_summary(&projects);

        // Aggregate violations by standard and severity
        let violations_by_standard = Self::aggregate_violations_by_standard(&projects);
        let violations_by_severity = Self::aggregate_violations_by_severity(&projects);

        // Create report
        let report = ComplianceReport {
            id: uuid::Uuid::new_v4().to_string(),
            generated_at: chrono::Utc::now(),
            generated_by: "system".to_string(), // In real implementation, get from context
            projects,
            violations_by_standard,
            violations_by_severity,
            overall_compliance,
            remediation_summary,
        };

        Ok(report)
    }

    fn aggregate_by_project(
        &self,
        violations: Vec<Violation>,
    ) -> HashMap<String, Vec<Violation>> {
        let mut aggregated: HashMap<String, Vec<Violation>> = HashMap::new();

        for violation in violations {
            // Extract project ID from violation location or use default
            let project_id = "default-project".to_string();
            aggregated
                .entry(project_id)
                .or_insert_with(Vec::new)
                .push(violation);
        }

        aggregated
    }

    fn calculate_compliance_percentage(
        &self,
        total_violations: usize,
        total_possible: usize,
    ) -> f32 {
        if total_possible == 0 {
            return 100.0;
        }

        let violation_ratio = total_violations as f32 / total_possible as f32;
        ((1.0 - violation_ratio) * 100.0).max(0.0).min(100.0)
    }

    fn group_by_standard(
        &self,
        violations: &[Violation],
    ) -> HashMap<String, usize> {
        let mut grouped: HashMap<String, usize> = HashMap::new();

        for violation in violations {
            *grouped
                .entry(violation.standard_id.clone())
                .or_insert(0) += 1;
        }

        grouped
    }

    fn group_by_severity(
        &self,
        violations: &[Violation],
    ) -> HashMap<String, usize> {
        let mut grouped: HashMap<String, usize> = HashMap::new();

        for violation in violations {
            let severity_str = format!("{:?}", violation.severity);
            *grouped.entry(severity_str).or_insert(0) += 1;
        }

        grouped
    }
}
