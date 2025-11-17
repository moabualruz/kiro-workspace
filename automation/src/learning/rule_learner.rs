//! Rule learner for generating and validating rule improvement proposals
//!
//! This module provides rule optimization capabilities for the learning system.
//! It converts extracted patterns into actionable improvement proposals for workspace rules,
//! with impact analysis and validation. Rule improvements are treated with highest
//! risk assessment due to their workspace-wide scope and impact on all projects.

use crate::core::prelude::*;
use serde::{Deserialize, Serialize};

use super::error::LearningResult;
use super::pattern_analyzer::Pattern;

/// Rule improvement type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RuleImprovementType {
    /// Naming convention rule
    NamingConvention,
    /// Folder structure rule
    FolderStructure,
    /// File organization rule
    FileOrganization,
    /// Configuration standards rule
    ConfigurationStandards,
    /// Error handling rule
    ErrorHandling,
    /// Logging rule
    Logging,
    /// Testing rule
    Testing,
    /// Documentation rule
    Documentation,
    /// Security rule
    Security,
    /// Compliance rule
    Compliance,
    /// Isolation rule
    Isolation,
    /// Sharing rule
    Sharing,
}

impl std::fmt::Display for RuleImprovementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleImprovementType::NamingConvention => write!(f, "naming_convention"),
            RuleImprovementType::FolderStructure => write!(f, "folder_structure"),
            RuleImprovementType::FileOrganization => write!(f, "file_organization"),
            RuleImprovementType::ConfigurationStandards => write!(f, "configuration_standards"),
            RuleImprovementType::ErrorHandling => write!(f, "error_handling"),
            RuleImprovementType::Logging => write!(f, "logging"),
            RuleImprovementType::Testing => write!(f, "testing"),
            RuleImprovementType::Documentation => write!(f, "documentation"),
            RuleImprovementType::Security => write!(f, "security"),
            RuleImprovementType::Compliance => write!(f, "compliance"),
            RuleImprovementType::Isolation => write!(f, "isolation"),
            RuleImprovementType::Sharing => write!(f, "sharing"),
        }
    }
}

/// Risk level for a rule improvement (highest baseline due to workspace-wide scope)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum RuleRiskLevel {
    /// Low risk - unlikely to affect existing projects
    Low,
    /// Medium risk - may affect some projects
    Medium,
    /// High risk - likely to affect many projects
    High,
    /// Critical risk - affects all projects in workspace
    Critical,
}

impl std::fmt::Display for RuleRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleRiskLevel::Low => write!(f, "low"),
            RuleRiskLevel::Medium => write!(f, "medium"),
            RuleRiskLevel::High => write!(f, "high"),
            RuleRiskLevel::Critical => write!(f, "critical"),
        }
    }
}

/// Enforcement level for a rule
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnforcementLevel {
    /// Error - block execution if violated
    Error,
    /// Warning - warn but allow execution
    Warning,
    /// Info - informational only
    Info,
}

impl std::fmt::Display for EnforcementLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnforcementLevel::Error => write!(f, "error"),
            EnforcementLevel::Warning => write!(f, "warning"),
            EnforcementLevel::Info => write!(f, "info"),
        }
    }
}

/// Impact assessment for a rule improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleImpactAssessment {
    /// Scope: percentage of projects affected (0.0 to 1.0)
    pub scope: f64,
    /// Risk level (highest baseline due to workspace-wide scope)
    pub risk: RuleRiskLevel,
    /// Benefit score (0.0 to 1.0)
    pub benefit: f64,
    /// Effort score (0.0 to 1.0, where 1.0 is most effort)
    pub effort: f64,
    /// Number of projects that would be affected
    pub affected_projects: usize,
    /// Estimated number of future projects that would benefit
    pub future_projects_benefit: usize,
    /// Whether migration guide is needed
    pub requires_migration_guide: bool,
    /// Whether backward compatibility is maintained
    pub maintains_backward_compatibility: bool,
    /// Disruption level (how disruptive to existing workflows)
    pub disruption_level: f64,
    /// Suggested grace period in days
    pub suggested_grace_period_days: u32,
}

