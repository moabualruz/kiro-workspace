//! Boilerplate improver for generating and validating improvement proposals
//!
//! This module provides boilerplate optimization capabilities for the learning system.
//! It converts extracted patterns into actionable improvement proposals for boilerplates,
//! with impact analysis and validation. Boilerplate improvements are treated with higher
//! risk assessment than template improvements due to their broader scope.

use crate::core::workspace::WorkspaceIdentity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::error::{LearningError, LearningResult};
use super::pattern_analyzer::Pattern;

/// Boilerplate improvement type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoilerplateImprovementType {
    /// Folder structure improvement
    FolderStructure,
    /// File template improvement
    FileTemplate,
    /// Configuration file improvement
    Configuration,
    /// Build script improvement
    BuildScript,
    /// CI/CD configuration improvement
    CiCd,
    /// Documentation improvement
    Documentation,
    /// Error handling improvement
    ErrorHandling,
    /// Logging improvement
    Logging,
    /// Testing improvement
    Testing,
    /// Security improvement
    Security,
}

impl std::fmt::Display for BoilerplateImprovementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoilerplateImprovementType::FolderStructure => write!(f, "folder_structure"),
            BoilerplateImprovementType::FileTemplate => write!(f, "file_template"),
            BoilerplateImprovementType::Configuration => write!(f, "configuration"),
            BoilerplateImprovementType::BuildScript => write!(f, "build_script"),
            BoilerplateImprovementType::CiCd => write!(f, "ci_cd"),
            BoilerplateImprovementType::Documentation => write!(f, "documentation"),
            BoilerplateImprovementType::ErrorHandling => write!(f, "error_handling"),
            BoilerplateImprovementType::Logging => write!(f, "logging"),
            BoilerplateImprovementType::Testing => write!(f, "testing"),
            BoilerplateImprovementType::Security => write!(f, "security"),
        }
    }
}

/// Risk level for a boilerplate improvement (higher baseline than templates)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum BoilerplateRiskLevel {
    /// Low risk - unlikely to break existing projects
    Low,
    /// Medium risk - may affect some projects
    Medium,
    /// High risk - likely to affect many projects
    High,
    /// Critical risk - affects entire project structure
    Critical,
}

impl std::fmt::Display for BoilerplateRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoilerplateRiskLevel::Low => write!(f, "low"),
            BoilerplateRiskLevel::Medium => write!(f, "medium"),
            BoilerplateRiskLevel::High => write!(f, "high"),
            BoilerplateRiskLevel::Critical => write!(f, "critical"),
        }
    }
}

/// Impact assessment for a boilerplate improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateImpactAssessment {
    /// Scope: percentage of projects affected (0.0 to 1.0)
    pub scope: f64,
    /// Risk level (higher baseline than templates)
    pub risk: BoilerplateRiskLevel,
    /// Benefit score (0.0 to 1.0)
    pub benefit: f64,
    /// Effort score (0.0 to 1.0, where 1.0 is most effort)
    pub effort: f64,
    /// Number of projects that would benefit
    pub affected_projects: usize,
    /// Estimated number of future projects that would benefit
    pub future_projects_benefit: usize,
    /// Whether migration guide is needed
    pub requires_migration_guide: bool,
    /// Whether backward compatibility is maintained
    pub maintains_backward_compatibility: bool,
}

impl BoilerplateImpactAssessment {
    /// Create a new boilerplate impact assessment
    pub fn new(
        scope: f64,
        risk: BoilerplateRiskLevel,
        benefit: f64,
        effort: f64,
        affected_projects: usize,
        future_projects_benefit: usize,
        requires_migration_guide: bool,
        maintains_backward_compatibility: bool,
    ) -> Self {
        BoilerplateImpactAssessment {
            scope: scope.clamp(0.0, 1.0),
            risk,
            benefit: benefit.clamp(0.0, 1.0),
            effort: effort.clamp(0.0, 1.0),
            affected_projects,
            future_projects_benefit,
            requires_migration_guide,
            maintains_backward_compatibility,
        }
    }

