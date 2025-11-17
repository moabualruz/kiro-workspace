//! Evolution Result Documenter
//!
//! This module documents the results of workspace evolution cycles,
//! including patterns discovered, improvements proposed, approvals, and applied changes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Complete evolution cycle documentation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionCycleDocumentation {
    /// Unique cycle ID
    pub cycle_id: String,

    /// When the cycle started
    pub started_at: DateTime<Utc>,

    /// When the cycle completed
    pub completed_at: DateTime<Utc>,

    /// User who initiated the cycle
    pub initiated_by: String,

    /// Patterns discovered during analysis
    pub patterns_discovered: Vec<DiscoveredPatternRecord>,

    /// Improvements proposed
    pub improvements_proposed: Vec<ProposedImprovementRecord>,

    /// Approvals and decisions
    pub approvals: Vec<ApprovalRecord>,

    /// Applied changes
    pub applied_changes: Vec<AppliedChangeRecord>,

    /// Evolution summary
    pub summary: EvolutionSummary,

    /// Rollback information
    pub rollback_info: Option<RollbackInfo>,
}

/// Record of a discovered pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredPatternRecord {
    /// Pattern ID
    pub pattern_id: String,

    /// Pattern name
    pub name: String,

    /// Pattern type
    pub pattern_type: String,

    /// Frequency of pattern (0.0 to 1.0)
    pub frequency: f64,

    /// Projects where pattern was found
    pub projects: Vec<String>,

    /// Example of the pattern
    pub example: String,

    /// Confidence in the pattern (0.0 to 1.0)
    pub confidence: f64,

    /// When the pattern was discovered
    pub discovered_at: DateTime<Utc>,

    /// Rationale for why this pattern is significant
    pub rationale: String,
}

/// Record of a proposed improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposedImprovementRecord {
    /// Improvement ID
    pub improvement_id: String,

    /// Related pattern ID
    pub pattern_id: String,

    /// Type of improvement
    pub improvement_type: String,

    /// Target (template, boilerplate, or rule name)
    pub target: String,

    /// Description of the change
    pub change_description: String,

    /// Estimated impact (0.0 to 1.0)
    pub estimated_impact: f64,

    /// Risk level
    pub risk_level: String,

    /// When the improvement was proposed
    pub proposed_at: DateTime<Utc>,

    /// Rationale for the improvement
    pub rationale: String,

    /// Affected projects
    pub affected_projects: Vec<String>,
}

/// Record of an approval decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    /// Approval ID
    pub approval_id: String,

    /// Related improvement ID
    pub improvement_id: String,

    /// Approver role
    pub approver_role: String,

    /// Approver name
    pub approver_name: String,

    /// Decision (Approved, Rejected, Deferred)
    pub decision: String,

    /// When the decision was made
    pub decided_at: DateTime<Utc>,

    /// Rationale for the decision
    pub rationale: String,

    /// Comments from approver
    pub comments: Option<String>,
}

/// Record of an applied change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedChangeRecord {
    /// Change ID
    pub change_id: String,

    /// Related improvement ID
    pub improvement_id: String,

    /// Type of change
    pub change_type: String,

    /// Target that was changed
    pub target: String,

    /// Description of what was changed
    pub change_description: String,

    /// When the change was applied
    pub applied_at: DateTime<Utc>,

    /// Validation result
    pub validation_result: String,

    /// Whether the change was successful
    pub success: bool,

    /// Error message if change failed
    pub error: Option<String>,

    /// Rollback snapshot ID (if available)
    pub rollback_snapshot_id: Option<String>,
}

/// Summary of an evolution cycle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionSummary {
    /// Total duration in seconds
    pub duration_seconds: u64,

    /// Number of projects analyzed
    pub projects_analyzed: usize,

    /// Number of projects skipped
    pub projects_skipped: usize,

    /// Total patterns discovered
    pub total_patterns_discovered: usize,

    /// Patterns by type
    pub patterns_by_type: HashMap<String, usize>,

    /// Total improvements proposed
    pub total_improvements_proposed: usize,

    /// Improvements by type
    pub improvements_by_type: HashMap<String, usize>,

    /// Total approvals
    pub total_approvals: usize,

    /// Approvals by decision
    pub approvals_by_decision: HashMap<String, usize>,

    /// Total changes applied
    pub total_changes_applied: usize,

    /// Changes by type
    pub changes_by_type: HashMap<String, usize>,

    /// Success rate of applied changes
    pub change_success_rate: f64,

    /// Overall cycle status
    pub status: String,

    /// Key insights
    pub insights: Vec<String>,

    /// Recommendations for next cycle
    pub recommendations: Vec<String>,
}

