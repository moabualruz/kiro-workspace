//! Template optimizer for generating and validating improvement proposals
//!
//! This module provides template optimization capabilities for the learning system.
//! It converts extracted patterns into actionable improvement proposals for templates
//! and boilerplates, with impact analysis and validation.

use crate::core::workspace::WorkspaceIdentity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::error::{LearningError, LearningResult};
use super::pattern_analyzer::Pattern;

/// Improvement type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImprovementType {
    /// Template improvement
    Template,
    /// Boilerplate improvement
    Boilerplate,
    /// Workspace rule improvement
    Rule,
}

impl std::fmt::Display for ImprovementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImprovementType::Template => write!(f, "template"),
            ImprovementType::Boilerplate => write!(f, "boilerplate"),
            ImprovementType::Rule => write!(f, "rule"),
        }
    }
}

/// Risk level for an improvement
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum RiskLevel {
    /// Low risk - unlikely to break existing projects
    Low,
    /// Medium risk - may affect some projects
    Medium,
    /// High risk - likely to affect many projects
    High,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "low"),
            RiskLevel::Medium => write!(f, "medium"),
            RiskLevel::High => write!(f, "high"),
        }
    }
}

/// Impact assessment for an improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAssessment {
    /// Scope: percentage of projects affected (0.0 to 1.0)
    pub scope: f64,
    /// Risk level
    pub risk: RiskLevel,
    /// Benefit score (0.0 to 1.0)
    pub benefit: f64,
    /// Effort score (0.0 to 1.0, where 1.0 is most effort)
    pub effort: f64,
    /// Number of projects that would benefit
    pub affected_projects: usize,
    /// Estimated number of future projects that would benefit
    pub future_projects_benefit: usize,
}

impl ImpactAssessment {
    /// Create a new impact assessment
    pub fn new(
        scope: f64,
        risk: RiskLevel,
        benefit: f64,
        effort: f64,
        affected_projects: usize,
        future_projects_benefit: usize,
    ) -> Self {
        ImpactAssessment {
            scope: scope.clamp(0.0, 1.0),
            risk,
            benefit: benefit.clamp(0.0, 1.0),
            effort: effort.clamp(0.0, 1.0),
            affected_projects,
            future_projects_benefit,
        }
    }

    /// Calculate overall impact score (0.0 to 1.0)
    pub fn overall_score(&self) -> f64 {
        // Score = (benefit * scope) - (effort * risk_weight)
        let risk_weight = match self.risk {
            RiskLevel::Low => 0.1,
            RiskLevel::Medium => 0.3,
            RiskLevel::High => 0.6,
        };
        ((self.benefit * self.scope) - (self.effort * risk_weight)).clamp(0.0, 1.0)
    }

    /// Check if this improvement is high impact
    pub fn is_high_impact(&self) -> bool {
        self.overall_score() >= 0.7
    }

    /// Check if this improvement is low risk
    pub fn is_low_risk(&self) -> bool {
        self.risk == RiskLevel::Low
    }
}

/// Improvement proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImprovementProposal {
    /// Unique improvement identifier
    pub id: String,
    /// Improvement type
    pub improvement_type: ImprovementType,
    /// Target template/boilerplate/rule name
    pub target: String,
    /// Description of the change
    pub change_description: String,
    /// Rationale for the improvement
    pub rationale: String,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Impact assessment
    pub impact: ImpactAssessment,
    /// Patterns that support this improvement
    pub supporting_patterns: Vec<String>,
    /// Rollback plan
    pub rollback_plan: String,
    /// Status of the proposal
    pub status: ProposalStatus,
    /// Timestamp when proposal was created
    pub created_at: String,
}

impl ImprovementProposal {
    /// Create a new improvement proposal
    pub fn new(
        id: impl Into<String>,
        improvement_type: ImprovementType,
        target: impl Into<String>,
        change_description: impl Into<String>,
        rationale: impl Into<String>,
        confidence: f64,
        impact: ImpactAssessment,
        supporting_patterns: Vec<String>,
        rollback_plan: impl Into<String>,
    ) -> Self {
        ImprovementProposal {
            id: id.into(),
            improvement_type,
            target: target.into(),
            change_description: change_description.into(),
            rationale: rationale.into(),
            confidence: confidence.clamp(0.0, 1.0),
            impact,
            supporting_patterns,
            rollback_plan: rollback_plan.into(),
            status: ProposalStatus::Proposed,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Check if this proposal has high confidence
    pub fn is_high_confidence(&self) -> bool {
        self.confidence >= 0.8
    }

    /// Check if this proposal is recommended
    pub fn is_recommended(&self) -> bool {
        self.is_high_confidence() && self.impact.is_high_impact()
    }

    /// Get overall recommendation score
    pub fn recommendation_score(&self) -> f64 {
        (self.confidence + self.impact.overall_score()) / 2.0
    }
}

/// Status of an improvement proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProposalStatus {
    /// Proposal has been created
    Proposed,
    /// Proposal is under review
    UnderReview,
    /// Proposal has been approved
    Approved,
    /// Proposal has been rejected
    Rejected,
    /// Proposal is being applied
    Applying,
    /// Proposal has been applied
    Applied,
    /// Proposal application failed
    Failed,
}

impl std::fmt::Display for ProposalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProposalStatus::Proposed => write!(f, "proposed"),
            ProposalStatus::UnderReview => write!(f, "under_review"),
            ProposalStatus::Approved => write!(f, "approved"),
            ProposalStatus::Rejected => write!(f, "rejected"),
            ProposalStatus::Applying => write!(f, "applying"),
            ProposalStatus::Applied => write!(f, "applied"),
            ProposalStatus::Failed => write!(f, "failed"),
        }
    }
}

