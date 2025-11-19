//! Learning approval manager for handling learning proposal approvals
//!
//! This module provides approval workflow management for learning proposals
//! (templates, boilerplates, and rules). It handles approval request creation,
//! decision processing, and learning result application with full audit trail support.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::error::LearningResult;

/// Approval role enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ApprovalRole {
    /// Administrator - full workspace control
    Administrator,
    /// Architect - design and consistency decisions
    Architect,
    /// Developer - implementation decisions
    Developer,
    /// Compliance Officer - compliance and security decisions
    ComplianceOfficer,
}

impl std::fmt::Display for ApprovalRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalRole::Administrator => write!(f, "administrator"),
            ApprovalRole::Architect => write!(f, "architect"),
            ApprovalRole::Developer => write!(f, "developer"),
            ApprovalRole::ComplianceOfficer => write!(f, "compliance_officer"),
        }
    }
}

/// Approval decision enumeration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalDecision {
    /// Approve the proposal
    Approve,
    /// Reject the proposal
    Reject,
    /// Request changes before approval
    RequestChanges,
    /// Defer decision to later
    Defer,
}

impl std::fmt::Display for ApprovalDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalDecision::Approve => write!(f, "approve"),
            ApprovalDecision::Reject => write!(f, "reject"),
            ApprovalDecision::RequestChanges => write!(f, "request_changes"),
            ApprovalDecision::Defer => write!(f, "defer"),
        }
    }
}

/// Learning approval status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LearningApprovalStatus {
    /// Pending approval
    Pending,
    /// Approved by required roles
    Approved,
    /// Rejected by approver
    Rejected,
    /// Changes requested
    ChangesRequested,
    /// Deferred for later review
    Deferred,
    /// Applied to workspace
    Applied,
    /// Rolled back due to issues
    RolledBack,
}

impl std::fmt::Display for LearningApprovalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LearningApprovalStatus::Pending => write!(f, "pending"),
            LearningApprovalStatus::Approved => write!(f, "approved"),
            LearningApprovalStatus::Rejected => write!(f, "rejected"),
            LearningApprovalStatus::ChangesRequested => write!(f, "changes_requested"),
            LearningApprovalStatus::Deferred => write!(f, "deferred"),
            LearningApprovalStatus::Applied => write!(f, "applied"),
            LearningApprovalStatus::RolledBack => write!(f, "rolled_back"),
        }
    }
}

/// Proposal type enumeration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProposalType {
    /// Template improvement proposal
    Template(String),
    /// Boilerplate improvement proposal
    Boilerplate(String),
    /// Rule improvement proposal
    Rule(String),
}

impl std::fmt::Display for ProposalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProposalType::Template(id) => write!(f, "template:{}", id),
            ProposalType::Boilerplate(id) => write!(f, "boilerplate:{}", id),
            ProposalType::Rule(id) => write!(f, "rule:{}", id),
        }
    }
}

/// Approval decision record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalDecisionRecord {
    /// Unique decision ID
    pub decision_id: String,
    /// Role of the approver
    pub approver_role: ApprovalRole,
    /// Name/ID of the approver
    pub approver_name: String,
    /// Decision made
    pub decision: ApprovalDecision,
    /// Rationale for the decision
    pub rationale: String,
    /// Optional comments
    pub comments: Option<String>,
    /// Timestamp of the decision
    pub timestamp: String,
}

impl ApprovalDecisionRecord {
    /// Create a new approval decision record
    pub fn new(
        decision_id: String,
        approver_role: ApprovalRole,
        approver_name: String,
        decision: ApprovalDecision,
        rationale: String,
        comments: Option<String>,
        timestamp: String,
    ) -> Self {
        ApprovalDecisionRecord {
            decision_id,
            approver_role,
            approver_name,
            decision,
            rationale,
            comments,
            timestamp,
        }
    }
}

/// Learning approval request for a learning proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningApprovalRequest {
    /// Unique request ID
    pub request_id: String,
    /// Proposal type and ID
    pub proposal_type: ProposalType,
    /// Summary of the proposal
    pub summary: String,
    /// Detailed description
    pub description: String,
    /// Impact score (0.0 to 1.0)
    pub impact_score: f64,
    /// Risk level (0.0 to 1.0)
    pub risk_level: f64,
    /// Required approval roles
    pub required_approvers: Vec<ApprovalRole>,
    /// Current approval status
    pub status: LearningApprovalStatus,
    /// Approval decisions made
    pub decisions: Vec<ApprovalDecisionRecord>,
    /// Timestamp when request was created
    pub created_at: String,
    /// Timestamp when request was last updated
    pub updated_at: String,
    /// Optional deadline for approval
    pub approval_deadline: Option<String>,
}