    /// Calculate overall impact score (0.0 to 1.0)
    /// Boilerplate improvements use higher risk weighting than templates
    pub fn overall_score(&self) -> f64 {
        // Score = (benefit * scope) - (effort * risk_weight)
        // Boilerplate risk weights are higher due to broader scope
        let risk_weight = match self.risk {
            BoilerplateRiskLevel::Low => 0.15,
            BoilerplateRiskLevel::Medium => 0.4,
            BoilerplateRiskLevel::High => 0.7,
            BoilerplateRiskLevel::Critical => 0.95,
        };
        ((self.benefit * self.scope) - (self.effort * risk_weight)).clamp(0.0, 1.0)
    }

    /// Check if this improvement is high impact
    pub fn is_high_impact(&self) -> bool {
        self.overall_score() >= 0.7
    }

    /// Check if this improvement is low risk
    pub fn is_low_risk(&self) -> bool {
        self.risk == BoilerplateRiskLevel::Low
    }

    /// Check if this improvement is safe to apply
    pub fn is_safe_to_apply(&self) -> bool {
        self.maintains_backward_compatibility && (self.risk <= BoilerplateRiskLevel::Medium)
    }
}

/// Boilerplate improvement proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateImprovementProposal {
    /// Unique improvement identifier
    pub id: String,
    /// Improvement type
    pub improvement_type: BoilerplateImprovementType,
    /// Target boilerplate name
    pub target: String,
    /// Description of the change
    pub change_description: String,
    /// Rationale for the improvement
    pub rationale: String,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Impact assessment
    pub impact: BoilerplateImpactAssessment,
    /// Patterns that support this improvement
    pub supporting_patterns: Vec<String>,
    /// Rollback plan
    pub rollback_plan: String,
    /// Migration guide (if needed)
    pub migration_guide: Option<String>,
    /// Status of the proposal
    pub status: BoilerplateProposalStatus,
    /// Timestamp when proposal was created
    pub created_at: String,
}

impl BoilerplateImprovementProposal {
    /// Create a new boilerplate improvement proposal
    pub fn new(
        id: impl Into<String>,
        improvement_type: BoilerplateImprovementType,
        target: impl Into<String>,
        change_description: impl Into<String>,
        rationale: impl Into<String>,
        confidence: f64,
        impact: BoilerplateImpactAssessment,
        supporting_patterns: Vec<String>,
        rollback_plan: impl Into<String>,
    ) -> Self {
        BoilerplateImprovementProposal {
            id: id.into(),
            improvement_type,
            target: target.into(),
            change_description: change_description.into(),
            rationale: rationale.into(),
            confidence: confidence.clamp(0.0, 1.0),
            impact,
            supporting_patterns,
            rollback_plan: rollback_plan.into(),
            migration_guide: None,
            status: BoilerplateProposalStatus::Proposed,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Set the migration guide
    pub fn with_migration_guide(mut self, guide: impl Into<String>) -> Self {
        self.migration_guide = Some(guide.into());
        self
    }

    /// Check if this proposal has high confidence
    pub fn is_high_confidence(&self) -> bool {
        self.confidence >= 0.8
    }

    /// Check if this proposal is recommended
    pub fn is_recommended(&self) -> bool {
        self.is_high_confidence() && self.impact.is_high_impact() && self.impact.is_safe_to_apply()
    }

    /// Get overall recommendation score
    pub fn recommendation_score(&self) -> f64 {
        (self.confidence + self.impact.overall_score()) / 2.0
    }
}

/// Status of a boilerplate improvement proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoilerplateProposalStatus {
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

impl std::fmt::Display for BoilerplateProposalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoilerplateProposalStatus::Proposed => write!(f, "proposed"),
            BoilerplateProposalStatus::UnderReview => write!(f, "under_review"),
            BoilerplateProposalStatus::Approved => write!(f, "approved"),
            BoilerplateProposalStatus::Rejected => write!(f, "rejected"),
            BoilerplateProposalStatus::Applying => write!(f, "applying"),
            BoilerplateProposalStatus::Applied => write!(f, "applied"),
            BoilerplateProposalStatus::Failed => write!(f, "failed"),
        }
    }
}

