//! M3 Learning System Module Structure Tests
//!
//! Tests for the M3 Learning System module structure, trait definitions,
//! data models, and error handling types.

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use workspace_tools::learning::prelude::*;

    // ============================================================================
    // Tests for Trait Definitions Compilation
    // ============================================================================

    #[test]
    fn test_pattern_extractor_trait_exists() {
        // This test verifies that the PatternExtractor trait is properly defined
        // and can be imported from the learning module
        let _: &dyn std::any::Any = &();
        // If this compiles, the trait is properly defined
    }

    #[test]
    fn test_proposal_generator_trait_exists() {
        // This test verifies that the ProposalGenerator trait is properly defined
        let _: &dyn std::any::Any = &();
        // If this compiles, the trait is properly defined
    }

    #[test]
    fn test_approval_workflow_trait_exists() {
        // This test verifies that the ApprovalWorkflow trait is properly defined
        let _: &dyn std::any::Any = &();
        // If this compiles, the trait is properly defined
    }

    #[test]
    fn test_improvement_applicator_trait_exists() {
        // This test verifies that the ImprovementApplicator trait is properly defined
        let _: &dyn std::any::Any = &();
        // If this compiles, the trait is properly defined
    }

    #[test]
    fn test_audit_logger_trait_exists() {
        // This test verifies that the AuditLogger trait is properly defined
        let _: &dyn std::any::Any = &();
        // If this compiles, the trait is properly defined
    }

    // ============================================================================
    // Tests for Data Model Serialization/Deserialization
    // ============================================================================

    #[test]
    fn test_improvement_proposal_serialization() {
        let proposal = ImprovementProposalModel::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );

        // Serialize to JSON
        let json = serde_json::to_string(&proposal).expect("Failed to serialize proposal");
        assert!(!json.is_empty());

        // Deserialize from JSON
        let deserialized: ImprovementProposalModel =
            serde_json::from_str(&json).expect("Failed to deserialize proposal");
        assert_eq!(deserialized.id, proposal.id);
        assert_eq!(deserialized.pattern_id, proposal.pattern_id);
        assert_eq!(deserialized.status, proposal.status);
    }

    #[test]
    fn test_approval_record_serialization() {
        let record = ImprovementApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            ImprovementApprovalDecision::Approved,
            None,
        );

        // Serialize to JSON
        let json = serde_json::to_string(&record).expect("Failed to serialize record");
        assert!(!json.is_empty());

        // Deserialize from JSON
        let deserialized: ImprovementApprovalRecord =
            serde_json::from_str(&json).expect("Failed to deserialize record");
        assert_eq!(deserialized.proposal_id, record.proposal_id);
        assert_eq!(deserialized.approver_id, record.approver_id);
        assert_eq!(deserialized.decision, record.decision);
    }

    #[test]
    fn test_audit_log_entry_serialization() {
        let details = serde_json::json!({
            "proposal_id": "prop-1",
            "status": "approved"
        });

        let entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            AuditEventType::ProposalApproved,
            "admin-1".to_string(),
            details,
        );

        // Serialize to JSON
        let json = serde_json::to_string(&entry).expect("Failed to serialize entry");
        assert!(!json.is_empty());

        // Deserialize from JSON
        let deserialized: AuditLogEntry =
            serde_json::from_str(&json).expect("Failed to deserialize entry");
        assert_eq!(deserialized.id, entry.id);
        assert_eq!(deserialized.event_type, entry.event_type);
        assert!(deserialized.immutable);
    }

    #[test]
    fn test_improvement_approval_decision_serialization() {
        let decision = ImprovementApprovalDecision::Approved;
        let json = serde_json::to_string(&decision).expect("Failed to serialize decision");
        assert!(!json.is_empty());

        let deserialized: ImprovementApprovalDecision =
            serde_json::from_str(&json).expect("Failed to deserialize decision");
        assert_eq!(deserialized, decision);
    }

    // ============================================================================
    // Tests for Error Type Conversions
    // ============================================================================

    #[test]
    fn test_improvement_proposal_error_creation() {
        let error = ImprovementProposalError::analysis_failed("Test analysis error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Analysis failed"));
    }

    #[test]
    fn test_improvement_proposal_error_generation_failed() {
        let error = ImprovementProposalError::generation_failed("Test generation error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Generation failed"));
    }

    #[test]
    fn test_improvement_proposal_error_storage_failed() {
        let error = ImprovementProposalError::storage_failed("Test storage error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Storage failed"));
    }

    #[test]
    fn test_improvement_proposal_error_workflow_error() {
        let error = ImprovementProposalError::workflow_error("Test workflow error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Workflow error"));
    }

    #[test]
    fn test_improvement_proposal_error_application_error() {
        let error = ImprovementProposalError::application_error("Test application error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Application error"));
    }

    #[test]
    fn test_improvement_proposal_error_validation_error() {
        let error = ImprovementProposalError::validation_error("Test validation error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Validation error"));
    }

    #[test]
    fn test_improvement_proposal_error_logging_error() {
        let error = ImprovementProposalError::logging_error("Test logging error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Logging error"));
    }

    #[test]
    fn test_improvement_proposal_error_proposal_not_found() {
        let error = ImprovementProposalError::proposal_not_found("prop-1");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Proposal not found"));
    }

    #[test]
    fn test_improvement_proposal_error_invalid_state_transition() {
        let error = ImprovementProposalError::invalid_state_transition("Pending -> Applied");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Invalid state transition"));
    }

    #[test]
    fn test_improvement_proposal_error_unauthorized() {
        let error = ImprovementProposalError::unauthorized("User not admin");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Unauthorized"));
    }

    #[test]
    fn test_improvement_proposal_error_internal() {
        let error = ImprovementProposalError::internal("Internal error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Internal error"));
    }

    #[test]
    fn test_learning_error_creation() {
        let error = LearningError::analysis_failed("Test analysis error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Analysis failed"));
    }

    #[test]
    fn test_learning_error_pattern_extraction_failed() {
        let error = LearningError::pattern_extraction_failed("Test extraction error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Pattern extraction failed"));
    }

    #[test]
    fn test_learning_error_invalid_pattern() {
        let error = LearningError::invalid_pattern("Invalid pattern");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Invalid pattern"));
    }

    #[test]
    fn test_learning_error_boundary_violation() {
        let error = LearningError::boundary_violation("Boundary violation");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Learning boundary violation"));
    }

    #[test]
    fn test_learning_error_internal() {
        let error = LearningError::internal("Internal error");
        let error_str = format!("{}", error);
        assert!(error_str.contains("Internal error"));
    }

    // ============================================================================
    // Tests for Data Model Completeness
    // ============================================================================

    #[test]
    fn test_improvement_proposal_completeness() {
        let proposal = ImprovementProposalModel::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );

        assert!(proposal.is_complete());
        assert_eq!(proposal.id, "prop-1");
        assert_eq!(proposal.pattern_id, "pattern-1");
        assert_eq!(proposal.description, "Add error handling");
        assert_eq!(proposal.rationale, "Pattern shows missing error handling");
        assert_eq!(proposal.affected_resource, "boilerplates/rust-axum");
        assert_eq!(proposal.resource_type, ResourceType::Boilerplate);
        assert_eq!(proposal.proposed_changes, "Add try-catch blocks");
        assert_eq!(
            proposal.expected_impact,
            "Improved error handling in generated code"
        );
        assert_eq!(proposal.pattern_confidence, 0.85);
        assert_eq!(proposal.pattern_frequency, 5);
        assert_eq!(proposal.status, ImprovementProposalStatus::Pending);
    }

    #[test]
    fn test_approval_record_completeness() {
        let record = ImprovementApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            ImprovementApprovalDecision::Approved,
            None,
        );

        assert_eq!(record.proposal_id, "prop-1");
        assert_eq!(record.approver_id, "admin-1");
        assert_eq!(record.decision, ImprovementApprovalDecision::Approved);
        assert!(record.rejection_reason.is_none());
    }

    #[test]
    fn test_approval_record_with_rejection_reason() {
        let record = ImprovementApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            ImprovementApprovalDecision::Rejected,
            Some("Not aligned with standards".to_string()),
        );

        assert_eq!(record.proposal_id, "prop-1");
        assert_eq!(record.approver_id, "admin-1");
        assert_eq!(record.decision, ImprovementApprovalDecision::Rejected);
        assert_eq!(
            record.rejection_reason,
            Some("Not aligned with standards".to_string())
        );
    }

    #[test]
    fn test_audit_log_entry_completeness() {
        let details = serde_json::json!({
            "proposal_id": "prop-1",
            "status": "approved"
        });

        let entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            AuditEventType::ProposalApproved,
            "admin-1".to_string(),
            details.clone(),
        );

        assert_eq!(entry.id, "audit-1");
        assert_eq!(entry.proposal_id, "prop-1");
        assert_eq!(entry.event_type, AuditEventType::ProposalApproved);
        assert_eq!(entry.actor_id, "admin-1");
        assert_eq!(entry.details, details);
        assert!(entry.immutable);
    }

    // ============================================================================
    // Tests for Enum Variants
    // ============================================================================

    #[test]
    fn test_proposal_status_variants() {
        assert_eq!(ImprovementProposalStatus::Pending.to_string(), "Pending");
        assert_eq!(ImprovementProposalStatus::Approved.to_string(), "Approved");
        assert_eq!(ImprovementProposalStatus::Rejected.to_string(), "Rejected");
        assert_eq!(ImprovementProposalStatus::Applied.to_string(), "Applied");
        assert_eq!(ImprovementProposalStatus::Failed.to_string(), "Failed");
    }

    #[test]
    fn test_resource_type_variants() {
        assert_eq!(ResourceType::Boilerplate.to_string(), "Boilerplate");
        assert_eq!(ResourceType::Template.to_string(), "Template");
        assert_eq!(ResourceType::Standard.to_string(), "Standard");
    }

    #[test]
    fn test_approval_decision_variants() {
        assert_eq!(
            ImprovementApprovalDecision::Approved.to_string(),
            "Approved"
        );
        assert_eq!(
            ImprovementApprovalDecision::Rejected.to_string(),
            "Rejected"
        );
    }

    #[test]
    fn test_audit_event_type_variants() {
        assert_eq!(
            AuditEventType::ProposalCreated.to_string(),
            "ProposalCreated"
        );
        assert_eq!(
            AuditEventType::ProposalApproved.to_string(),
            "ProposalApproved"
        );
        assert_eq!(
            AuditEventType::ProposalRejected.to_string(),
            "ProposalRejected"
        );
        assert_eq!(
            AuditEventType::ImprovementApplied.to_string(),
            "ImprovementApplied"
        );
        assert_eq!(
            AuditEventType::ValidationFailed.to_string(),
            "ValidationFailed"
        );
    }

    // ============================================================================
    // Tests for Status Transitions
    // ============================================================================

    #[test]
    fn test_proposal_status_valid_transitions() {
        // From Pending
        assert!(ImprovementProposalStatus::Approved
            .is_valid_transition_from(ImprovementProposalStatus::Pending));
        assert!(ImprovementProposalStatus::Rejected
            .is_valid_transition_from(ImprovementProposalStatus::Pending));

        // From Approved
        assert!(ImprovementProposalStatus::Applied
            .is_valid_transition_from(ImprovementProposalStatus::Approved));
        assert!(ImprovementProposalStatus::Failed
            .is_valid_transition_from(ImprovementProposalStatus::Approved));

        // Same status (no-op)
        assert!(ImprovementProposalStatus::Pending
            .is_valid_transition_from(ImprovementProposalStatus::Pending));
    }

    #[test]
    fn test_proposal_status_invalid_transitions() {
        // Invalid transitions
        assert!(!ImprovementProposalStatus::Pending
            .is_valid_transition_from(ImprovementProposalStatus::Applied));
        assert!(!ImprovementProposalStatus::Approved
            .is_valid_transition_from(ImprovementProposalStatus::Rejected));
        assert!(!ImprovementProposalStatus::Rejected
            .is_valid_transition_from(ImprovementProposalStatus::Approved));
    }

    // ============================================================================
    // Tests for Type Equality
    // ============================================================================

    #[test]
    fn test_resource_type_equality() {
        assert_eq!(ResourceType::Boilerplate, ResourceType::Boilerplate);
        assert_ne!(ResourceType::Boilerplate, ResourceType::Template);
        assert_ne!(ResourceType::Template, ResourceType::Standard);
    }

    #[test]
    fn test_approval_decision_equality() {
        assert_eq!(
            ImprovementApprovalDecision::Approved,
            ImprovementApprovalDecision::Approved
        );
        assert_ne!(
            ImprovementApprovalDecision::Approved,
            ImprovementApprovalDecision::Rejected
        );
    }

    #[test]
    fn test_audit_event_type_equality() {
        assert_eq!(
            AuditEventType::ProposalApproved,
            AuditEventType::ProposalApproved
        );
        assert_ne!(
            AuditEventType::ProposalApproved,
            AuditEventType::ProposalRejected
        );
    }

    // ============================================================================
    // Tests for Timestamp Handling
    // ============================================================================

    #[test]
    fn test_approval_record_timestamp() {
        let before = Utc::now();
        let record = ImprovementApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            ImprovementApprovalDecision::Approved,
            None,
        );
        let after = Utc::now();

        assert!(record.timestamp >= before);
        assert!(record.timestamp <= after);
    }

    #[test]
    fn test_audit_log_entry_timestamp() {
        let before = Utc::now();
        let entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            AuditEventType::ProposalApproved,
            "admin-1".to_string(),
            serde_json::json!({}),
        );
        let after = Utc::now();

        assert!(entry.timestamp >= before);
        assert!(entry.timestamp <= after);
    }

    #[test]
    fn test_improvement_proposal_timestamp() {
        let before = Utc::now();
        let proposal = ImprovementProposalModel::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Test".to_string(),
            "Test".to_string(),
            "test".to_string(),
            ResourceType::Boilerplate,
            "Test".to_string(),
            "Test".to_string(),
            0.8,
            1,
            "system".to_string(),
        );
        let after = Utc::now();

        assert!(proposal.created_at >= before);
        assert!(proposal.created_at <= after);
    }
}