impl LearningApprovalRequest {
    /// Create a new approval request
    pub fn new(
        request_id: String,
        proposal_type: ProposalType,
        summary: String,
        description: String,
        impact_score: f64,
        risk_level: f64,
        required_approvers: Vec<ApprovalRole>,
        created_at: String,
        approval_deadline: Option<String>,
    ) -> Self {
        LearningApprovalRequest {
            request_id,
            proposal_type,
            summary,
            description,
            impact_score: impact_score.clamp(0.0, 1.0),
            risk_level: risk_level.clamp(0.0, 1.0),
            required_approvers,
            status: LearningApprovalStatus::Pending,
            decisions: Vec::new(),
            updated_at: created_at.clone(),
            created_at,
            approval_deadline,
        }
    }

    /// Check if approval is complete
    pub fn is_approval_complete(&self) -> bool {
        if self.required_approvers.is_empty() {
            return true;
        }

        // Check if all required roles have approved
        let approved_roles: std::collections::HashSet<_> = self
            .decisions
            .iter()
            .filter(|d| d.decision == ApprovalDecision::Approve)
            .map(|d| d.approver_role)
            .collect();

        self.required_approvers
            .iter()
            .all(|role| approved_roles.contains(role))
    }

    /// Check if approval is rejected
    pub fn is_approval_rejected(&self) -> bool {
        self.decisions
            .iter()
            .any(|d| d.decision == ApprovalDecision::Reject)
    }

    /// Check if changes are requested
    pub fn are_changes_requested(&self) -> bool {
        self.decisions
            .iter()
            .any(|d| d.decision == ApprovalDecision::RequestChanges)
    }

    /// Get pending approvers (roles that haven't approved yet)
    pub fn get_pending_approvers(&self) -> Vec<ApprovalRole> {
        let approved_roles: std::collections::HashSet<_> = self
            .decisions
            .iter()
            .filter(|d| d.decision == ApprovalDecision::Approve)
            .map(|d| d.approver_role)
            .collect();

        self.required_approvers
            .iter()
            .filter(|role| !approved_roles.contains(role))
            .copied()
            .collect()
    }

    /// Add an approval decision
    pub fn add_decision(&mut self, decision: ApprovalDecisionRecord) -> LearningResult<()> {
        // Validate decision is valid for current status
        match self.status {
            LearningApprovalStatus::Pending | LearningApprovalStatus::ChangesRequested => {
                // Can add decisions
            }
            _ => {
                return Err(super::error::LearningError::internal(format!(
                    "Cannot add decision to approval request with status: {}",
                    self.status
                )));
            }
        }

        self.decisions.push(decision);

        // Update status based on decisions
        if self.is_approval_rejected() {
            self.status = LearningApprovalStatus::Rejected;
        } else if self.are_changes_requested() {
            self.status = LearningApprovalStatus::ChangesRequested;
        } else if self.is_approval_complete() {
            self.status = LearningApprovalStatus::Approved;
        }

        Ok(())
    }

    /// Mark as applied
    pub fn mark_applied(&mut self) -> LearningResult<()> {
        if self.status != LearningApprovalStatus::Approved {
            return Err(super::error::LearningError::internal(
                "Can only apply approved requests",
            ));
        }
        self.status = LearningApprovalStatus::Applied;
        Ok(())
    }

    /// Mark as rolled back
    pub fn mark_rolled_back(&mut self) -> LearningResult<()> {
        if self.status != LearningApprovalStatus::Applied {
            return Err(super::error::LearningError::internal(
                "Can only rollback applied requests",
            ));
        }
        self.status = LearningApprovalStatus::RolledBack;
        Ok(())
    }
}

/// Learning approval manager
#[derive(Debug, Clone)]
pub struct LearningApprovalManager {
    /// Approval requests by ID
    requests: HashMap<String, LearningApprovalRequest>,
}

impl LearningApprovalManager {
    /// Create a new learning approval manager
    pub fn new() -> Self {
        LearningApprovalManager {
            requests: HashMap::new(),
        }
    }

    /// Create an approval request for a template proposal
    pub fn create_template_approval_request(
        &mut self,
        proposal_id: String,
        summary: String,
        description: String,
        impact_score: f64,
        risk_level: f64,
        created_at: String,
    ) -> LearningResult<String> {
        let request_id = format!("approval-{}", uuid::Uuid::new_v4());

        // Determine required approvers based on risk and impact
        let required_approvers = self.determine_required_approvers(impact_score, risk_level);

        let request = LearningApprovalRequest::new(
            request_id.clone(),
            ProposalType::Template(proposal_id),
            summary,
            description,
            impact_score,
            risk_level,
            required_approvers,
            created_at,
            None,
        );

        self.requests.insert(request_id.clone(), request);
        Ok(request_id)
    }