/// Boilerplate improvement detector
pub struct BoilerplateImprovementDetector;

impl BoilerplateImprovementDetector {
    /// Detect boilerplate improvements from patterns
    pub fn detect_improvements(
        patterns: &[Pattern],
    ) -> LearningResult<Vec<BoilerplateImprovementProposal>> {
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
    ) -> LearningResult<BoilerplateImprovementProposal> {
        let proposal_id = format!(
            "boil_imp_{}_{}_{}",
            pattern_type,
            pattern.name,
            uuid::Uuid::new_v4()
        );

        let (change_desc, rationale, target, improvement_type, requires_migration) =
            match pattern_type {
                "naming" => (
                    format!(
                        "Update boilerplate to generate {} naming convention",
                        pattern.name
                    ),
                    format!(
                        "Pattern analysis shows {} naming convention is used in {:.0}% of projects",
                        pattern.name,
                        pattern.frequency * 100.0
                    ),
                    format!("naming_{}", pattern.name),
                    BoilerplateImprovementType::FileTemplate,
                    false,
                ),
                "architectural" => (
                    format!("Update boilerplate to generate {} structure", pattern.name),
                    format!(
                        "Pattern analysis shows {} architecture is used in {:.0}% of projects",
                        pattern.name,
                        pattern.frequency * 100.0
                    ),
                    format!("architecture_{}", pattern.name),
                    BoilerplateImprovementType::FolderStructure,
                    true, // Architectural changes typically require migration
                ),
                "domain" => (
                    format!("Update boilerplate to include {} pattern", pattern.name),
                    format!(
                        "Pattern analysis shows {} domain pattern is used in {:.0}% of projects",
                        pattern.name,
                        pattern.frequency * 100.0
                    ),
                    format!("domain_{}", pattern.name),
                    BoilerplateImprovementType::FileTemplate,
                    false,
                ),
                "code" => (
                    format!("Update boilerplate to include {} pattern", pattern.name),
                    format!(
                        "Pattern analysis shows {} code pattern is used in {:.0}% of projects",
                        pattern.name,
                        pattern.frequency * 100.0
                    ),
                    format!("code_{}", pattern.name),
                    BoilerplateImprovementType::FileTemplate,
                    false,
                ),
                _ => {
                    return Err(LearningError::invalid_pattern(format!(
                        "Unknown pattern type: {}",
                        pattern_type
                    )))
                }
            };

        // Boilerplate improvements have higher risk baseline than templates
        let risk = Self::assess_risk(pattern_type);
        let impact = BoilerplateImpactAssessment::new(
            pattern.frequency,
            risk,
            pattern.confidence,
            0.5, // Boilerplate changes typically require more effort than template changes
            pattern.projects.len(),
            (pattern.projects.len() as f64 * 0.5) as usize, // Estimate future benefit
            requires_migration,
            true, // Assume backward compatibility by default
        );

        let rollback_plan = "Revert boilerplate to previous version. Previous version is stored in boilerplate history.".to_string();

        let mut proposal = BoilerplateImprovementProposal::new(
            proposal_id,
            improvement_type,
            target,
            change_desc,
            rationale,
            pattern.confidence,
            impact,
            vec![pattern.name.clone()],
            rollback_plan,
        );

        // Add migration guide if needed
        if requires_migration {
            let migration_guide = format!(
                "Migration Guide for {} Boilerplate Update\n\n\
                 This update changes the project structure. Existing projects should:\n\
                 1. Review the new structure\n\
                 2. Migrate files to new locations\n\
                 3. Update imports and references\n\
                 4. Test thoroughly before committing\n\
                 \n\
                 See boilerplate documentation for detailed migration steps.",
                pattern.name
            );
            proposal = proposal.with_migration_guide(migration_guide);
        }

        Ok(proposal)
    }