impl RuleImpactAssessment {
    /// Create a new rule impact assessment
    pub fn new(
        scope: f64,
        risk: RuleRiskLevel,
        benefit: f64,
        effort: f64,
        affected_projects: usize,
        future_projects_benefit: usize,
        requires_migration_guide: bool,
        maintains_backward_compatibility: bool,
        disruption_level: f64,
        suggested_grace_period_days: u32,
    ) -> Self {
        RuleImpactAssessment {
            scope: scope.clamp(0.0, 1.0),
            risk,
            benefit: benefit.clamp(0.0, 1.0),
            effort: effort.clamp(0.0, 1.0),
            affected_projects,
            future_projects_benefit,
            requires_migration_guide,
            maintains_backward_compatibility,
            disruption_level: disruption_level.clamp(0.0, 1.0),
            suggested_grace_period_days,
        }
    }

    /// Calculate overall impact score (0.0 to 1.0)
    /// Rule improvements use highest risk weighting due to workspace-wide scope
    pub fn overall_score(&self) -> f64 {
        // Score = (benefit * scope) - (effort * risk_weight * disruption)
        // Rule risk weights are highest due to workspace-wide scope
        let risk_weight = match self.risk {
            RuleRiskLevel::Low => 0.2,
            RuleRiskLevel::Medium => 0.5,
            RuleRiskLevel::High => 0.8,
            RuleRiskLevel::Critical => 0.99,
        };
        ((self.benefit * self.scope) - (self.effort * risk_weight * self.disruption_level))
            .clamp(0.0, 1.0)
    }

    /// Check if this improvement is high impact
    pub fn is_high_impact(&self) -> bool {
        self.overall_score() >= 0.7
    }

    /// Check if this improvement is low risk
    pub fn is_low_risk(&self) -> bool {
        self.risk == RuleRiskLevel::Low
    }

    /// Check if this improvement is safe to apply
    pub fn is_safe_to_apply(&self) -> bool {
        self.is_low_risk() && self.maintains_backward_compatibility
    }
}

/// Proposal status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RuleProposalStatus {
    /// Proposed - awaiting review
    Proposed,
    /// Approved - approved but not yet enforced
    Approved,
    /// Enforced - actively enforced
    Enforced,
    /// Deprecated - being phased out
    Deprecated,
    /// Rejected - rejected by reviewer
    Rejected,
}

impl std::fmt::Display for RuleProposalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleProposalStatus::Proposed => write!(f, "proposed"),
            RuleProposalStatus::Approved => write!(f, "approved"),
            RuleProposalStatus::Enforced => write!(f, "enforced"),
            RuleProposalStatus::Deprecated => write!(f, "deprecated"),
            RuleProposalStatus::Rejected => write!(f, "rejected"),
        }
    }
}

/// Rule improvement proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleImprovementProposal {
    /// Unique proposal ID
    pub id: String,
    /// Improvement type
    pub improvement_type: RuleImprovementType,
    /// Target rule name (or new rule name if creating new rule)
    pub target_rule: String,
    /// Description of the change
    pub change_description: String,
    /// Rationale for the improvement
    pub rationale: String,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Impact assessment
    pub impact: RuleImpactAssessment,
    /// Proposed enforcement level
    pub enforcement_level: EnforcementLevel,
    /// Projects that would be affected
    pub affected_projects: Vec<String>,
    /// Patterns that support this proposal
    pub supporting_patterns: Vec<String>,
    /// Proposal status
    pub status: RuleProposalStatus,
    /// Suggested rule content/definition
    pub rule_definition: String,
    /// Rollback plan
    pub rollback_plan: String,
}

