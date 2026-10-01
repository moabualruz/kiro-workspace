use crate::infrastructure::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use crate::infrastructure::standards::organization::{
    DefaultViolationOrganizer, ViolationStatistics,
};
use std::collections::HashMap;

/// Summary of violations for reporting
#[derive(Clone, Debug)]
pub struct RemediationSummary {
    pub total_remediations: usize,
    pub remediations_by_standard: HashMap<String, usize>,
    pub remediations_by_severity: HashMap<ViolationSeverity, usize>,
    pub common_remediations: Vec<(String, usize)>,
}

impl RemediationSummary {
    /// Generate remediation summary from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut remediations_by_standard: HashMap<String, usize> = HashMap::new();
        let mut remediations_by_severity: HashMap<ViolationSeverity, usize> = HashMap::new();
        let mut remediation_counts: HashMap<String, usize> = HashMap::new();
        let mut total_remediations = 0;

        for violation in violations {
            if violation.remediation_suggestion.is_some() {
                total_remediations += 1;

                *remediations_by_standard
                    .entry(violation.standard_id.clone())
                    .or_insert(0) += 1;

                *remediations_by_severity
                    .entry(violation.severity)
                    .or_insert(0) += 1;

                if let Some(suggestion) = &violation.remediation_suggestion {
                    *remediation_counts.entry(suggestion.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut common_remediations: Vec<_> = remediation_counts.into_iter().collect();
        common_remediations.sort_by_key(|a| std::cmp::Reverse(a.1));
        common_remediations.truncate(10); // Keep top 10

        Self {
            total_remediations,
            remediations_by_standard,
            remediations_by_severity,
            common_remediations,
        }
    }
}

/// Trait for generating violation summaries
pub trait SummaryGenerator: Send + Sync {
    /// Generate violation counts summary
    fn generate_violation_counts(&self, violations: &[StandardViolation])
        -> ViolationCountsSummary;

    /// Generate severity breakdown
    fn generate_severity_breakdown(&self, violations: &[StandardViolation]) -> SeverityBreakdown;

    /// Generate affected files list
    fn generate_affected_files(&self, violations: &[StandardViolation]) -> AffectedFilesSummary;

    /// Generate remediation summary
    fn generate_remediation_summary(&self, violations: &[StandardViolation]) -> RemediationSummary;

    /// Generate complete summary report
    fn generate_complete_summary(&self, violations: &[StandardViolation]) -> CompleteSummary;
}

/// Violation counts summary
#[derive(Clone, Debug)]
pub struct ViolationCountsSummary {
    pub total_violations: usize,
    pub violations_by_standard: Vec<(String, usize)>,
    pub violations_by_severity: Vec<(ViolationSeverity, usize)>,
}

impl ViolationCountsSummary {
    /// Generate violation counts from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let stats = ViolationStatistics::from_violations(violations);

        let mut violations_by_standard: Vec<_> = stats.violations_by_standard.into_iter().collect();
        violations_by_standard.sort_by_key(|a| std::cmp::Reverse(a.1));

        let mut violations_by_severity: Vec<_> = stats.violations_by_severity.into_iter().collect();
        violations_by_severity.sort_by(|a, b| {
            // Sort by severity order (critical first)
            let severity_order = |s: &ViolationSeverity| match s {
                ViolationSeverity::Critical => 0,
                ViolationSeverity::Error => 1,
                ViolationSeverity::Warning => 2,
                ViolationSeverity::Info => 3,
            };
            severity_order(&a.0).cmp(&severity_order(&b.0))
        });

        Self {
            total_violations: stats.total_violations,
            violations_by_standard,
            violations_by_severity,
        }
    }
}

/// Severity breakdown summary
#[derive(Clone, Debug)]
pub struct SeverityBreakdown {
    pub critical_count: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub critical_percentage: f64,
    pub error_percentage: f64,
    pub warning_percentage: f64,
    pub info_percentage: f64,
}

impl SeverityBreakdown {
    /// Generate severity breakdown from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let stats = ViolationStatistics::from_violations(violations);
        let total = stats.total_violations as f64;

        let critical_percentage = if total > 0.0 {
            (stats.critical_count as f64 / total) * 100.0
        } else {
            0.0
        };

        let error_percentage = if total > 0.0 {
            (stats.error_count as f64 / total) * 100.0
        } else {
            0.0
        };

        let warning_percentage = if total > 0.0 {
            (stats.warning_count as f64 / total) * 100.0
        } else {
            0.0
        };

        let info_percentage = if total > 0.0 {
            (stats.info_count as f64 / total) * 100.0
        } else {
            0.0
        };

        Self {
            critical_count: stats.critical_count,
            error_count: stats.error_count,
            warning_count: stats.warning_count,
            info_count: stats.info_count,
            critical_percentage,
            error_percentage,
            warning_percentage,
            info_percentage,
        }
    }
}

/// Affected files summary
#[derive(Clone, Debug)]
pub struct AffectedFilesSummary {
    pub total_files: usize,
    pub files_with_violations: Vec<(String, usize)>,
    pub most_affected_file: Option<String>,
    pub most_affected_file_count: usize,
}

impl AffectedFilesSummary {
    /// Generate affected files summary from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let stats = ViolationStatistics::from_violations(violations);