    /// Assess risk level for a pattern type (boilerplate-specific)
    fn assess_risk(pattern_type: &str) -> BoilerplateRiskLevel {
        match pattern_type {
            "naming" => BoilerplateRiskLevel::Low, // Naming changes are low risk
            "architectural" => BoilerplateRiskLevel::High, // Architectural changes are high risk for boilerplates
            "domain" => BoilerplateRiskLevel::Medium,      // Domain changes are medium risk
            "code" => BoilerplateRiskLevel::Low,           // Code pattern changes are low risk
            _ => BoilerplateRiskLevel::Medium,
        }
    }
}

/// Boilerplate proposal validator
pub struct BoilerplateProposalValidator;

impl BoilerplateProposalValidator {
    /// Validate a boilerplate improvement proposal
    pub fn validate(
        proposal: &BoilerplateImprovementProposal,
    ) -> LearningResult<BoilerplateValidationResult> {
        let mut issues = Vec::new();
        let mut warnings = Vec::new();

        // Check confidence (higher threshold for boilerplate changes)
        if proposal.confidence < 0.6 {
            issues.push("Confidence score is below 0.6 - proposal may not be reliable for boilerplate changes".to_string());
        } else if proposal.confidence < 0.8 {
            warnings.push("Confidence score is below 0.8 - consider additional review for boilerplate changes".to_string());
        }

        // Check impact (stricter for boilerplate changes)
        if proposal.impact.risk == BoilerplateRiskLevel::Critical {
            issues.push("Critical risk improvement - requires extensive testing".to_string());
        } else if proposal.impact.risk == BoilerplateRiskLevel::High && proposal.impact.scope > 0.3
        {
            warnings.push("High risk improvement affecting more than 30% of projects".to_string());
        }

        // Check supporting patterns
        if proposal.supporting_patterns.is_empty() {
            warnings.push("No supporting patterns provided".to_string());
        }

        // Check rollback plan
        if proposal.rollback_plan.is_empty() {
            issues.push("No rollback plan provided".to_string());
        }

        // Check migration guide for structural changes
        if proposal.impact.requires_migration_guide && proposal.migration_guide.is_none() {
            warnings.push("Migration guide recommended for structural changes".to_string());
        }

        // Check backward compatibility
        if !proposal.impact.maintains_backward_compatibility && proposal.impact.scope > 0.5 {
            issues.push("Backward compatibility not maintained for widespread change".to_string());
        }

        let is_valid = issues.is_empty();

        Ok(BoilerplateValidationResult {
            is_valid,
            issues,
            warnings,
        })
    }

    /// Validate syntax of a proposal
    pub fn validate_syntax(proposal: &BoilerplateImprovementProposal) -> LearningResult<bool> {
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

/// Boilerplate validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateValidationResult {
    /// Whether the proposal is valid
    pub is_valid: bool,
    /// List of validation issues
    pub issues: Vec<String>,
    /// List of validation warnings
    pub warnings: Vec<String>,
}

impl BoilerplateValidationResult {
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

/// Boilerplate improver coordinator
pub struct BoilerplateImprover {
    #[allow(dead_code)]
    workspace_identity: WorkspaceIdentity,
}

impl BoilerplateImprover {
    /// Create a new boilerplate improver
    pub fn new(workspace_identity: WorkspaceIdentity) -> Self {
        BoilerplateImprover { workspace_identity }
    }

    /// Generate improvement proposals from patterns
    pub fn generate_proposals(
        &self,
        patterns: &[Pattern],
    ) -> LearningResult<Vec<BoilerplateImprovementProposal>> {
        // Detect improvements from patterns
        let mut proposals = BoilerplateImprovementDetector::detect_improvements(patterns)?;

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
        proposals: &[BoilerplateImprovementProposal],
    ) -> LearningResult<Vec<(BoilerplateImprovementProposal, BoilerplateValidationResult)>> {
        let mut validated = Vec::new();

        for proposal in proposals {
            let validation = BoilerplateProposalValidator::validate(proposal)?;
            validated.push((proposal.clone(), validation));
        }

        Ok(validated)
    }