/// Improvement detector
pub struct ImprovementDetector;

impl ImprovementDetector {
    /// Detect template improvements from patterns
    pub fn detect_improvements(patterns: &[Pattern]) -> LearningResult<Vec<ImprovementProposal>> {
        let mut proposals = Vec::new();

        // Group patterns by type
        let mut patterns_by_type: HashMap<String, Vec<&Pattern>> = HashMap::new();
        for pattern in patterns {
            patterns_by_type
                .entry(pattern.pattern_type.to_string())
                .or_default()
                .push(pattern);
        }

        // Generate proposals for high-confidence patterns
        for (pattern_type, type_patterns) in patterns_by_type {
            for pattern in type_patterns {
                if pattern.is_high_confidence() && pattern.frequency >= 0.8 {
                    let proposal = Self::create_proposal_from_pattern(&pattern_type, pattern)?;
                    proposals.push(proposal);
                }
            }
        }

        Ok(proposals)
    }

    /// Create a proposal from a single pattern
    fn create_proposal_from_pattern(
        pattern_type: &str,
        pattern: &Pattern,
    ) -> LearningResult<ImprovementProposal> {
        let proposal_id = format!(
            "imp_{}_{}_{}",
            pattern_type,
            pattern.name,
            uuid::Uuid::new_v4()
        );

        let (change_desc, rationale, target) = match pattern_type {
            "naming" => (
                format!("Update template to use {} naming convention", pattern.name),
                format!(
                    "Pattern analysis shows {} naming convention is used in {:.0}% of projects",
                    pattern.name,
                    pattern.frequency * 100.0
                ),
                format!("naming_{}", pattern.name),
            ),
            "architectural" => (
                format!("Update template to generate {} structure", pattern.name),
                format!(
                    "Pattern analysis shows {} architecture is used in {:.0}% of projects",
                    pattern.name,
                    pattern.frequency * 100.0
                ),
                format!("architecture_{}", pattern.name),
            ),
            "domain" => (
                format!("Update template to include {} pattern", pattern.name),
                format!(
                    "Pattern analysis shows {} domain pattern is used in {:.0}% of projects",
                    pattern.name,
                    pattern.frequency * 100.0
                ),
                format!("domain_{}", pattern.name),
            ),
            "code" => (
                format!("Update template to include {} pattern", pattern.name),
                format!(
                    "Pattern analysis shows {} code pattern is used in {:.0}% of projects",
                    pattern.name,
                    pattern.frequency * 100.0
                ),
                format!("code_{}", pattern.name),
            ),
            _ => {
                return Err(LearningError::invalid_pattern(format!(
                    "Unknown pattern type: {}",
                    pattern_type
                )))
            }
        };

        let impact = ImpactAssessment::new(
            pattern.frequency,
            Self::assess_risk(pattern_type),
            pattern.confidence,
            0.3, // Assume moderate effort for template updates
            pattern.projects.len(),
            (pattern.projects.len() as f64 * 0.5) as usize, // Estimate future benefit
        );

        let rollback_plan = "Revert template to previous version. Previous version is stored in template history.".to_string();

        Ok(ImprovementProposal::new(
            proposal_id,
            ImprovementType::Template,
            target,
            change_desc,
            rationale,
            pattern.confidence,
            impact,
            vec![pattern.name.clone()],
            rollback_plan,
        ))
    }

    /// Assess risk level for a pattern type
    fn assess_risk(pattern_type: &str) -> RiskLevel {
        match pattern_type {
            "naming" => RiskLevel::Low,           // Naming changes are low risk
            "architectural" => RiskLevel::Medium, // Architectural changes are medium risk
            "domain" => RiskLevel::Medium,        // Domain changes are medium risk
            "code" => RiskLevel::Low,             // Code pattern changes are low risk
            _ => RiskLevel::Medium,
        }
    }
}

/// Proposal validator
pub struct ProposalValidator;

impl ProposalValidator {
    /// Validate an improvement proposal
    pub fn validate(proposal: &ImprovementProposal) -> LearningResult<ValidationResult> {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Check confidence
        if proposal.confidence < 0.5 {
            issues.push("Confidence score is below 0.5 - proposal may not be reliable".to_string());
        } else if proposal.confidence < 0.7 {
            warnings.push("Confidence score is below 0.7 - consider additional review".to_string());
        }

        // Check impact
        if proposal.impact.risk == RiskLevel::High && proposal.impact.scope > 0.5 {
            issues.push("High risk improvement affecting more than 50% of projects".to_string());
        }

        // Check supporting patterns
        if proposal.supporting_patterns.is_empty() {
            warnings.push("No supporting patterns provided".to_string());
        }

        // Check rollback plan
        if proposal.rollback_plan.is_empty() {
            issues.push("No rollback plan provided".to_string());
        }

        let is_valid = issues.is_empty();

        Ok(ValidationResult {
            is_valid,
            issues,
            warnings,
        })
    }