impl RuleImprovementProposal {
    /// Create a new rule improvement proposal
    pub fn new(
        id: impl Into<String>,
        improvement_type: RuleImprovementType,
        target_rule: impl Into<String>,
        change_description: impl Into<String>,
        rationale: impl Into<String>,
        confidence: f64,
        impact: RuleImpactAssessment,
        enforcement_level: EnforcementLevel,
        affected_projects: Vec<String>,
        supporting_patterns: Vec<String>,
        rule_definition: impl Into<String>,
        rollback_plan: impl Into<String>,
    ) -> Self {
        RuleImprovementProposal {
            id: id.into(),
            improvement_type,
            target_rule: target_rule.into(),
            change_description: change_description.into(),
            rationale: rationale.into(),
            confidence: confidence.clamp(0.0, 1.0),
            impact,
            enforcement_level,
            affected_projects,
            supporting_patterns,
            status: RuleProposalStatus::Proposed,
            rule_definition: rule_definition.into(),
            rollback_plan: rollback_plan.into(),
        }
    }

    /// Check if this proposal is ready for approval
    pub fn is_ready_for_approval(&self) -> bool {
        self.confidence >= 0.7 && self.impact.is_safe_to_apply()
    }

    /// Check if this proposal requires high-level approval
    pub fn requires_high_level_approval(&self) -> bool {
        self.impact.risk >= RuleRiskLevel::High || self.impact.scope >= 0.5
    }

    /// Approve this proposal
    pub fn approve(&mut self) {
        self.status = RuleProposalStatus::Approved;
    }

    /// Reject this proposal
    pub fn reject(&mut self) {
        self.status = RuleProposalStatus::Rejected;
    }

    /// Mark as enforced
    pub fn mark_enforced(&mut self) {
        self.status = RuleProposalStatus::Enforced;
    }

    /// Mark as deprecated
    pub fn mark_deprecated(&mut self) {
        self.status = RuleProposalStatus::Deprecated;
    }
}

/// Validation result for a rule proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleValidationResult {
    /// Whether validation passed
    pub is_valid: bool,
    /// Validation errors
    pub errors: Vec<String>,
    /// Validation warnings
    pub warnings: Vec<String>,
    /// Suggestions for improvement
    pub suggestions: Vec<String>,
}

impl RuleValidationResult {
    /// Create a new validation result
    pub fn new(is_valid: bool) -> Self {
        RuleValidationResult {
            is_valid,
            errors: Vec::new(),
            warnings: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Add an error
    pub fn add_error(&mut self, error: impl Into<String>) {
        self.errors.push(error.into());
        self.is_valid = false;
    }

    /// Add a warning
    pub fn add_warning(&mut self, warning: impl Into<String>) {
        self.warnings.push(warning.into());
    }

    /// Add a suggestion
    pub fn add_suggestion(&mut self, suggestion: impl Into<String>) {
        self.suggestions.push(suggestion.into());
    }

    /// Check if validation has issues
    pub fn has_issues(&self) -> bool {
        !self.errors.is_empty() || !self.warnings.is_empty()
    }
}

/// Rule improvement detector
pub struct RuleImprovementDetector;

impl RuleImprovementDetector {
    /// Detect rule improvement opportunities from patterns
    pub fn detect_improvements(
        patterns: &[Pattern],
        existing_rules: &[String],
    ) -> LearningResult<Vec<(RuleImprovementType, String, f64)>> {
        let mut improvements = Vec::new();

        for pattern in patterns {
            // Only consider high-confidence patterns
            if pattern.confidence < 0.7 {
                continue;
            }

            // Map pattern to rule improvement type
            let improvement_type = match pattern.pattern_type {
                super::pattern_analyzer::PatternType::Naming => {
                    RuleImprovementType::NamingConvention
                }
                super::pattern_analyzer::PatternType::Architectural => {
                    RuleImprovementType::FolderStructure
                }
                super::pattern_analyzer::PatternType::Domain => {
                    RuleImprovementType::FileOrganization
                }
                super::pattern_analyzer::PatternType::Code => RuleImprovementType::ErrorHandling,
            };

            // Check if rule already exists
            let rule_name = format!("{}-rule", pattern.name);
            let rule_exists = existing_rules.iter().any(|r| r == &rule_name);

            // Generate improvement opportunity
            let confidence = pattern.confidence;
            improvements.push((improvement_type, rule_name, confidence));
        }

        Ok(improvements)
    }

    /// Detect which patterns support a specific rule
    pub fn detect_supporting_patterns(
        patterns: &[Pattern],
        rule_type: RuleImprovementType,
    ) -> LearningResult<Vec<String>> {
        let mut supporting = Vec::new();

        for pattern in patterns {
            if pattern.confidence < 0.7 {
                continue;
            }

            let matches = match rule_type {
                RuleImprovementType::NamingConvention => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Naming
                }
                RuleImprovementType::FolderStructure => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Architectural
                }
                RuleImprovementType::FileOrganization => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Architectural
                }
                RuleImprovementType::ErrorHandling => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Code
                }
                RuleImprovementType::Logging => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Code
                }
                RuleImprovementType::Testing => {
                    pattern.pattern_type == super::pattern_analyzer::PatternType::Code
                }
                _ => false,
            };

            if matches {
                supporting.push(pattern.name.clone());
            }
        }

        Ok(supporting)
    }
}