    /// Filter proposals by criteria
    pub fn filter_proposals(
        &self,
        proposals: &[BoilerplateImprovementProposal],
        min_confidence: f64,
        max_risk: BoilerplateRiskLevel,
    ) -> Vec<BoilerplateImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.confidence >= min_confidence && p.impact.risk <= max_risk)
            .cloned()
            .collect()
    }

    /// Get recommended proposals
    pub fn get_recommended_proposals(
        &self,
        proposals: &[BoilerplateImprovementProposal],
    ) -> Vec<BoilerplateImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.is_recommended())
            .cloned()
            .collect()
    }

    /// Get safe proposals (low risk and backward compatible)
    pub fn get_safe_proposals(
        &self,
        proposals: &[BoilerplateImprovementProposal],
    ) -> Vec<BoilerplateImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.impact.is_safe_to_apply())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::workspace::WorkspaceType;

    #[test]
    fn test_boilerplate_impact_assessment_creation() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Medium,
            0.9,
            0.5,
            5,
            10,
            true,
            true,
        );

        assert_eq!(impact.scope, 0.8);
        assert_eq!(impact.risk, BoilerplateRiskLevel::Medium);
        assert_eq!(impact.benefit, 0.9);
        assert_eq!(impact.affected_projects, 5);
        assert!(impact.requires_migration_guide);
        assert!(impact.maintains_backward_compatibility);
    }

    #[test]
    fn test_boilerplate_impact_assessment_score() {
        let impact = BoilerplateImpactAssessment::new(
            0.9,
            BoilerplateRiskLevel::Low,
            0.95,
            0.2,
            5,
            10,
            false,
            true,
        );
        let score = impact.overall_score();

        assert!(score > 0.5);
        assert!(impact.is_high_impact());
    }

    #[test]
    fn test_boilerplate_improvement_proposal_creation() {
        let impact = BoilerplateImpactAssessment::new(
            0.9,
            BoilerplateRiskLevel::Low,
            0.95,
            0.2,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        assert_eq!(proposal.id, "test_boil_imp_1");
        assert_eq!(
            proposal.improvement_type,
            BoilerplateImprovementType::FolderStructure
        );
        assert!(proposal.is_high_confidence());
        assert!(proposal.is_recommended());
    }

    #[test]
    fn test_boilerplate_proposal_validator() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Low,
            0.9,
            0.3,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.85,
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = BoilerplateProposalValidator::validate(&proposal).unwrap();
        assert!(validation.passed());
    }

    #[test]
    fn test_boilerplate_proposal_validator_low_confidence() {
        let impact = BoilerplateImpactAssessment::new(
            0.8,
            BoilerplateRiskLevel::Low,
            0.9,
            0.3,
            5,
            10,
            false,
            true,
        );
        let proposal = BoilerplateImprovementProposal::new(
            "test_boil_imp_1",
            BoilerplateImprovementType::FolderStructure,
            "test_boilerplate",
            "Update boilerplate structure",
            "Improves consistency",
            0.5, // Low confidence for boilerplate
            impact,
            vec!["pattern1".to_string()],
            "Revert to previous version",
        );

        let validation = BoilerplateProposalValidator::validate(&proposal).unwrap();
        assert!(!validation.passed());
        assert!(!validation.issues.is_empty());
    }

    #[test]
    fn test_boilerplate_risk_level_ordering() {
        assert!(BoilerplateRiskLevel::Low < BoilerplateRiskLevel::Medium);
        assert!(BoilerplateRiskLevel::Medium < BoilerplateRiskLevel::High);
        assert!(BoilerplateRiskLevel::High < BoilerplateRiskLevel::Critical);
    }

    #[test]
    fn test_boilerplate_improver_creation() {
        let identity = WorkspaceIdentity::personal("test-workspace");
        let improver = BoilerplateImprover::new(identity);
        // Just verify it creates without error
        assert_eq!(
            improver.workspace_identity.workspace_type,
            WorkspaceType::Personal
        );
    }
}
