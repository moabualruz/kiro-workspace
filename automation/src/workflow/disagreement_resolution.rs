//! Disagreement Resolution System
//!
//! Handles detection, resolution, and logging of disagreements between AI and Automation components.
//! Implements authority model and human approval escalation.

use crate::workflow::{message_protocol::ProtocolMessage, WorkflowPhase};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Type of disagreement between AI and Automation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum DisagreementType {
    /// Disagreement about workspace rules
    WorkspaceRuleViolation,

    /// Disagreement about steering rules interpretation
    SteeringRuleInterpretation,

    /// Disagreement about domain logic
    DomainLogic,

    /// Disagreement about technical implementation
    TechnicalImplementation,

    /// Disagreement about assumptions
    AssumptionMismatch,

    /// Disagreement about recommendations
    RecommendationConflict,

    /// Disagreement about validation results
    ValidationConflict,

    /// Unknown disagreement type
    Unknown,
}

impl std::fmt::Display for DisagreementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DisagreementType::WorkspaceRuleViolation => write!(f, "WorkspaceRuleViolation"),
            DisagreementType::SteeringRuleInterpretation => write!(f, "SteeringRuleInterpretation"),
            DisagreementType::DomainLogic => write!(f, "DomainLogic"),
            DisagreementType::TechnicalImplementation => write!(f, "TechnicalImplementation"),
            DisagreementType::AssumptionMismatch => write!(f, "AssumptionMismatch"),
            DisagreementType::RecommendationConflict => write!(f, "RecommendationConflict"),
            DisagreementType::ValidationConflict => write!(f, "ValidationConflict"),
            DisagreementType::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Authority model for resolving disagreements
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Authority {
    /// Automation wins (deterministic execution)
    Automation = 3,

    /// AI wins (semantic understanding)
    AI = 2,

    /// Human approval required
    Human = 1,

    /// Unresolvable
    Unresolvable = 0,
}

impl std::fmt::Display for Authority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Authority::Automation => write!(f, "Automation"),
            Authority::AI => write!(f, "AI"),
            Authority::Human => write!(f, "Human"),
            Authority::Unresolvable => write!(f, "Unresolvable"),
        }
    }
}

/// Disagreement detected between AI and Automation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Disagreement {
    /// Unique disagreement identifier
    pub id: String,

    /// Type of disagreement
    pub disagreement_type: DisagreementType,

    /// Workflow phase where disagreement occurred
    pub phase: WorkflowPhase,

    /// Description of the disagreement
    pub description: String,

    /// AI position/recommendation
    pub ai_position: String,

    /// Automation position/constraint
    pub automation_position: String,

    /// Authority that applies to this disagreement
    pub authority: Authority,

    /// Whether disagreement is resolvable by authority model
    pub resolvable: bool,

    /// Resolution (if resolvable)
    pub resolution: Option<String>,

    /// Whether human approval is required
    pub requires_human_approval: bool,

    /// Timestamp when disagreement was detected
    pub detected_at: DateTime<Utc>,

    /// Timestamp when disagreement was resolved
    pub resolved_at: Option<DateTime<Utc>>,

    /// Additional context
    pub context: HashMap<String, String>,
}

impl Disagreement {
    /// Create new disagreement
    pub fn new(
        disagreement_type: DisagreementType,
        phase: WorkflowPhase,
        description: String,
        ai_position: String,
        automation_position: String,
    ) -> Self {
        Disagreement {
            id: Uuid::new_v4().to_string(),
            disagreement_type,
            phase,
            description,
            ai_position,
            automation_position,
            authority: Authority::Unresolvable,
            resolvable: false,
            resolution: None,
            requires_human_approval: false,
            detected_at: Utc::now(),
            resolved_at: None,
            context: HashMap::new(),
        }
    }

    /// Set authority for this disagreement
    pub fn with_authority(mut self, authority: Authority) -> Self {
        self.authority = authority;
        self.resolvable = authority != Authority::Unresolvable;
        self
    }