/// Rule proposal generator
pub struct RuleProposalGenerator;

impl RuleProposalGenerator {
    /// Generate a rule proposal from an improvement opportunity
    pub fn generate_proposal(
        improvement_type: RuleImprovementType,
        target_rule: &str,
        patterns: &[Pattern],
        affected_projects: Vec<String>,
        total_projects: usize,
    ) -> LearningResult<RuleImprovementProposal> {
        // Calculate confidence from supporting patterns
        let supporting_patterns: Vec<String> = patterns
            .iter()
            .filter(|p| p.confidence >= 0.7)
            .map(|p| p.name.clone())
            .collect();

        let confidence = if supporting_patterns.is_empty() {
            0.5
        } else {
            supporting_patterns
                .iter()
                .map(|_| 0.8)
                .sum::<f64>()
                / supporting_patterns.len() as f64
        };

        // Calculate impact
        let scope = affected_projects.len() as f64 / total_projects.max(1) as f64;
        let risk = if scope > 0.8 {
            RuleRiskLevel::Critical
        } else if scope > 0.5 {
            RuleRiskLevel::High
        } else if scope > 0.2 {
            RuleRiskLevel::Medium
        } else {
            RuleRiskLevel::Low
        };

        let benefit = confidence;
        let effort = 0.3; // Rules are typically low effort to implement
        let disruption = scope * 0.8; // Disruption scales with scope

        let grace_period = match risk {
            RuleRiskLevel::Low => 7,
            RuleRiskLevel::Medium => 14,
            RuleRiskLevel::High => 21,
            RuleRiskLevel::Critical => 30,
        };

        let impact = RuleImpactAssessment::new(
            scope,
            risk,
            benefit,
            effort,
            affected_projects.len(),
            (total_projects as f64 * 0.3) as usize, // Estimate 30% of future projects
            scope > 0.3,
            true, // Rules typically maintain backward compatibility
            disruption,
            grace_period,
        );

        let enforcement_level = if confidence >= 0.9 {
            EnforcementLevel::Error
        } else if confidence >= 0.7 {
            EnforcementLevel::Warning
        } else {
            EnforcementLevel::Info
        };

        let proposal = RuleImprovementProposal::new(
            format!("rule-{}-{}", improvement_type, uuid::Uuid::new_v4()),
            improvement_type,
            target_rule,
            format!("Enforce {} based on workspace patterns", improvement_type),
            format!(
                "Analysis of {} projects shows {} pattern with {:.0}% confidence",
                affected_projects.len(),
                improvement_type,
                confidence * 100.0
            ),
            confidence,
            impact,
            enforcement_level,
            affected_projects,
            supporting_patterns,
            format!("# {} Rule\n\nEnforce {} across workspace", target_rule, improvement_type),
            format!("Revert to previous rule version or disable enforcement"),
        );

        Ok(proposal)
    }
}

/// Rule proposal validator
pub struct RuleProposalValidator;