    /// Validate syntax of a proposal
    pub fn validate_syntax(proposal: &ImprovementProposal) -> LearningResult<bool> {
        // Check that required fields are non-empty
        if proposal.id.is_empty() {
            return Err(LearningError::invalid_pattern(
                "Proposal ID cannot be empty",
            ));
        }
        if proposal.target.is_empty() {
            return Err(LearningError::invalid_pattern(
                "Proposal target cannot be empty",
            ));
        }
        if proposal.change_description.is_empty() {
            return Err(LearningError::invalid_pattern(
                "Change description cannot be empty",
            ));
        }

        Ok(true)
    }
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether the proposal is valid
    pub is_valid: bool,
    /// List of validation issues
    pub issues: Vec<String>,
    /// List of validation warnings
    pub warnings: Vec<String>,
}

impl ValidationResult {
    /// Check if validation passed
    pub fn passed(&self) -> bool {
        self.is_valid
    }

    /// Get all validation messages
    pub fn all_messages(&self) -> Vec<&str> {
        let mut messages: Vec<&str> = self.issues.iter().map(|s| s.as_str()).collect();
        messages.extend(self.warnings.iter().map(|s| s.as_str()));
        messages
    }
}

/// Template optimizer coordinator
pub struct TemplateOptimizer {
    #[allow(dead_code)]
    workspace_identity: WorkspaceIdentity,
}

impl TemplateOptimizer {
    /// Create a new template optimizer
    pub fn new(workspace_identity: WorkspaceIdentity) -> Self {
        TemplateOptimizer { workspace_identity }
    }

    /// Generate improvement proposals from patterns
    pub fn generate_proposals(
        &self,
        patterns: &[Pattern],
    ) -> LearningResult<Vec<ImprovementProposal>> {
        // Detect improvements from patterns
        let mut proposals = ImprovementDetector::detect_improvements(patterns)?;

        // Sort by recommendation score (highest first)
        proposals.sort_by(|a, b| {
            b.recommendation_score()
                .partial_cmp(&a.recommendation_score())
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(proposals)
    }

    /// Validate improvement proposals
    pub fn validate_proposals(
        &self,
        proposals: &[ImprovementProposal],
    ) -> LearningResult<Vec<(ImprovementProposal, ValidationResult)>> {
        let mut validated = Vec::new();

        for proposal in proposals {
            let validation = ProposalValidator::validate(proposal)?;
            validated.push((proposal.clone(), validation));
        }

        Ok(validated)
    }

    /// Filter proposals by criteria
    pub fn filter_proposals(
        &self,
        proposals: &[ImprovementProposal],
        min_confidence: f64,
        max_risk: RiskLevel,
    ) -> Vec<ImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.confidence >= min_confidence && p.impact.risk <= max_risk)
            .cloned()
            .collect()
    }

    /// Get recommended proposals
    pub fn get_recommended_proposals(
        &self,
        proposals: &[ImprovementProposal],
    ) -> Vec<ImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.is_recommended())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_impact_assessment_creation() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);

        assert_eq!(impact.scope, 0.8);
        assert_eq!(impact.risk, RiskLevel::Low);
        assert_eq!(impact.benefit, 0.9);
        assert_eq!(impact.affected_projects, 5);
    }

    #[test]
    fn test_impact_assessment_score() {
        let impact = ImpactAssessment::new(0.9, RiskLevel::Low, 0.95, 0.2, 5, 10);
        let score = impact.overall_score();

        assert!(score > 0.5);
        assert!(impact.is_high_impact());
    }

    #[test]
    fn test_improvement_proposal_creation() {
        let impact = ImpactAssessment::new(0.9, RiskLevel::Low, 0.95, 0.2, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        assert_eq!(proposal.id, "test_imp_1");
        assert_eq!(proposal.improvement_type, ImprovementType::Template);
        assert!(proposal.is_high_confidence());
        assert!(proposal.is_recommended());
    }

    #[test]
    fn test_proposal_validator() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = ProposalValidator::validate(&proposal).unwrap();
        assert!(validation.passed());
    }

    #[test]
    fn test_proposal_validator_low_confidence() {
        let impact = ImpactAssessment::new(0.8, RiskLevel::Low, 0.9, 0.3, 5, 10);
        let proposal = ImprovementProposal::new(
            "test_imp_1",
            ImprovementType::Template,
            "test_template",
            "Update template",
            "Improves consistency",
            0.4, // Low confidence
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = ProposalValidator::validate(&proposal).unwrap();
        assert!(!validation.passed());
        assert!(!validation.issues.is_empty());
    }

    #[test]
    fn test_risk_level_ordering() {
        assert!(RiskLevel::Low < RiskLevel::Medium);
        assert!(RiskLevel::Medium < RiskLevel::High);
    }
}
