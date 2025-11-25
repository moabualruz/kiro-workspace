use crate::infrastructure::standards::AuditLogEntry;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Errors that can occur during compliance reporting
#[derive(Debug, Error)]
pub enum ComplianceReporterError {
    #[error("Failed to generate report: {0}")]
    ReportGenerationError(String),

    #[error("Failed to calculate trends: {0}")]
    TrendCalculationError(String),

    #[error("Failed to export report: {0}")]
    ExportError(String),

    #[error("Invalid date range: {0}")]
    InvalidDateRange(String),

    #[error("No data available for the specified range")]
    NoDataAvailable,
}

/// Result type for compliance reporter operations
pub type ComplianceReporterResult<T> = Result<T, ComplianceReporterError>;

/// Export format for compliance reports
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplianceExportFormat {
    Json,
    Csv,
    Pdf,
}

/// Compliance percentage for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCompliance {
    pub project_id: String,
    pub compliance_percentage: f32,
    pub violation_count: usize,
    pub violations_by_severity: HashMap<String, usize>,
    pub last_updated: DateTime<Utc>,
}

impl ProjectCompliance {
    pub fn new(project_id: String) -> Self {
        Self {
            project_id,
            compliance_percentage: 100.0,
            violation_count: 0,
            violations_by_severity: HashMap::new(),
            last_updated: Utc::now(),
        }
    }

    /// Calculate compliance percentage from violation count
    pub fn calculate_compliance(total_checks: usize, violation_count: usize) -> f32 {
        if total_checks == 0 {
            100.0
        } else {
            ((total_checks - violation_count) as f32 / total_checks as f32) * 100.0
        }
    }
}

/// Compliance report containing project-level compliance data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub generated_at: DateTime<Utc>,
    pub generated_by: String,
    pub projects: Vec<ProjectCompliance>,
    pub violations_by_standard: HashMap<String, usize>,
    pub violations_by_severity: HashMap<String, usize>,
    pub overall_compliance: f32,
    pub total_violations: usize,
}

impl ComplianceReport {
    pub fn new(generated_by: String) -> Self {
        Self {
            generated_at: Utc::now(),
            generated_by,
            projects: Vec::new(),
            violations_by_standard: HashMap::new(),
            violations_by_severity: HashMap::new(),
            overall_compliance: 100.0,
            total_violations: 0,
        }
    }

    /// Calculate overall compliance percentage
    pub fn calculate_overall_compliance(&mut self) {
        if self.projects.is_empty() {
            self.overall_compliance = 100.0;
            return;
        }

        let total_compliance: f32 = self.projects.iter().map(|p| p.compliance_percentage).sum();
        self.overall_compliance = total_compliance / self.projects.len() as f32;
    }
}

/// Data point for trend analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceDataPoint {
    pub timestamp: DateTime<Utc>,
    pub compliance_percentage: f32,
    pub violation_count: usize,
    pub violations_by_severity: HashMap<String, usize>,
}

/// Trend direction for compliance
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendDirection {
    Improving,
    Declining,
    Stable,
}

/// Compliance trends over time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceTrends {
    pub project_id: String,
    pub data_points: Vec<ComplianceDataPoint>,
    pub trend_direction: TrendDirection,
    pub improvement_rate: f32,
}

impl ComplianceTrends {
    pub fn new(project_id: String) -> Self {
        Self {
            project_id,
            data_points: Vec::new(),
            trend_direction: TrendDirection::Stable,
            improvement_rate: 0.0,
        }
    }

    /// Calculate trend direction from data points
    pub fn calculate_trend(&mut self) {
        match (self.data_points.first(), self.data_points.last()) {
            (Some(first), Some(last)) if self.data_points.len() >= 2 => {
                self.improvement_rate = last.compliance_percentage - first.compliance_percentage;

                if self.improvement_rate > 0.5 {
                    self.trend_direction = TrendDirection::Improving;
                } else if self.improvement_rate < -0.5 {
                    self.trend_direction = TrendDirection::Declining;
                } else {
                    self.trend_direction = TrendDirection::Stable;
                }
            }
            _ => {
                self.trend_direction = TrendDirection::Stable;
                self.improvement_rate = 0.0;
            }
        }
    }
}