    /// Create an approval request for a boilerplate proposal
    pub fn create_boilerplate_approval_request(
        &mut self,
        proposal_id: String,
        summary: String,
        description: String,
        impact_score: f64,
        risk_level: f64,
        created_at: String,
    ) -> LearningResult<String> {
        let request_id = format!("approval-{}", uuid::Uuid::new_v4());

        let required_approvers = self.determine_required_approvers(impact_score, risk_level);

        let request = LearningApprovalRequest::new(
            request_id.clone(),
            ProposalType::Boilerplate(proposal_id),
            summary,
            description,
            impact_score,
            risk_level,
            required_approvers,
            created_at,
            None,
        );

        self.requests.insert(request_id.clone(), request);
        Ok(request_id)
    }

    /// Create an approval request for a rule proposal
    pub fn create_rule_approval_request(
        &mut self,
        proposal_id: String,
        summary: String,
        description: String,
        impact_score: f64,
        risk_level: f64,
        created_at: String,
    ) -> LearningResult<String> {
        let request_id = format!("approval-{}", uuid::Uuid::new_v4());

        let required_approvers = self.determine_required_approvers(impact_score, risk_level);

        let request = LearningApprovalRequest::new(
            request_id.clone(),
            ProposalType::Rule(proposal_id),
            summary,
            description,
            impact_score,
            risk_level,
            required_approvers,
            created_at,
            None,
        );

        self.requests.insert(request_id.clone(), request);
        Ok(request_id)
    }

    /// Determine required approvers based on impact and risk
    fn determine_required_approvers(
        &self,
        impact_score: f64,
        risk_level: f64,
    ) -> Vec<ApprovalRole> {
        let mut approvers = vec![ApprovalRole::Developer];

        // Low impact, low risk: Developer only
        if impact_score < 0.3 && risk_level < 0.3 {
            return approvers;
        }

        // Medium impact or medium risk: Add Architect
        if impact_score >= 0.3 || risk_level >= 0.3 {
            approvers.push(ApprovalRole::Architect);
        }

        // High impact or high risk: Add Administrator
        if impact_score >= 0.7 || risk_level >= 0.7 {
            approvers.push(ApprovalRole::Administrator);
        }

        // Critical risk: Add Compliance Officer
        if risk_level >= 0.9 {
            approvers.push(ApprovalRole::ComplianceOfficer);
        }

        approvers
    }

    /// Get an approval request by ID
    pub fn get_request(&self, request_id: &str) -> LearningResult<LearningApprovalRequest> {
        self.requests.get(request_id).cloned().ok_or_else(|| {
            super::error::LearningError::internal(format!(
                "Approval request not found: {}",
                request_id
            ))
        })
    }

    /// Get all pending approval requests
    pub fn get_pending_requests(&self) -> Vec<LearningApprovalRequest> {
        self.requests
            .values()
            .filter(|r| r.status == LearningApprovalStatus::Pending)
            .cloned()
            .collect()
    }

    /// Get all approval requests for a specific role
    pub fn get_requests_for_role(&self, role: ApprovalRole) -> Vec<LearningApprovalRequest> {
        self.requests
            .values()
            .filter(|r| r.required_approvers.contains(&role))
            .cloned()
            .collect()
    }

    /// Process an approval decision
    pub fn process_decision(
        &mut self,
        request_id: &str,
        approver_role: ApprovalRole,
        approver_name: String,
        decision: ApprovalDecision,
        rationale: String,
        comments: Option<String>,
        timestamp: String,
    ) -> LearningResult<()> {
        let request = self.requests.get_mut(request_id).ok_or_else(|| {
            super::error::LearningError::internal(format!(
                "Approval request not found: {}",
                request_id
            ))
        })?;

        // Validate approver role is required
        if !request.required_approvers.contains(&approver_role) {
            return Err(super::error::LearningError::internal(format!(
                "Role {} is not required for this approval request",
                approver_role
            )));
        }

        let decision_id = format!("decision-{}", uuid::Uuid::new_v4());
        let record = ApprovalDecisionRecord::new(
            decision_id,
            approver_role,
            approver_name,
            decision,
            rationale,
            comments,
            timestamp,
        );

        request.add_decision(record)?;
        Ok(())
    }

    /// Apply an approved proposal
    pub fn apply_proposal(&mut self, request_id: &str) -> LearningResult<()> {
        let request = self.requests.get_mut(request_id).ok_or_else(|| {
            super::error::LearningError::internal(format!(
                "Approval request not found: {}",
                request_id
            ))
        })?;

        request.mark_applied()?;
        Ok(())
    }