/// Rollback information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackInfo {
    /// Snapshot ID for rollback
    pub snapshot_id: String,

    /// When the snapshot was created
    pub snapshot_created_at: DateTime<Utc>,

    /// Whether rollback was performed
    pub rollback_performed: bool,

    /// When rollback was performed (if applicable)
    pub rollback_performed_at: Option<DateTime<Utc>>,

    /// User who performed rollback
    pub rolled_back_by: Option<String>,

    /// Reason for rollback
    pub rollback_reason: Option<String>,
}

/// Evolution result documenter
pub struct EvolutionResultDocumenter;

impl EvolutionResultDocumenter {
    /// Create a new evolution cycle documentation
    pub fn create_cycle_documentation(
        cycle_id: String,
        initiated_by: String,
    ) -> EvolutionCycleDocumentation {
        EvolutionCycleDocumentation {
            cycle_id,
            started_at: Utc::now(),
            completed_at: Utc::now(),
            initiated_by,
            patterns_discovered: Vec::new(),
            improvements_proposed: Vec::new(),
            approvals: Vec::new(),
            applied_changes: Vec::new(),
            summary: EvolutionSummary {
                duration_seconds: 0,
                projects_analyzed: 0,
                projects_skipped: 0,
                total_patterns_discovered: 0,
                patterns_by_type: HashMap::new(),
                total_improvements_proposed: 0,
                improvements_by_type: HashMap::new(),
                total_approvals: 0,
                approvals_by_decision: HashMap::new(),
                total_changes_applied: 0,
                changes_by_type: HashMap::new(),
                change_success_rate: 0.0,
                status: "InProgress".to_string(),
                insights: Vec::new(),
                recommendations: Vec::new(),
            },
            rollback_info: None,
        }
    }

    /// Add a discovered pattern to documentation
    pub fn add_discovered_pattern(
        doc: &mut EvolutionCycleDocumentation,
        pattern: DiscoveredPatternRecord,
    ) {
        doc.patterns_discovered.push(pattern);
        doc.summary.total_patterns_discovered += 1;
    }

    /// Add a proposed improvement to documentation
    pub fn add_proposed_improvement(
        doc: &mut EvolutionCycleDocumentation,
        improvement: ProposedImprovementRecord,
    ) {
        doc.improvements_proposed.push(improvement);
        doc.summary.total_improvements_proposed += 1;
    }

    /// Add an approval record to documentation
    pub fn add_approval(doc: &mut EvolutionCycleDocumentation, approval: ApprovalRecord) {
        doc.approvals.push(approval);
        doc.summary.total_approvals += 1;
    }

    /// Add an applied change to documentation
    pub fn add_applied_change(
        doc: &mut EvolutionCycleDocumentation,
        change: AppliedChangeRecord,
    ) {
        if change.success {
            doc.summary.total_changes_applied += 1;
        }
        doc.applied_changes.push(change);
    }

    /// Finalize documentation and generate summary
    pub fn finalize_documentation(
        doc: &mut EvolutionCycleDocumentation,
        status: String,
    ) {
        doc.completed_at = Utc::now();
        doc.summary.status = status;

        // Calculate duration
        let duration = doc.completed_at.signed_duration_since(doc.started_at);
        doc.summary.duration_seconds = duration.num_seconds() as u64;

        // Calculate pattern statistics
        for pattern in &doc.patterns_discovered {
            *doc.summary
                .patterns_by_type
                .entry(pattern.pattern_type.clone())
                .or_insert(0) += 1;
        }

        // Calculate improvement statistics
        for improvement in &doc.improvements_proposed {
            *doc.summary
                .improvements_by_type
                .entry(improvement.improvement_type.clone())
                .or_insert(0) += 1;
        }

        // Calculate approval statistics
        for approval in &doc.approvals {
            *doc.summary
                .approvals_by_decision
                .entry(approval.decision.clone())
                .or_insert(0) += 1;
        }

        // Calculate change statistics
        for change in &doc.applied_changes {
            *doc.summary
                .changes_by_type
                .entry(change.change_type.clone())
                .or_insert(0) += 1;
        }

        // Calculate success rate
        if !doc.applied_changes.is_empty() {
            let successful = doc.applied_changes.iter().filter(|c| c.success).count();
            doc.summary.change_success_rate =
                (successful as f64 / doc.applied_changes.len() as f64) * 100.0;
        }

        // Generate insights
        Self::generate_insights(doc);

        // Generate recommendations
        Self::generate_recommendations(doc);
    }