/// Trait for compliance reporting
pub trait ComplianceReporter: Send + Sync {
    /// Generate a compliance report from audit logs
    fn generate_report(
        &self,
        audit_logs: &[AuditLogEntry],
        generated_by: &str,
    ) -> ComplianceReporterResult<ComplianceReport>;

    /// Get compliance trends for a project
    fn get_trends(
        &self,
        project_id: &str,
        audit_logs: &[AuditLogEntry],
    ) -> ComplianceReporterResult<ComplianceTrends>;

    /// List projects ranked by violation count
    fn list_non_compliant_projects(
        &self,
        audit_logs: &[AuditLogEntry],
    ) -> ComplianceReporterResult<Vec<ProjectCompliance>>;

    /// Export report in specified format
    fn export_report(
        &self,
        report: &ComplianceReport,
        format: ComplianceExportFormat,
    ) -> ComplianceReporterResult<String>;
}

/// Default compliance reporter implementation
pub struct DefaultComplianceReporter;

impl DefaultComplianceReporter {
    pub fn new() -> Self {
        Self
    }

    /// Group audit logs by project
    fn group_by_project(audit_logs: &[AuditLogEntry]) -> HashMap<String, Vec<&AuditLogEntry>> {
        let mut groups: HashMap<String, Vec<&AuditLogEntry>> = HashMap::new();
        for log in audit_logs {
            if let Some(project_id) = &log.project_id {
                groups
                    .entry(project_id.clone())
                    .or_default()
                    .push(log);
            }
        }
        groups
    }

    /// Group audit logs by standard
    fn group_by_standard(audit_logs: &[AuditLogEntry]) -> HashMap<String, Vec<&AuditLogEntry>> {
        let mut groups: HashMap<String, Vec<&AuditLogEntry>> = HashMap::new();
        for log in audit_logs {
            groups
                .entry(log.standard_id.clone())
                .or_default()
                .push(log);
        }
        groups
    }

    /// Count violations by severity
    fn count_violations_by_severity(audit_logs: &[AuditLogEntry]) -> HashMap<String, usize> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for log in audit_logs {
            for violation in &log.violations {
                let severity_str = violation.severity.to_string();
                *counts.entry(severity_str).or_insert(0) += 1;
            }
        }
        counts
    }

    /// Export report as JSON
    fn export_json(&self, report: &ComplianceReport) -> ComplianceReporterResult<String> {
        serde_json::to_string_pretty(report)
            .map_err(|e| ComplianceReporterError::ExportError(format!("JSON serialization error: {}", e)))
    }

    /// Export report as CSV
    fn export_csv(&self, report: &ComplianceReport) -> ComplianceReporterResult<String> {
        let mut csv = String::new();
        csv.push_str("Project ID,Compliance %,Violation Count,Last Updated\n");

        for project in &report.projects {
            csv.push_str(&format!(
                "{},{:.2},{},{}\n",
                project.project_id,
                project.compliance_percentage,
                project.violation_count,
                project.last_updated.to_rfc3339()
            ));
        }

        Ok(csv)
    }

    /// Export report as PDF (simplified text format)
    fn export_pdf(&self, report: &ComplianceReport) -> ComplianceReporterResult<String> {
        let mut pdf = String::new();
        pdf.push_str("COMPLIANCE REPORT\n");
        pdf.push_str("=================\n\n");
        pdf.push_str(&format!(
            "Generated: {}\n",
            report.generated_at.to_rfc3339()
        ));
        pdf.push_str(&format!("Generated By: {}\n", report.generated_by));
        pdf.push_str(&format!(
            "Overall Compliance: {:.2}%\n",
            report.overall_compliance
        ));
        pdf.push_str(&format!(
            "Total Violations: {}\n\n",
            report.total_violations
        ));

        pdf.push_str("PROJECT COMPLIANCE\n");
        pdf.push_str("------------------\n");
        for project in &report.projects {
            pdf.push_str(&format!(
                "Project: {}\n  Compliance: {:.2}%\n  Violations: {}\n",
                project.project_id, project.compliance_percentage, project.violation_count
            ));
        }

        Ok(pdf)
    }
}