        let mut files_with_violations: Vec<_> = stats.violations_by_file.into_iter().collect();
        files_with_violations.sort_by_key(|a| std::cmp::Reverse(a.1));

        let (most_affected_file, most_affected_file_count) = files_with_violations
            .first()
            .map(|(file, count)| (Some(file.to_string()), *count))
            .unwrap_or((None, 0));

        Self {
            total_files: stats.affected_files,
            files_with_violations,
            most_affected_file,
            most_affected_file_count,
        }
    }
}

/// Complete summary report
#[derive(Clone, Debug)]
pub struct CompleteSummary {
    pub violation_counts: ViolationCountsSummary,
    pub severity_breakdown: SeverityBreakdown,
    pub affected_files: AffectedFilesSummary,
    pub remediation_summary: RemediationSummary,
    pub statistics: ViolationStatistics,
}

impl CompleteSummary {
    /// Generate complete summary from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        Self {
            violation_counts: ViolationCountsSummary::from_violations(violations),
            severity_breakdown: SeverityBreakdown::from_violations(violations),
            affected_files: AffectedFilesSummary::from_violations(violations),
            remediation_summary: RemediationSummary::from_violations(violations),
            statistics: ViolationStatistics::from_violations(violations),
        }
    }
}

/// Default implementation of SummaryGenerator
pub struct DefaultSummaryGenerator {
    organizer: DefaultViolationOrganizer,
}

impl DefaultSummaryGenerator {
    pub fn new() -> Self {
        Self {
            organizer: DefaultViolationOrganizer::new(),
        }
    }
}

impl Default for DefaultSummaryGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl SummaryGenerator for DefaultSummaryGenerator {
    fn generate_violation_counts(
        &self,
        violations: &[StandardViolation],
    ) -> ViolationCountsSummary {
        ViolationCountsSummary::from_violations(violations)
    }

    fn generate_severity_breakdown(&self, violations: &[StandardViolation]) -> SeverityBreakdown {
        SeverityBreakdown::from_violations(violations)
    }

    fn generate_affected_files(&self, violations: &[StandardViolation]) -> AffectedFilesSummary {
        AffectedFilesSummary::from_violations(violations)
    }

    fn generate_remediation_summary(&self, violations: &[StandardViolation]) -> RemediationSummary {
        RemediationSummary::from_violations(violations)
    }

    fn generate_complete_summary(&self, violations: &[StandardViolation]) -> CompleteSummary {
        CompleteSummary::from_violations(violations)
    }
}