    /// Generate insights from the evolution cycle
    fn generate_insights(doc: &mut EvolutionCycleDocumentation) {
        let mut insights = Vec::new();

        // Insight about pattern discovery
        if doc.summary.total_patterns_discovered > 0 {
            insights.push(format!(
                "Discovered {} patterns across {} projects",
                doc.summary.total_patterns_discovered, doc.summary.projects_analyzed
            ));
        }

        // Insight about improvement proposals
        if doc.summary.total_improvements_proposed > 0 {
            insights.push(format!(
                "Proposed {} improvements based on discovered patterns",
                doc.summary.total_improvements_proposed
            ));
        }

        // Insight about approval rate
        if doc.summary.total_approvals > 0 {
            let approved = doc
                .summary
                .approvals_by_decision
                .get("Approved")
                .copied()
                .unwrap_or(0);
            let approval_rate = (approved as f64 / doc.summary.total_approvals as f64) * 100.0;
            insights.push(format!("Approval rate: {:.1}%", approval_rate));
        }

        // Insight about change success
        if doc.summary.total_changes_applied > 0 {
            insights.push(format!(
                "Applied {} changes with {:.1}% success rate",
                doc.summary.total_changes_applied, doc.summary.change_success_rate
            ));
        }

        // Insight about most common pattern type
        if let Some((pattern_type, count)) = doc
            .summary
            .patterns_by_type
            .iter()
            .max_by_key(|(_, count)| *count)
        {
            insights.push(format!(
                "Most common pattern type: {} ({} occurrences)",
                pattern_type, count
            ));
        }

        doc.summary.insights = insights;
    }

    /// Generate recommendations for next cycle
    fn generate_recommendations(doc: &mut EvolutionCycleDocumentation) {
        let mut recommendations = Vec::new();

        // Recommendation about rejected improvements
        let rejected = doc
            .summary
            .approvals_by_decision
            .get("Rejected")
            .copied()
            .unwrap_or(0);
        if rejected > 0 {
            recommendations.push(format!(
                "Review {} rejected improvements to understand concerns",
                rejected
            ));
        }

        // Recommendation about failed changes
        let failed = doc
            .applied_changes
            .iter()
            .filter(|c| !c.success)
            .count();
        if failed > 0 {
            recommendations.push(format!(
                "Investigate {} failed changes and improve validation",
                failed
            ));
        }

        // Recommendation about high-impact patterns
        let high_impact = doc
            .improvements_proposed
            .iter()
            .filter(|i| i.estimated_impact >= 0.8)
            .count();
        if high_impact > 0 {
            recommendations.push(format!(
                "Prioritize {} high-impact improvements in next cycle",
                high_impact
            ));
        }

        // Recommendation about skipped projects
        if doc.summary.projects_skipped > 0 {
            recommendations.push(format!(
                "Review {} skipped projects to understand eligibility issues",
                doc.summary.projects_skipped
            ));
        }

        doc.summary.recommendations = recommendations;
    }

    /// Create a rollback snapshot
    pub fn create_rollback_snapshot(
        snapshot_id: String,
    ) -> RollbackInfo {
        RollbackInfo {
            snapshot_id,
            snapshot_created_at: Utc::now(),
            rollback_performed: false,
            rollback_performed_at: None,
            rolled_back_by: None,
            rollback_reason: None,
        }
    }

    /// Mark rollback as performed
    pub fn mark_rollback_performed(
        rollback_info: &mut RollbackInfo,
        rolled_back_by: String,
        reason: String,
    ) {
        rollback_info.rollback_performed = true;
        rollback_info.rollback_performed_at = Some(Utc::now());
        rollback_info.rolled_back_by = Some(rolled_back_by);
        rollback_info.rollback_reason = Some(reason);
    }