impl Default for DefaultComplianceReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceReporter for DefaultComplianceReporter {
    fn generate_report(
        &self,
        audit_logs: &[AuditLogEntry],
        generated_by: &str,
    ) -> ComplianceReporterResult<ComplianceReport> {
        let mut report = ComplianceReport::new(generated_by.to_string());

        if audit_logs.is_empty() {
            return Ok(report);
        }

        // Group by project
        let by_project = Self::group_by_project(audit_logs);

        // Calculate project compliance
        for (project_id, logs) in by_project {
            let mut project_compliance = ProjectCompliance::new(project_id);
            let mut total_violations = 0;

            for log in &logs {
                total_violations += log.violations.len();
                for violation in &log.violations {
                    let severity_str = violation.severity.to_string();
                    *project_compliance
                        .violations_by_severity
                        .entry(severity_str)
                        .or_insert(0) += 1;
                }
            }

            project_compliance.violation_count = total_violations;
            // Calculate compliance: if we have violations, compliance is less than 100%
            // Use total violations as the denominator for compliance calculation
            let total_checks = if total_violations > 0 {
                total_violations + logs.len()
            } else {
                1
            };
            project_compliance.compliance_percentage =
                ProjectCompliance::calculate_compliance(total_checks, total_violations);
            project_compliance.last_updated = Utc::now();

            report.total_violations += total_violations;
            report.projects.push(project_compliance);
        }

        // Group by standard
        let by_standard = Self::group_by_standard(audit_logs);
        for (standard_id, logs) in by_standard {
            let violation_count: usize = logs.iter().map(|l| l.violations.len()).sum();
            report
                .violations_by_standard
                .insert(standard_id, violation_count);
        }

        // Count violations by severity
        report.violations_by_severity = Self::count_violations_by_severity(audit_logs);

        // Calculate overall compliance
        report.calculate_overall_compliance();

        Ok(report)
    }

    fn get_trends(
        &self,
        project_id: &str,
        audit_logs: &[AuditLogEntry],
    ) -> ComplianceReporterResult<ComplianceTrends> {
        let mut trends = ComplianceTrends::new(project_id.to_string());

        // Filter logs for this project
        let project_logs: Vec<_> = audit_logs
            .iter()
            .filter(|log| log.project_id.as_deref() == Some(project_id))
            .collect();

        if project_logs.is_empty() {
            return Err(ComplianceReporterError::NoDataAvailable);
        }

        // Group by timestamp (daily)
        let mut daily_data: HashMap<String, Vec<&AuditLogEntry>> = HashMap::new();
        for log in &project_logs {
            let date_key = log.timestamp.format("%Y-%m-%d").to_string();
            daily_data
                .entry(date_key)
                .or_default()
                .push(log);
        }

        // Create data points
        let mut dates: Vec<_> = daily_data.keys().collect();
        dates.sort();

        for date in dates {
            let logs = &daily_data[date];
            let total_violations: usize = logs.iter().map(|l| l.violations.len()).sum();
            let total_checks = if total_violations > 0 {
                total_violations + logs.len()
            } else {
                1
            };
            let compliance_percentage =
                ProjectCompliance::calculate_compliance(total_checks, total_violations);

            // Convert Vec<&AuditLogEntry> to Vec<AuditLogEntry> for count_violations_by_severity
            let logs_owned: Vec<AuditLogEntry> = logs.iter().map(|l| (*l).clone()).collect();
            let violations_by_severity = Self::count_violations_by_severity(&logs_owned);

            trends.data_points.push(ComplianceDataPoint {
                timestamp: logs[0].timestamp,
                compliance_percentage,
                violation_count: total_violations,
                violations_by_severity,
            });
        }

        // Calculate trend
        trends.calculate_trend();

        Ok(trends)
    }

    fn list_non_compliant_projects(
        &self,
        audit_logs: &[AuditLogEntry],
    ) -> ComplianceReporterResult<Vec<ProjectCompliance>> {
        let report = self.generate_report(audit_logs, "system")?;

        let mut projects = report.projects;
        // Sort by violation count (descending)
        projects.sort_by(|a, b| b.violation_count.cmp(&a.violation_count));

        Ok(projects)
    }

    fn export_report(
        &self,
        report: &ComplianceReport,
        format: ComplianceExportFormat,
    ) -> ComplianceReporterResult<String> {
        match format {
            ComplianceExportFormat::Json => self.export_json(report),
            ComplianceExportFormat::Csv => self.export_csv(report),
            ComplianceExportFormat::Pdf => self.export_pdf(report),
        }
    }
}