    /// Rollback an applied proposal
    pub fn rollback_proposal(&mut self, request_id: &str) -> LearningResult<()> {
        let request = self.requests.get_mut(request_id).ok_or_else(|| {
            super::error::LearningError::internal(format!(
                "Approval request not found: {}",
                request_id
            ))
        })?;

        request.mark_rolled_back()?;
        Ok(())
    }

    /// Get approval statistics
    pub fn get_statistics(&self) -> ApprovalStatistics {
        let total = self.requests.len();
        let pending = self
            .requests
            .values()
            .filter(|r| r.status == LearningApprovalStatus::Pending)
            .count();
        let approved = self
            .requests
            .values()
            .filter(|r| r.status == LearningApprovalStatus::Approved)
            .count();
        let rejected = self
            .requests
            .values()
            .filter(|r| r.status == LearningApprovalStatus::Rejected)
            .count();
        let applied = self
            .requests
            .values()
            .filter(|r| r.status == LearningApprovalStatus::Applied)
            .count();

        ApprovalStatistics {
            total,
            pending,
            approved,
            rejected,
            applied,
        }
    }
}

impl Default for LearningApprovalManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Approval statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalStatistics {
    /// Total number of approval requests
    pub total: usize,
    /// Number of pending requests
    pub pending: usize,
    /// Number of approved requests
    pub approved: usize,
    /// Number of rejected requests
    pub rejected: usize,
    /// Number of applied requests
    pub applied: usize,
}

impl std::fmt::Display for ApprovalStatistics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Approval Statistics: total={}, pending={}, approved={}, rejected={}, applied={}",
            self.total, self.pending, self.approved, self.rejected, self.applied
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approval_request_creation() {
        let request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test template".to_string(),
            "Test description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert_eq!(request.request_id, "req-1");
        assert_eq!(request.status, LearningApprovalStatus::Pending);
        assert_eq!(request.decisions.len(), 0);
    }

    #[test]
    fn test_approval_decision_record() {
        let record = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            Some("Approved".to_string()),
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert_eq!(record.decision, ApprovalDecision::Approve);
        assert_eq!(record.approver_role, ApprovalRole::Developer);
    }

    #[test]
    fn test_approval_manager_creation() {
        let manager = LearningApprovalManager::new();
        assert_eq!(manager.requests.len(), 0);
    }

    #[test]
    fn test_create_template_approval_request() {
        let mut manager = LearningApprovalManager::new();
        let result = manager.create_template_approval_request(
            "template-1".to_string(),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());
        let request_id = result.unwrap();
        assert!(manager.get_request(&request_id).is_ok());
    }

    #[test]
    fn test_approval_completion() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert!(!request.is_approval_complete());

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert!(request.is_approval_complete());
        assert_eq!(request.status, LearningApprovalStatus::Approved);
    }

    #[test]
    fn test_approval_rejection() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Reject,
            "Not ready".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert!(request.is_approval_rejected());
        assert_eq!(request.status, LearningApprovalStatus::Rejected);
    }

    #[test]
    fn test_required_approvers_low_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.2, 0.2);
        assert_eq!(approvers.len(), 1);
        assert!(approvers.contains(&ApprovalRole::Developer));
    }

    #[test]
    fn test_required_approvers_medium_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.5, 0.5);
        assert!(approvers.contains(&ApprovalRole::Developer));
        assert!(approvers.contains(&ApprovalRole::Architect));
    }

    #[test]
    fn test_required_approvers_high_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.8, 0.8);
        assert!(approvers.contains(&ApprovalRole::Developer));
        assert!(approvers.contains(&ApprovalRole::Architect));
        assert!(approvers.contains(&ApprovalRole::Administrator));
    }

    #[test]
    fn test_pending_approvers() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.5,
            vec![
                ApprovalRole::Developer,
                ApprovalRole::Architect,
                ApprovalRole::Administrator,
            ],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert_eq!(request.get_pending_approvers().len(), 3);

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert_eq!(request.get_pending_approvers().len(), 2);
    }

    #[test]
    fn test_approval_statistics() {
        let mut manager = LearningApprovalManager::new();

        let _ = manager.create_template_approval_request(
            "template-1".to_string(),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let stats = manager.get_statistics();
        assert_eq!(stats.total, 1);
        assert_eq!(stats.pending, 1);
    }

    #[test]
    fn test_process_decision() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let result = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Pending);

        // Now add Architect approval to complete the approval
        let result = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Approved);
    }

    #[test]
    fn test_apply_proposal() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let result = manager.apply_proposal(&request_id);
        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Applied);
    }

    #[test]
    fn test_rollback_proposal() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.apply_proposal(&request_id);

        let result = manager.rollback_proposal(&request_id);
        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::RolledBack);
    }
}
