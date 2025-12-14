//! Project Ranker for Compliance Reporting
//!
//! This module provides functionality to rank projects by compliance status,
//! provide drill-down access to violations, and generate remediation guidance.

use super::compliance_reporting::*;
use async_trait::async_trait;

/// Error type for project ranking operations
#[derive(Debug, Clone)]
pub enum ProjectRankingError {
    /// No projects found
    NoProjectsFound,
    /// Invalid ranking criteria
    InvalidCriteria(String),
    /// Storage error
    StorageError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for ProjectRankingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectRankingError::NoProjectsFound => write!(f, "No projects found"),
            ProjectRankingError::InvalidCriteria(msg) => write!(f, "Invalid criteria: {}", msg),
            ProjectRankingError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            ProjectRankingError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for ProjectRankingError {}

pub type ProjectRankingResult<T> = Result<T, ProjectRankingError>;

/// Trait for project ranking operations
#[async_trait]
pub trait ProjectRanker: Send + Sync {
    /// Rank projects by specified criteria
    async fn rank_projects(
        &self,
        projects: Vec<ProjectCompliance>,
        sort_by: RankingCriteria,
    ) -> ProjectRankingResult<Vec<RankedProject>>;

    /// Get violations for a specific project
    async fn get_project_violations(
        &self,
        project_id: &str,
        violations: Vec<Violation>,
        filters: ViolationFilters,
    ) -> ProjectRankingResult<Vec<ViolationDetail>>;

    /// Get remediation guidance for a violation
    async fn get_remediation_guidance(
        &self,
        violation: &Violation,
    ) -> ProjectRankingResult<RemediationGuidance>;
}

/// Default implementation of project ranker
pub struct DefaultProjectRanker;

impl DefaultProjectRanker {
    /// Create a new project ranker
    pub fn new() -> Self {
        DefaultProjectRanker
    }

    /// Filter violations by project
    fn filter_violations_by_project(violations: &[Violation], _project_id: &str) -> Vec<Violation> {
        // In a real implementation, violations would have project_id
        // For now, we return all violations for the project
        violations.to_vec()
    }

    /// Apply violation filters
    fn apply_violation_filters(
        violations: Vec<Violation>,
        filters: &ViolationFilters,
    ) -> Vec<Violation> {
        violations
            .into_iter()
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
                    if !types.contains(&v.rule_id) {
                        return false;
                    }
                }

                true
            })
            .collect()
    }

    /// Convert violation to violation detail
    fn violation_to_detail(violation: &Violation) -> ViolationDetail {
        ViolationDetail {
            violation_id: violation.id.clone(),
            standard_id: violation.standard_id.clone(),
            rule_id: violation.rule_id.clone(),
            severity: violation.severity,
            location: violation.location.clone(),
            message: violation.message.clone(),
            suggestion: violation.suggestion.clone(),
            remediation_status: RemediationStatusType::Pending,
        }
    }

    /// Generate remediation guidance for a violation
    fn generate_remediation_guidance(violation: &Violation) -> RemediationGuidance {
        // Generate guidance based on violation type
        let steps = match violation.rule_id.as_str() {
            "naming-convention" => vec![
                "Review the naming convention rules for your standard".to_string(),
                "Rename the identifier to follow the convention".to_string(),
                "Run validation to confirm the fix".to_string(),
            ],
            "unused-variable" => vec![
                "Identify the unused variable".to_string(),
                "Remove the variable or use it in the code".to_string(),
                "Run validation to confirm the fix".to_string(),
            ],
            "missing-documentation" => vec![
                "Add documentation comments to the code".to_string(),
                "Include description of purpose and parameters".to_string(),
                "Run validation to confirm the fix".to_string(),
            ],
            _ => vec![
                "Review the violation message and suggestion".to_string(),
                "Apply the suggested fix".to_string(),
                "Run validation to confirm the fix".to_string(),
            ],
        };

        let estimated_effort = match violation.severity {
            Severity::Critical => "30 minutes".to_string(),
            Severity::High => "20 minutes".to_string(),
            Severity::Medium => "10 minutes".to_string(),
            Severity::Low => "5 minutes".to_string(),
            Severity::Info => "2 minutes".to_string(),
        };

        let related_standards = vec![violation.standard_id.clone()];

        let examples = vec![format!(
            "Example: {}",
            violation
                .suggestion
                .as_ref()
                .unwrap_or(&"See documentation".to_string())
        )];

        RemediationGuidance {
            steps,
            estimated_effort,
            related_standards,
            examples,
        }
    }
}