    /// Generate documentation summary as string
    pub fn generate_summary_string(doc: &EvolutionCycleDocumentation) -> String {
        let mut summary = String::new();

        summary.push_str(&format!("Evolution Cycle: {}\n", doc.cycle_id));
        summary.push_str(&format!("Initiated by: {}\n", doc.initiated_by));
        summary.push_str(&format!(
            "Duration: {} seconds\n",
            doc.summary.duration_seconds
        ));
        summary.push_str(&format!(
            "Projects analyzed: {}\n",
            doc.summary.projects_analyzed
        ));
        summary.push_str(&format!(
            "Patterns discovered: {}\n",
            doc.summary.total_patterns_discovered
        ));
        summary.push_str(&format!(
            "Improvements proposed: {}\n",
            doc.summary.total_improvements_proposed
        ));
        summary.push_str(&format!(
            "Changes applied: {}\n",
            doc.summary.total_changes_applied
        ));
        summary.push_str(&format!(
            "Success rate: {:.1}%\n",
            doc.summary.change_success_rate
        ));
        summary.push_str(&format!("Status: {}\n", doc.summary.status));

        if !doc.summary.insights.is_empty() {
            summary.push_str("\nInsights:\n");
            for insight in &doc.summary.insights {
                summary.push_str(&format!("  - {}\n", insight));
            }
        }

        if !doc.summary.recommendations.is_empty() {
            summary.push_str("\nRecommendations:\n");
            for recommendation in &doc.summary.recommendations {
                summary.push_str(&format!("  - {}\n", recommendation));
            }
        }

        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_cycle_documentation() {
        let doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        assert_eq!(doc.cycle_id, "cycle-1");
        assert_eq!(doc.initiated_by, "admin");
        assert_eq!(doc.patterns_discovered.len(), 0);
        assert_eq!(doc.improvements_proposed.len(), 0);
    }

    #[test]
    fn test_add_discovered_pattern() {
        let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        let pattern = DiscoveredPatternRecord {
            pattern_id: "pattern-1".to_string(),
            name: "naming-convention".to_string(),
            pattern_type: "naming".to_string(),
            frequency: 0.85,
            projects: vec!["project-1".to_string()],
            example: "camelCase".to_string(),
            confidence: 0.9,
            discovered_at: Utc::now(),
            rationale: "Found in 85% of projects".to_string(),
        };

        EvolutionResultDocumenter::add_discovered_pattern(&mut doc, pattern);
        assert_eq!(doc.patterns_discovered.len(), 1);
        assert_eq!(doc.summary.total_patterns_discovered, 1);
    }

    #[test]
    fn test_finalize_documentation() {
        let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        doc.summary.projects_analyzed = 5;
        doc.summary.total_patterns_discovered = 10;

        EvolutionResultDocumenter::finalize_documentation(&mut doc, "Completed".to_string());

        assert_eq!(doc.summary.status, "Completed");
        assert!(doc.summary.duration_seconds >= 0);
    }

    #[test]
    fn test_generate_summary_string() {
        let doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        let summary = EvolutionResultDocumenter::generate_summary_string(&doc);
        assert!(summary.contains("cycle-1"));
        assert!(summary.contains("admin"));
    }

    #[test]
    fn test_create_rollback_snapshot() {
        let rollback = EvolutionResultDocumenter::create_rollback_snapshot("snapshot-1".to_string());

        assert_eq!(rollback.snapshot_id, "snapshot-1");
        assert!(!rollback.rollback_performed);
        assert!(rollback.rollback_performed_at.is_none());
    }

    #[test]
    fn test_mark_rollback_performed() {
        let mut rollback =
            EvolutionResultDocumenter::create_rollback_snapshot("snapshot-1".to_string());

        EvolutionResultDocumenter::mark_rollback_performed(
            &mut rollback,
            "admin".to_string(),
            "Issues detected".to_string(),
        );

        assert!(rollback.rollback_performed);
        assert_eq!(rollback.rolled_back_by, Some("admin".to_string()));
        assert_eq!(rollback.rollback_reason, Some("Issues detected".to_string()));
    }
}