    /// Mark as requiring human approval
    pub fn with_human_approval_required(mut self) -> Self {
        self.requires_human_approval = true;
        self
    }

    /// Add context information
    pub fn with_context(mut self, key: String, value: String) -> Self {
        self.context.insert(key, value);
        self
    }

    /// Resolve disagreement
    pub fn resolve(&mut self, resolution: String) {
        self.resolution = Some(resolution);
        self.resolved_at = Some(Utc::now());
    }

    /// Check if disagreement is resolved
    pub fn is_resolved(&self) -> bool {
        self.resolved_at.is_some()
    }
}

/// Disagreement detector
pub struct DisagreementDetector;

impl DisagreementDetector {
    /// Detect disagreements in protocol message
    pub fn detect(message: &ProtocolMessage) -> Vec<Disagreement> {
        let mut disagreements = Vec::new();

        // Check AI payload for conflicts
        if let Some(ai_payload) = &message.ai_payload {
            // Check confidence threshold
            if let Some(confidence) = ai_payload.confidence {
                if confidence < 0.7 {
                    disagreements.push(Disagreement::new(
                        DisagreementType::AssumptionMismatch,
                        message.phase,
                        "AI confidence below threshold".to_string(),
                        format!("Confidence: {}", confidence),
                        "Confidence threshold: 0.7".to_string(),
                    ));
                }
            }

            // Check for validation errors
            if let Some(errors) = &ai_payload.validation_errors {
                if !errors.is_empty() {
                    disagreements.push(Disagreement::new(
                        DisagreementType::ValidationConflict,
                        message.phase,
                        "AI validation errors detected".to_string(),
                        format!("Errors: {:?}", errors),
                        "Automation expects no validation errors".to_string(),
                    ));
                }
            }
        }

        // Check constraints for conflicts
        if let Some(constraints) = &message.constraints {
            if let Some(workspace_rules) = &constraints.workspace_rules {
                if !workspace_rules.is_empty() {
                    // Validate AI recommendations against workspace rules
                    if let Some(ai_payload) = &message.ai_payload {
                        if let Some(recommendations) = &ai_payload.recommendations {
                            for recommendation in recommendations {
                                // Check if recommendation violates any workspace rule
                                for rule in workspace_rules {
                                    if Self::violates_rule(recommendation, rule) {
                                        disagreements.push(Disagreement::new(
                                            DisagreementType::WorkspaceRuleViolation,
                                            message.phase,
                                            format!(
                                                "Recommendation violates workspace rule: {}",
                                                rule
                                            ),
                                            recommendation.clone(),
                                            format!("Rule: {}", rule),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        disagreements
    }

    /// Check if recommendation violates rule
    fn violates_rule(recommendation: &str, rule: &str) -> bool {
        // Simple heuristic: check for keywords that indicate violation
        let violation_keywords = ["implicit", "hidden", "bypass", "override", "ignore"];
        let rule_keywords = [
            "isolation",
            "explicit",
            "approval",
            "governance",
            "isolated",
            "dependencies",
        ];

        let has_violation_keyword = violation_keywords
            .iter()
            .any(|kw| recommendation.to_lowercase().contains(kw));
        let has_rule_keyword = rule_keywords
            .iter()
            .any(|kw| rule.to_lowercase().contains(kw));

        has_violation_keyword && has_rule_keyword
    }
}

/// Disagreement resolver
pub struct DisagreementResolver;

impl DisagreementResolver {
    /// Resolve disagreement using authority model
    pub fn resolve(disagreement: &mut Disagreement) -> bool {
        // Determine authority based on disagreement type
        let authority = match disagreement.disagreement_type {
            DisagreementType::WorkspaceRuleViolation => Authority::Automation,
            DisagreementType::SteeringRuleInterpretation => Authority::AI,
            DisagreementType::DomainLogic => Authority::AI,
            DisagreementType::TechnicalImplementation => Authority::Automation,
            DisagreementType::AssumptionMismatch => Authority::Human,
            DisagreementType::RecommendationConflict => Authority::Human,
            DisagreementType::ValidationConflict => Authority::Automation,
            DisagreementType::Unknown => Authority::Unresolvable,
        };

        disagreement.authority = authority;

        // If human approval is required, mark as unresolvable by automation
        if authority == Authority::Human || authority == Authority::Unresolvable {
            disagreement.requires_human_approval = true;
            disagreement.resolvable = false;
            return false;
        }

        // Generate resolution based on authority
        let resolution = match authority {
            Authority::Automation => {
                format!("Automation wins: {}", disagreement.automation_position)
            }
            Authority::AI => {
                format!("AI wins: {}", disagreement.ai_position)
            }
            Authority::Human => {
                // Should not reach here
                "Requires human approval".to_string()
            }
            Authority::Unresolvable => {
                // Should not reach here
                "Unresolvable".to_string()
            }
        };

        disagreement.resolve(resolution);
        disagreement.resolvable = true;

        true
    }
}

/// Disagreement approval request for unresolvable disagreements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisagreementApprovalRequest {
    /// Unique approval request identifier
    pub id: String,

    /// Associated disagreement
    pub disagreement_id: String,

    /// Description of what needs approval
    pub description: String,

    /// Option A (AI position)
    pub option_a: String,

    /// Option B (Automation position)
    pub option_b: String,

    /// Recommended option
    pub recommendation: String,

    /// Required approver roles
    pub required_approvers: Vec<String>,

    /// Approvals received
    pub approvals: HashMap<String, DisagreementApprovalDecision>,

    /// Whether all required approvals are obtained
    pub all_approved: bool,

    /// Timestamp when request was created
    pub created_at: DateTime<Utc>,

    /// Timestamp when request was resolved
    pub resolved_at: Option<DateTime<Utc>>,

    /// Timeout for approval (in seconds)
    pub timeout_seconds: u64,
}

impl DisagreementApprovalRequest {
    /// Create new approval request
    pub fn new(
        disagreement_id: String,
        description: String,
        option_a: String,
        option_b: String,
        recommendation: String,
        required_approvers: Vec<String>,
    ) -> Self {
        DisagreementApprovalRequest {
            id: Uuid::new_v4().to_string(),
            disagreement_id,
            description,
            option_a,
            option_b,
            recommendation,
            required_approvers,
            approvals: HashMap::new(),
            all_approved: false,
            created_at: Utc::now(),
            resolved_at: None,
            timeout_seconds: 86400, // 24 hours default
        }
    }

    /// Set timeout
    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = seconds;
        self
    }

    /// Record an approval
    pub fn approve(&mut self, approver: String, comment: Option<String>) -> bool {
        if !self.required_approvers.contains(&approver) {
            return false;
        }

        self.approvals.insert(
            approver.clone(),
            DisagreementApprovalDecision {
                approver,
                approved: true,
                comment,
                timestamp: Utc::now(),
            },
        );

        // Check if all required approvals are obtained
        self.all_approved = self.required_approvers.iter().all(|approver| {
            self.approvals
                .get(approver)
                .map(|decision| decision.approved)
                .unwrap_or(false)
        });

        if self.all_approved {
            self.resolved_at = Some(Utc::now());
        }

        true
    }

    /// Record a rejection
    pub fn reject(&mut self, rejector: String, reason: String) -> bool {
        if !self.required_approvers.contains(&rejector) {
            return false;
        }

        self.approvals.insert(
            rejector.clone(),
            DisagreementApprovalDecision {
                approver: rejector,
                approved: false,
                comment: Some(reason),
                timestamp: Utc::now(),
            },
        );

        self.all_approved = false;
        self.resolved_at = Some(Utc::now());

        true
    }

    /// Check if request is resolved
    pub fn is_resolved(&self) -> bool {
        self.resolved_at.is_some()
    }

    /// Check if request is expired
    pub fn is_expired(&self) -> bool {
        let elapsed = Utc::now()
            .signed_duration_since(self.created_at)
            .num_seconds() as u64;
        elapsed > self.timeout_seconds
    }

    /// Get pending approvers
    pub fn pending_approvers(&self) -> Vec<String> {
        self.required_approvers
            .iter()
            .filter(|approver| !self.approvals.contains_key(*approver))
            .cloned()
            .collect()
    }
}

/// Disagreement approval decision record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisagreementApprovalDecision {
    /// Who approved/rejected
    pub approver: String,

    /// Whether approved (true) or rejected (false)
    pub approved: bool,

    /// Optional comment
    pub comment: Option<String>,

    /// Timestamp of decision
    pub timestamp: DateTime<Utc>,
}

/// Disagreement logger for audit trail
pub struct DisagreementLogger;

impl DisagreementLogger {
    /// Log disagreement to audit trail
    pub fn log(disagreement: &Disagreement) -> String {
        format!(
            "[{}] Disagreement: {} | Type: {} | Phase: {} | Authority: {} | Resolvable: {} | Description: {}",
            disagreement.detected_at.to_rfc3339(),
            disagreement.id,
            disagreement.disagreement_type,
            disagreement.phase,
            disagreement.authority,
            disagreement.resolvable,
            disagreement.description
        )
    }

    /// Log approval request to audit trail
    pub fn log_approval_request(request: &DisagreementApprovalRequest) -> String {
        format!(
            "[{}] Approval Request: {} | Disagreement: {} | Required Approvers: {} | Description: {}",
            request.created_at.to_rfc3339(),
            request.id,
            request.disagreement_id,
            request.required_approvers.join(", "),
            request.description
        )
    }

    /// Log approval decision to audit trail
    pub fn log_approval_decision(
        request_id: &str,
        decision: &DisagreementApprovalDecision,
    ) -> String {
        let decision_str = if decision.approved {
            "APPROVED"
        } else {
            "REJECTED"
        };
        let comment_str = decision
            .comment
            .as_ref()
            .map(|c| format!(" | Comment: {}", c))
            .unwrap_or_default();
        format!(
            "[{}] Approval Decision: {} | Request: {} | Approver: {} | Decision: {}{}",
            decision.timestamp.to_rfc3339(),
            Uuid::new_v4(),
            request_id,
            decision.approver,
            decision_str,
            comment_str
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disagreement_creation() {
        let disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        assert_eq!(
            disagreement.disagreement_type,
            DisagreementType::WorkspaceRuleViolation
        );
        assert!(!disagreement.is_resolved());
    }

    #[test]
    fn test_disagreement_resolution() {
        let mut disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        disagreement.resolve("Resolved".to_string());

        assert!(disagreement.is_resolved());
        assert_eq!(disagreement.resolution, Some("Resolved".to_string()));
    }

    #[test]
    fn test_disagreement_resolver() {
        let mut disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        let resolved = DisagreementResolver::resolve(&mut disagreement);

        assert!(resolved);
        assert_eq!(disagreement.authority, Authority::Automation);
        assert!(disagreement.is_resolved());
    }

    #[test]
    fn test_approval_request_creation() {
        let request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        assert!(!request.all_approved);
        assert_eq!(request.pending_approvers().len(), 1);
    }

    #[test]
    fn test_approval_request_approval() {
        let mut request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        request.approve("developer@example.com".to_string(), None);

        assert!(request.all_approved);
        assert!(request.is_resolved());
    }

    #[test]
    fn test_approval_request_rejection() {
        let mut request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        request.reject(
            "developer@example.com".to_string(),
            "Not approved".to_string(),
        );

        assert!(!request.all_approved);
        assert!(request.is_resolved());
    }

    #[test]
    fn test_disagreement_logger() {
        let disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        let log = DisagreementLogger::log(&disagreement);
        assert!(log.contains("Disagreement"));
        assert!(log.contains("WorkspaceRuleViolation"));
    }

    #[test]
    fn test_authority_ordering() {
        assert!(Authority::Automation > Authority::AI);
        assert!(Authority::AI > Authority::Human);
        assert!(Authority::Human > Authority::Unresolvable);
    }
}