impl Default for DefaultProjectRanker {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProjectRanker for DefaultProjectRanker {
    async fn rank_projects(
        &self,
        projects: Vec<ProjectCompliance>,
        sort_by: RankingCriteria,
    ) -> ProjectRankingResult<Vec<RankedProject>> {
        if projects.is_empty() {
            return Err(ProjectRankingError::NoProjectsFound);
        }

        let mut ranked_projects: Vec<RankedProject> = projects
            .into_iter()
            .map(|p| RankedProject {
                project_id: p.project_id,
                project_name: p.project_name,
                compliance_percentage: p.compliance_percentage,
                violation_count: p.violation_count,
                violations_by_severity: p.violations_by_severity,
                last_updated: p.last_updated,
                rank: 0, // Will be set after sorting
            })
            .collect();

        // Sort by criteria
        match sort_by {
            RankingCriteria::ViolationCount => {
                ranked_projects.sort_by_key(|p| p.violation_count);
            },
            RankingCriteria::Severity => {
                // Sort by highest severity violations first
                ranked_projects.sort_by(|a, b| {
                    // Count critical violations
                    let a_critical = a
                        .violations_by_severity
                        .get("Critical")
                        .copied()
                        .unwrap_or(0);
                    let b_critical = b
                        .violations_by_severity
                        .get("Critical")
                        .copied()
                        .unwrap_or(0);

                    if a_critical != b_critical {
                        return b_critical.cmp(&a_critical);
                    }

                    // Then count high violations
                    let a_high = a.violations_by_severity.get("High").copied().unwrap_or(0);
                    let b_high = b.violations_by_severity.get("High").copied().unwrap_or(0);

                    b_high.cmp(&a_high)
                });
            },
            RankingCriteria::CompliancePercentage => {
                ranked_projects.sort_by(|a, b| {
                    b.compliance_percentage
                        .partial_cmp(&a.compliance_percentage)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            },
            RankingCriteria::LastUpdated => {
                ranked_projects.sort_by(|a, b| b.last_updated.cmp(&a.last_updated));
            },
        }

        // Assign ranks
        for (index, project) in ranked_projects.iter_mut().enumerate() {
            project.rank = index + 1;
        }

        Ok(ranked_projects)
    }

    async fn get_project_violations(
        &self,
        project_id: &str,
        violations: Vec<Violation>,
        filters: ViolationFilters,
    ) -> ProjectRankingResult<Vec<ViolationDetail>> {
        // Filter violations by project
        let project_violations = Self::filter_violations_by_project(&violations, project_id);

        if project_violations.is_empty() {
            return Err(ProjectRankingError::NoProjectsFound);
        }

        // Apply filters
        let filtered_violations = Self::apply_violation_filters(project_violations, &filters);

        if filtered_violations.is_empty() {
            return Err(ProjectRankingError::NoProjectsFound);
        }

        // Convert to violation details
        let details: Vec<ViolationDetail> = filtered_violations
            .iter()
            .map(Self::violation_to_detail)
            .collect();

        Ok(details)
    }

    async fn get_remediation_guidance(
        &self,
        violation: &Violation,
    ) -> ProjectRankingResult<RemediationGuidance> {
        let guidance = Self::generate_remediation_guidance(violation);
        Ok(guidance)
    }
}