impl RuleProposalValidator {
    /// Validate a rule proposal
    pub fn validate(proposal: &RuleImprovementProposal) -> LearningResult<RuleValidationResult> {
        let mut result = RuleValidationResult::new(true);

        // Check confidence
        if proposal.confidence < 0.5 {
            result.add_error("Confidence score too low (< 0.5)");
        }

        // Check impact assessment
        if proposal.impact.affected_projects == 0 && proposal.impact.scope > 0.0 {
            result.add_warning("Impact assessment inconsistent: scope > 0 but no affected projects");
        }

        // Check rule definition
        if proposal.rule_definition.is_empty() {
            result.add_error("Rule definition is empty");
        }

        // Check rollback plan
        if proposal.rollback_plan.is_empty() {
            result.add_error("Rollback plan is empty");
        }

        // Check supporting patterns
        if proposal.supporting_patterns.is_empty() && proposal.confidence < 0.8 {
            result.add_warning("No supporting patterns and confidence < 0.8");
        }

        // Suggest grace period if high risk
        if proposal.impact.risk >= RuleRiskLevel::High {
            result.add_suggestion(format!(
                "Consider grace period of {} days for high-risk rule",
                proposal.impact.suggested_grace_period_days
            ));
        }

        // Suggest migration guide if needed
        if proposal.impact.requires_migration_guide {
            result.add_suggestion("Create migration guide for existing projects");
        }

        Ok(result)
    }

    /// Validate multiple proposals
    pub fn validate_batch(
        proposals: &[RuleImprovementProposal],
    ) -> LearningResult<Vec<RuleValidationResult>> {
        proposals
            .iter()
            .map(Self::validate)
            .collect::<LearningResult<Vec<_>>>()
    }
}

/// Rule learner for generating and managing rule improvements
pub struct RuleLearner;

impl RuleLearner {
    /// Learn rules from patterns
    pub fn learn_rules(
        patterns: &[Pattern],
        existing_rules: &[String],
        project_count: usize,
    ) -> LearningResult<Vec<RuleImprovementProposal>> {
        // Detect improvement opportunities
        let improvements =
            RuleImprovementDetector::detect_improvements(patterns, existing_rules)?;

        let mut proposals = Vec::new();

        for (improvement_type, target_rule, _confidence) in improvements {
            // Find patterns supporting this improvement
            let supporting_patterns: Vec<Pattern> = patterns
                .iter()
                .filter(|p| {
                    let matches = match improvement_type {
                        RuleImprovementType::NamingConvention => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Naming
                        }
                        RuleImprovementType::FolderStructure => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Architectural
                        }
                        RuleImprovementType::FileOrganization => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Architectural
                        }
                        RuleImprovementType::ErrorHandling => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Code
                        }
                        RuleImprovementType::Logging => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Code
                        }
                        RuleImprovementType::Testing => {
                            p.pattern_type == super::pattern_analyzer::PatternType::Code
                        }
                        _ => false,
                    };
                    matches && p.confidence >= 0.7
                })
                .cloned()
                .collect();

            if supporting_patterns.is_empty() {
                continue;
            }

            // Collect affected projects
            let mut affected_projects = std::collections::HashSet::new();
            for pattern in &supporting_patterns {
                affected_projects.extend(pattern.projects.iter().cloned());
            }

            let affected_projects: Vec<String> = affected_projects.into_iter().collect();

            // Generate proposal
            let proposal = RuleProposalGenerator::generate_proposal(
                improvement_type,
                &target_rule,
                &supporting_patterns,
                affected_projects,
                project_count,
            )?;

            proposals.push(proposal);
        }

        Ok(proposals)
    }

    /// Filter proposals by confidence threshold
    pub fn filter_by_confidence(
        proposals: &[RuleImprovementProposal],
        threshold: f64,
    ) -> Vec<RuleImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.confidence >= threshold)
            .cloned()
            .collect()
    }

    /// Filter proposals by risk level
    pub fn filter_by_risk(
        proposals: &[RuleImprovementProposal],
        max_risk: RuleRiskLevel,
    ) -> Vec<RuleImprovementProposal> {
        proposals
            .iter()
            .filter(|p| p.impact.risk <= max_risk)
            .cloned()
            .collect()
    }

    /// Sort proposals by impact score
    pub fn sort_by_impact(proposals: &mut [RuleImprovementProposal]) {
        proposals.sort_by(|a, b| {
            b.impact
                .overall_score()
                .partial_cmp(&a.impact.overall_score())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}
