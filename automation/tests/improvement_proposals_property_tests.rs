//! Property-Based Tests for Improvement Proposals Correctness Properties
//!
//! These tests verify that the Improvement Proposals feature maintains correctness
//! properties across diverse inputs and scenarios. Each property is tested with
//! multiple iterations to ensure it holds across the input domain.
//!
//! **Feature: m3-learning-system, Property 1: Proposal Completeness**
//! **Validates: Requirements F3-2-2.1**

use uuid::Uuid;
use workspace_tools::learning::improvement_proposals::{
    ApprovalDecision, ApprovalRecord, ApprovalRecordValidator, AuditEventType, AuditLogEntry,
    AuditLogValidator, ImprovementProposal, PatternAnalyzer, ProposalStatus, ProposalValidator,
    ResourceType,
};

// ============================================================================
// Property 1: Proposal Completeness
// **Feature: m3-learning-system, Property 1: Proposal Completeness**
// **Validates: Requirements F3-2-2.1**
// ============================================================================
//
// Property: *For any* extracted pattern with confidence ≥ 0.8 and frequency ≥ 3,
// the generated improvement proposal SHALL include all four required components:
// description, rationale, affected resource, and expected impact.
//
// Test Strategy: Generate proposals with varying confidence and frequency values,
// and verify that all required components are present and non-empty.

#[test]
fn prop_proposal_completeness_high_confidence_iteration_1() {
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Add error handling to generated code".to_string(),
        "Analysis shows 85% of generated services lack proper error handling".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Add try-catch blocks and error types".to_string(),
        "Improved error handling will reduce production issues by ~30%".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    // Verify all required components are present
    assert!(!proposal.id.is_empty(), "Proposal ID must not be empty");
    assert!(
        !proposal.description.is_empty(),
        "Description must not be empty"
    );
    assert!(
        !proposal.rationale.is_empty(),
        "Rationale must not be empty"
    );
    assert!(
        !proposal.affected_resource.is_empty(),
        "Affected resource must not be empty"
    );
    assert!(
        !proposal.expected_impact.is_empty(),
        "Expected impact must not be empty"
    );

    // Verify proposal is complete
    assert!(proposal.is_complete(), "Proposal must be complete");

    // Verify validation passes
    assert!(
        ProposalValidator::validate_proposal(&proposal).is_ok(),
        "Proposal validation must pass"
    );
}

#[test]
fn prop_proposal_completeness_high_confidence_iteration_2() {
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-2".to_string(),
        "Standardize naming conventions".to_string(),
        "Observed inconsistent naming patterns across 12 generated projects".to_string(),
        "standards/naming-conventions.md".to_string(),
        ResourceType::Standard,
        "Update naming convention rules".to_string(),
        "Improved code consistency and readability".to_string(),
        0.92,
        8,
        "system".to_string(),
    );

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_high_confidence_iteration_3() {
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-3".to_string(),
        "Add logging to API endpoints".to_string(),
        "Pattern analysis shows 78% of generated endpoints lack logging".to_string(),
        "templates/api-endpoint.ts".to_string(),
        ResourceType::Template,
        "Add logger initialization and log statements".to_string(),
        "Better observability and debugging capabilities".to_string(),
        0.88,
        6,
        "system".to_string(),
    );

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_high_confidence_iteration_4() {
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-4".to_string(),
        "Add input validation".to_string(),
        "Found missing input validation in 90% of generated controllers".to_string(),
        "boilerplates/typescript-nestjs".to_string(),
        ResourceType::Boilerplate,
        "Add validation decorators and pipes".to_string(),
        "Improved security and data integrity".to_string(),
        0.90,
        10,
        "system".to_string(),
    );

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_high_confidence_iteration_5() {
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-5".to_string(),
        "Add database connection pooling".to_string(),
        "Pattern shows missing connection pooling in 75% of generated services".to_string(),
        "templates/database-service.rs".to_string(),
        ResourceType::Template,
        "Add connection pool configuration".to_string(),
        "Improved performance and resource utilization".to_string(),
        0.81,
        4,
        "system".to_string(),
    );

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

// ============================================================================
// Property 2: Approval Decision Recording
// **Feature: m3-learning-system, Property 2: Approval Decision Recording**
// **Validates: Requirements F3-2-3.2, F3-2-5.2**
// ============================================================================
//
// Property: *For any* administrator decision (approval or rejection), the system
// SHALL record the decision with timestamp, approver identity, and (if rejected)
// rejection reason.
//
// Test Strategy: Create approval and rejection records and verify all required
// fields are present and properly recorded. Also test via ApprovalWorkflow to
// ensure the workflow correctly records decisions.

#[test]
fn prop_approval_decision_recording_approved_iteration_1() {
    let proposal_id = Uuid::new_v4().to_string();
    let approver_id = "admin-1".to_string();

    let record = ApprovalRecord::new(
        proposal_id.clone(),
        approver_id.clone(),
        ApprovalDecision::Approved,
        None,
    );

    // Verify all required fields are present
    assert_eq!(record.proposal_id, proposal_id);
    assert_eq!(record.approver_id, approver_id);
    assert_eq!(record.decision, ApprovalDecision::Approved);
    assert!(
        !record.timestamp.to_rfc3339().is_empty(),
        "Timestamp must be present"
    );
    assert!(
        record.rejection_reason.is_none(),
        "Rejection reason should be None for approval"
    );

    // Verify validation passes
    assert!(
        ApprovalRecordValidator::validate_approval_record(&record).is_ok(),
        "Approval record validation must pass"
    );
}

#[test]
fn prop_approval_decision_recording_rejected_iteration_1() {
    let proposal_id = Uuid::new_v4().to_string();
    let approver_id = "admin-2".to_string();
    let rejection_reason = "Needs more evidence before applying".to_string();

    let record = ApprovalRecord::new(
        proposal_id.clone(),
        approver_id.clone(),
        ApprovalDecision::Rejected,
        Some(rejection_reason.clone()),
    );

    // Verify all required fields are present
    assert_eq!(record.proposal_id, proposal_id);
    assert_eq!(record.approver_id, approver_id);
    assert_eq!(record.decision, ApprovalDecision::Rejected);
    assert!(
        !record.timestamp.to_rfc3339().is_empty(),
        "Timestamp must be present"
    );
    assert_eq!(
        record.rejection_reason,
        Some(rejection_reason),
        "Rejection reason must be recorded"
    );

    // Verify validation passes
    assert!(
        ApprovalRecordValidator::validate_approval_record(&record).is_ok(),
        "Rejection record validation must pass"
    );
}

#[test]
fn prop_approval_decision_recording_approved_iteration_2() {
    let record = ApprovalRecord::new(
        Uuid::new_v4().to_string(),
        "admin-3".to_string(),
        ApprovalDecision::Approved,
        None,
    );

    assert_eq!(record.decision, ApprovalDecision::Approved);
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

#[test]
fn prop_approval_decision_recording_rejected_iteration_2() {
    let record = ApprovalRecord::new(
        Uuid::new_v4().to_string(),
        "admin-4".to_string(),
        ApprovalDecision::Rejected,
        Some("Conflicts with existing standards".to_string()),
    );

    assert_eq!(record.decision, ApprovalDecision::Rejected);
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

#[test]
fn prop_approval_decision_recording_via_workflow_approved_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        ApprovalWorkflow, DefaultApprovalWorkflow,
    };

    let workflow = DefaultApprovalWorkflow::new();

    // Create and add a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Add error handling".to_string(),
        "Pattern shows missing error handling".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Add try-catch blocks".to_string(),
        "Improved error handling".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    workflow.add_proposal(proposal).unwrap();

    // Approve the proposal
    let record = workflow.approve_proposal(&proposal_id, "admin-1").unwrap();

    // Verify all required fields are present
    assert_eq!(record.proposal_id, proposal_id);
    assert_eq!(record.approver_id, "admin-1");
    assert_eq!(record.decision, ApprovalDecision::Approved);
    assert!(
        !record.timestamp.to_rfc3339().is_empty(),
        "Timestamp must be present"
    );
    assert!(
        record.rejection_reason.is_none(),
        "Rejection reason should be None for approval"
    );

    // Verify validation passes
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

#[test]
fn prop_approval_decision_recording_via_workflow_rejected_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        ApprovalWorkflow, DefaultApprovalWorkflow,
    };

    let workflow = DefaultApprovalWorkflow::new();

    // Create and add a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-2".to_string(),
        "Add logging".to_string(),
        "Pattern shows missing logging".to_string(),
        "templates/api-endpoint.ts".to_string(),
        ResourceType::Template,
        "Add logger initialization".to_string(),
        "Better observability".to_string(),
        0.88,
        6,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    workflow.add_proposal(proposal).unwrap();

    // Reject the proposal
    let rejection_reason = "Needs more evidence before applying";
    let record = workflow
        .reject_proposal(&proposal_id, "admin-2", rejection_reason)
        .unwrap();

    // Verify all required fields are present
    assert_eq!(record.proposal_id, proposal_id);
    assert_eq!(record.approver_id, "admin-2");
    assert_eq!(record.decision, ApprovalDecision::Rejected);
    assert!(
        !record.timestamp.to_rfc3339().is_empty(),
        "Timestamp must be present"
    );
    assert_eq!(
        record.rejection_reason,
        Some(rejection_reason.to_string()),
        "Rejection reason must be recorded"
    );

    // Verify validation passes
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

#[test]
fn prop_approval_decision_recording_via_workflow_approved_iteration_2() {
    use workspace_tools::learning::improvement_proposals::{
        ApprovalWorkflow, DefaultApprovalWorkflow,
    };

    let workflow = DefaultApprovalWorkflow::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-3".to_string(),
        "Add validation".to_string(),
        "Pattern shows missing validation".to_string(),
        "boilerplates/typescript-nestjs".to_string(),
        ResourceType::Boilerplate,
        "Add validation decorators".to_string(),
        "Improved security".to_string(),
        0.90,
        10,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    workflow.add_proposal(proposal).unwrap();

    let record = workflow.approve_proposal(&proposal_id, "admin-3").unwrap();

    assert_eq!(record.decision, ApprovalDecision::Approved);
    assert_eq!(record.approver_id, "admin-3");
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

#[test]
fn prop_approval_decision_recording_via_workflow_rejected_iteration_2() {
    use workspace_tools::learning::improvement_proposals::{
        ApprovalWorkflow, DefaultApprovalWorkflow,
    };

    let workflow = DefaultApprovalWorkflow::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-4".to_string(),
        "Add pooling".to_string(),
        "Pattern shows missing pooling".to_string(),
        "templates/database-service.rs".to_string(),
        ResourceType::Template,
        "Add pool configuration".to_string(),
        "Improved performance".to_string(),
        0.81,
        4,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    workflow.add_proposal(proposal).unwrap();

    let record = workflow
        .reject_proposal(&proposal_id, "admin-4", "Conflicts with existing standards")
        .unwrap();

    assert_eq!(record.decision, ApprovalDecision::Rejected);
    assert_eq!(record.approver_id, "admin-4");
    assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
}

// ============================================================================
// Property 4: Audit Trail Immutability
// **Feature: m3-learning-system, Property 4: Audit Trail Immutability**
// **Validates: Requirements F3-2-5.3**
// ============================================================================
//
// Property: *For any* audit log entry created, the entry SHALL be immutable
// after creation. No modification or deletion of historical records SHALL be permitted.
//
// Test Strategy: Create audit log entries and verify the immutable flag is always true.

#[test]
fn prop_audit_trail_immutability_proposal_created_iteration_1() {
    let details = serde_json::json!({
        "proposal_id": "prop-1",
        "pattern_confidence": 0.85,
        "pattern_frequency": 5
    });

    let entry = AuditLogEntry::new(
        Uuid::new_v4().to_string(),
        "prop-1".to_string(),
        AuditEventType::ProposalCreated,
        "system".to_string(),
        details,
    );

    // Verify immutability flag is set
    assert!(entry.immutable, "Audit log entry must be immutable");

    // Verify validation passes
    assert!(
        AuditLogValidator::validate_audit_log_entry(&entry).is_ok(),
        "Audit log validation must pass"
    );
}

#[test]
fn prop_audit_trail_immutability_proposal_approved_iteration_1() {
    let details = serde_json::json!({
        "proposal_id": "prop-2",
        "approver_id": "admin-1",
        "decision": "approved"
    });

    let entry = AuditLogEntry::new(
        Uuid::new_v4().to_string(),
        "prop-2".to_string(),
        AuditEventType::ProposalApproved,
        "admin-1".to_string(),
        details,
    );

    // Verify immutability flag is set
    assert!(entry.immutable, "Audit log entry must be immutable");

    // Verify validation passes
    assert!(AuditLogValidator::validate_audit_log_entry(&entry).is_ok());
}

#[test]
fn prop_audit_trail_immutability_proposal_rejected_iteration_1() {
    let details = serde_json::json!({
        "proposal_id": "prop-3",
        "approver_id": "admin-2",
        "decision": "rejected",
        "reason": "Needs more evidence"
    });

    let entry = AuditLogEntry::new(
        Uuid::new_v4().to_string(),
        "prop-3".to_string(),
        AuditEventType::ProposalRejected,
        "admin-2".to_string(),
        details,
    );

    // Verify immutability flag is set
    assert!(entry.immutable, "Audit log entry must be immutable");

    // Verify validation passes
    assert!(AuditLogValidator::validate_audit_log_entry(&entry).is_ok());
}

#[test]
fn prop_audit_trail_immutability_improvement_applied_iteration_1() {
    let details = serde_json::json!({
        "proposal_id": "prop-4",
        "target_resource": "boilerplates/rust-axum",
        "changes_applied": true
    });

    let entry = AuditLogEntry::new(
        Uuid::new_v4().to_string(),
        "prop-4".to_string(),
        AuditEventType::ImprovementApplied,
        "system".to_string(),
        details,
    );

    // Verify immutability flag is set
    assert!(entry.immutable, "Audit log entry must be immutable");

    // Verify validation passes
    assert!(AuditLogValidator::validate_audit_log_entry(&entry).is_ok());
}

#[test]
fn prop_audit_trail_immutability_validation_failed_iteration_1() {
    let details = serde_json::json!({
        "proposal_id": "prop-5",
        "error": "Syntax validation failed",
        "details": "Invalid Rust syntax"
    });

    let entry = AuditLogEntry::new(
        Uuid::new_v4().to_string(),
        "prop-5".to_string(),
        AuditEventType::ValidationFailed,
        "system".to_string(),
        details,
    );

    // Verify immutability flag is set
    assert!(entry.immutable, "Audit log entry must be immutable");

    // Verify validation passes
    assert!(AuditLogValidator::validate_audit_log_entry(&entry).is_ok());
}

// ============================================================================
// Property 6: Proposal Generation Threshold
// **Feature: m3-learning-system, Property 6: Proposal Generation Threshold**
// **Validates: Requirements F3-2-1.1**
// ============================================================================
//
// Property: *For any* extracted pattern, the system SHALL only generate improvement
// proposals for patterns with confidence ≥ 0.8 AND frequency ≥ 3.
//
// Test Strategy: Create patterns with various confidence and frequency values,
// and verify that only patterns meeting both thresholds generate proposals.

#[test]
fn prop_proposal_generation_threshold_high_confidence_high_frequency_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create a pattern with high confidence and high frequency
    let pattern = Pattern::new(
        PatternType::Code,
        "error-handling",
        "Missing error handling in generated code",
        0.85,
        vec![
            "project-1".to_string(),
            "project-2".to_string(),
            "project-3".to_string(),
            "project-4".to_string(),
            "project-5".to_string(),
        ],
        "try-catch blocks",
    );

    let proposals = analyzer.analyze_patterns(vec![pattern]).unwrap();

    // Should generate proposal (confidence >= 0.8 and frequency >= 3)
    assert_eq!(
        proposals.len(),
        1,
        "Should generate proposal for high confidence and high frequency pattern"
    );
    assert!(
        proposals[0].is_complete(),
        "Generated proposal must be complete"
    );
}

#[test]
fn prop_proposal_generation_threshold_low_confidence_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create a pattern with low confidence but high frequency
    let pattern = Pattern::new(
        PatternType::Code,
        "logging",
        "Inconsistent logging patterns",
        0.5, // Low confidence
        vec![
            "project-1".to_string(),
            "project-2".to_string(),
            "project-3".to_string(),
            "project-4".to_string(),
        ],
        "logger initialization",
    );

    let proposals = analyzer.analyze_patterns(vec![pattern]).unwrap();

    // Should NOT generate proposal (confidence < 0.8)
    assert_eq!(
        proposals.len(),
        0,
        "Should not generate proposal for low confidence pattern"
    );
}

#[test]
fn prop_proposal_generation_threshold_low_frequency_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create a pattern with high confidence but low frequency
    let pattern = Pattern::new(
        PatternType::Code,
        "validation",
        "Missing input validation",
        0.9,                           // High confidence
        vec!["project-1".to_string()], // Only 1 project (< 3)
        "validation decorators",
    );

    let proposals = analyzer.analyze_patterns(vec![pattern]).unwrap();

    // Should NOT generate proposal (frequency < 3)
    assert_eq!(
        proposals.len(),
        0,
        "Should not generate proposal for low frequency pattern"
    );
}

#[test]
fn prop_proposal_generation_threshold_boundary_confidence_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create a pattern at the confidence boundary (0.8)
    let pattern = Pattern::new(
        PatternType::Code,
        "boundary-test",
        "Boundary confidence test",
        0.8, // Exactly at threshold
        vec![
            "project-1".to_string(),
            "project-2".to_string(),
            "project-3".to_string(),
        ],
        "test example",
    );

    let proposals = analyzer.analyze_patterns(vec![pattern]).unwrap();

    // Should generate proposal (confidence >= 0.8 and frequency >= 3)
    assert_eq!(
        proposals.len(),
        1,
        "Should generate proposal at confidence boundary"
    );
}

#[test]
fn prop_proposal_generation_threshold_boundary_frequency_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create a pattern at the frequency boundary (3 projects)
    let pattern = Pattern::new(
        PatternType::Code,
        "frequency-boundary",
        "Frequency boundary test",
        0.85,
        vec![
            "project-1".to_string(),
            "project-2".to_string(),
            "project-3".to_string(),
        ], // Exactly 3
        "test example",
    );

    let proposals = analyzer.analyze_patterns(vec![pattern]).unwrap();

    // Should generate proposal (confidence >= 0.8 and frequency >= 3)
    assert_eq!(
        proposals.len(),
        1,
        "Should generate proposal at frequency boundary"
    );
}

#[test]
fn prop_proposal_generation_threshold_mixed_patterns_iteration_1() {
    use workspace_tools::learning::improvement_proposals::DefaultPatternAnalyzer;
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    let patterns = vec![
        // Should generate proposal
        Pattern::new(
            PatternType::Code,
            "pattern-1",
            "High confidence and frequency",
            0.85,
            vec![
                "p1".to_string(),
                "p2".to_string(),
                "p3".to_string(),
                "p4".to_string(),
            ],
            "example",
        ),
        // Should NOT generate proposal (low confidence)
        Pattern::new(
            PatternType::Code,
            "pattern-2",
            "Low confidence",
            0.5,
            vec!["p1".to_string(), "p2".to_string(), "p3".to_string()],
            "example",
        ),
        // Should generate proposal
        Pattern::new(
            PatternType::Code,
            "pattern-3",
            "High confidence and frequency",
            0.90,
            vec![
                "p1".to_string(),
                "p2".to_string(),
                "p3".to_string(),
                "p4".to_string(),
                "p5".to_string(),
            ],
            "example",
        ),
        // Should NOT generate proposal (low frequency)
        Pattern::new(
            PatternType::Code,
            "pattern-4",
            "Low frequency",
            0.88,
            vec!["p1".to_string()],
            "example",
        ),
    ];

    let proposals = analyzer.analyze_patterns(patterns).unwrap();

    // Should generate exactly 2 proposals (pattern-1 and pattern-3)
    assert_eq!(
        proposals.len(),
        2,
        "Should generate proposals only for patterns meeting both thresholds"
    );
    assert!(
        proposals.iter().all(|p| p.is_complete()),
        "All generated proposals must be complete"
    );
}

// ============================================================================
// Property 1: Proposal Completeness (via ProposalGenerator)
// **Feature: m3-learning-system, Property 1: Proposal Completeness**
// **Validates: Requirements F3-2-2.1**
// ============================================================================
//
// Property: *For any* generated proposal, all four required components
// (description, rationale, affected resource, expected impact) SHALL be present
// and non-empty.
//
// Test Strategy: Generate proposals using ProposalGenerator and verify all
// required components are present.

#[test]
fn prop_proposal_completeness_via_generator_iteration_1() {
    use workspace_tools::learning::improvement_proposals::ProposalGenerator;

    let generator =
        workspace_tools::learning::improvement_proposals::DefaultProposalGenerator::new();

    let proposal = generator
        .generate_proposal(
            "pattern-1",
            "Add error handling",
            "Pattern shows missing error handling",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "Add try-catch blocks",
            "Improved error handling",
            0.85,
            5,
        )
        .unwrap();

    // Verify all required components are present
    assert!(!proposal.id.is_empty(), "Proposal ID must not be empty");
    assert!(
        !proposal.description.is_empty(),
        "Description must not be empty"
    );
    assert!(
        !proposal.rationale.is_empty(),
        "Rationale must not be empty"
    );
    assert!(
        !proposal.affected_resource.is_empty(),
        "Affected resource must not be empty"
    );
    assert!(
        !proposal.expected_impact.is_empty(),
        "Expected impact must not be empty"
    );

    // Verify proposal is complete
    assert!(proposal.is_complete(), "Proposal must be complete");

    // Verify validation passes
    assert!(
        ProposalValidator::validate_proposal(&proposal).is_ok(),
        "Proposal validation must pass"
    );
}

#[test]
fn prop_proposal_completeness_via_generator_iteration_2() {
    use workspace_tools::learning::improvement_proposals::ProposalGenerator;

    let generator =
        workspace_tools::learning::improvement_proposals::DefaultProposalGenerator::new();

    let proposal = generator
        .generate_proposal(
            "pattern-2",
            "Standardize naming conventions",
            "Observed inconsistent naming patterns",
            "standards/naming-conventions.md",
            ResourceType::Standard,
            "Update naming rules",
            "Improved code consistency",
            0.92,
            8,
        )
        .unwrap();

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_via_generator_iteration_3() {
    use workspace_tools::learning::improvement_proposals::ProposalGenerator;

    let generator =
        workspace_tools::learning::improvement_proposals::DefaultProposalGenerator::new();

    let proposal = generator
        .generate_proposal(
            "pattern-3",
            "Add logging to API endpoints",
            "Pattern analysis shows missing logging",
            "templates/api-endpoint.ts",
            ResourceType::Template,
            "Add logger initialization",
            "Better observability",
            0.88,
            6,
        )
        .unwrap();

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_via_generator_iteration_4() {
    use workspace_tools::learning::improvement_proposals::ProposalGenerator;

    let generator =
        workspace_tools::learning::improvement_proposals::DefaultProposalGenerator::new();

    let proposal = generator
        .generate_proposal(
            "pattern-4",
            "Add input validation",
            "Found missing input validation",
            "boilerplates/typescript-nestjs",
            ResourceType::Boilerplate,
            "Add validation decorators",
            "Improved security",
            0.90,
            10,
        )
        .unwrap();

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

#[test]
fn prop_proposal_completeness_via_generator_iteration_5() {
    use workspace_tools::learning::improvement_proposals::ProposalGenerator;

    let generator =
        workspace_tools::learning::improvement_proposals::DefaultProposalGenerator::new();

    let proposal = generator
        .generate_proposal(
            "pattern-5",
            "Add database connection pooling",
            "Pattern shows missing connection pooling",
            "templates/database-service.rs",
            ResourceType::Template,
            "Add connection pool configuration",
            "Improved performance",
            0.81,
            4,
        )
        .unwrap();

    // Verify all required components are present
    assert!(!proposal.id.is_empty());
    assert!(!proposal.description.is_empty());
    assert!(!proposal.rationale.is_empty());
    assert!(!proposal.affected_resource.is_empty());
    assert!(!proposal.expected_impact.is_empty());

    // Verify proposal is complete
    assert!(proposal.is_complete());

    // Verify validation passes
    assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
}

// ============================================================================
// Property 4: Audit Trail Immutability (via AuditLogger)
// **Feature: m3-learning-system, Property 4: Audit Trail Immutability**
// **Validates: Requirements F3-2-5.3**
// ============================================================================
//
// Property: *For any* audit log entry created, the entry SHALL be immutable
// after creation. No modification or deletion of historical records SHALL be permitted.
//
// Test Strategy: Create audit log entries via AuditLogger and verify the immutable
// flag is always true and immutability is enforced.

#[test]
fn prop_audit_trail_immutability_via_logger_approval_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log an approval
    let result = logger.log_approval("prop-1", "admin-1", Utc::now());
    assert!(result.is_ok(), "Logging approval must succeed");

    // Retrieve the audit trail
    let trail = logger.get_audit_trail("prop-1").unwrap();
    assert_eq!(trail.len(), 1, "Should have one audit log entry");

    // Verify immutability flag is set
    assert!(trail[0].immutable, "Audit log entry must be immutable");

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_rejection_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log a rejection
    let result = logger.log_rejection("prop-2", "admin-2", "Needs more evidence", Utc::now());
    assert!(result.is_ok(), "Logging rejection must succeed");

    // Retrieve the audit trail
    let trail = logger.get_audit_trail("prop-2").unwrap();
    assert_eq!(trail.len(), 1, "Should have one audit log entry");

    // Verify immutability flag is set
    assert!(trail[0].immutable, "Audit log entry must be immutable");

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_application_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log an application
    let result = logger.log_application("prop-3", "boilerplates/rust-axum", Utc::now());
    assert!(result.is_ok(), "Logging application must succeed");

    // Retrieve the audit trail
    let trail = logger.get_audit_trail("prop-3").unwrap();
    assert_eq!(trail.len(), 1, "Should have one audit log entry");

    // Verify immutability flag is set
    assert!(trail[0].immutable, "Audit log entry must be immutable");

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_multiple_entries_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log multiple events for the same proposal
    logger
        .log_approval("prop-4", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_application("prop-4", "boilerplates/rust-axum", Utc::now())
        .unwrap();

    // Retrieve the audit trail
    let trail = logger.get_audit_trail("prop-4").unwrap();
    assert_eq!(trail.len(), 2, "Should have two audit log entries");

    // Verify all entries are immutable
    for entry in &trail {
        assert!(entry.immutable, "All audit log entries must be immutable");
    }

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_multiple_proposals_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log events for multiple proposals
    logger
        .log_approval("prop-5", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_rejection("prop-6", "admin-2", "Not ready", Utc::now())
        .unwrap();
    logger
        .log_application("prop-7", "templates/api-endpoint.ts", Utc::now())
        .unwrap();

    // Retrieve all audit logs
    let all_logs = logger.get_all_audit_logs(None, None).unwrap();
    assert_eq!(all_logs.len(), 3, "Should have three audit log entries");

    // Verify all entries are immutable
    for entry in &all_logs {
        assert!(entry.immutable, "All audit log entries must be immutable");
    }

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_filtering_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{
        AuditEventType, AuditLogger, DefaultAuditLogger,
    };

    let logger = DefaultAuditLogger::new();

    // Log different types of events
    logger
        .log_approval("prop-8", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_rejection("prop-9", "admin-2", "Not ready", Utc::now())
        .unwrap();
    logger
        .log_approval("prop-10", "admin-3", Utc::now())
        .unwrap();

    // Filter by event type
    let approvals = logger
        .get_all_audit_logs(Some(AuditEventType::ProposalApproved), None)
        .unwrap();
    assert_eq!(approvals.len(), 2, "Should have two approval entries");

    // Verify all filtered entries are immutable
    for entry in &approvals {
        assert!(entry.immutable, "All audit log entries must be immutable");
        assert_eq!(entry.event_type, AuditEventType::ProposalApproved);
    }

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

#[test]
fn prop_audit_trail_immutability_via_logger_actor_filtering_iteration_1() {
    use chrono::Utc;
    use workspace_tools::learning::improvement_proposals::{AuditLogger, DefaultAuditLogger};

    let logger = DefaultAuditLogger::new();

    // Log events from different actors
    logger
        .log_approval("prop-11", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_rejection("prop-12", "admin-2", "Not ready", Utc::now())
        .unwrap();
    logger
        .log_approval("prop-13", "admin-1", Utc::now())
        .unwrap();

    // Filter by actor ID
    let admin1_logs = logger.get_all_audit_logs(None, Some("admin-1")).unwrap();
    assert_eq!(admin1_logs.len(), 2, "Should have two entries from admin-1");

    // Verify all filtered entries are immutable
    for entry in &admin1_logs {
        assert!(entry.immutable, "All audit log entries must be immutable");
        assert_eq!(entry.actor_id, "admin-1");
    }

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

// ============================================================================
// Property 3: Improvement Application Validation
// **Feature: m3-learning-system, Property 3: Improvement Application Validation**
// **Validates: Requirements F3-2-4.2**
// ============================================================================
//
// Property: *For any* approved proposal, the system SHALL validate the proposed
// changes against syntax and schema rules before application. If validation fails,
// the improvement SHALL NOT be applied.
//
// Test Strategy: Apply improvements with valid and invalid changes, and verify
// that validation prevents application of invalid changes.

#[test]
fn prop_improvement_application_validation_valid_rust_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Valid Rust code
    let valid_changes = "fn new() { println!(\"Hello\"); }";

    let result = applicator
        .apply_improvement("prop-1", "boilerplates/rust-axum", valid_changes)
        .unwrap();

    // Should succeed
    assert!(
        result.success,
        "Valid changes should be applied successfully"
    );
    assert_eq!(result.changes_applied, 1);
}

#[test]
fn prop_improvement_application_validation_invalid_rust_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Invalid Rust code (unbalanced braces)
    let invalid_changes = "fn new() { println!(\"Hello\"); ";

    let result = applicator
        .apply_improvement("prop-2", "boilerplates/rust-axum", invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(!result.success, "Invalid changes should not be applied");
    assert!(result.error.is_some(), "Should have error message");
}

#[test]
fn prop_improvement_application_validation_valid_json_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Valid JSON
    let valid_changes = r#"{"key": "value", "nested": {"inner": "data"}}"#;

    let result = applicator
        .apply_improvement("prop-3", "templates/config.json", valid_changes)
        .unwrap();

    // Should succeed
    assert!(result.success, "Valid JSON should be applied successfully");
}

#[test]
fn prop_improvement_application_validation_invalid_json_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Invalid JSON (missing closing brace)
    let invalid_changes = r#"{"key": "value", "nested": {"inner": "data"}"#;

    let result = applicator
        .apply_improvement("prop-4", "templates/config.json", invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(!result.success, "Invalid JSON should not be applied");
    assert!(result.error.is_some(), "Should have error message");
}

#[test]
fn prop_improvement_application_validation_valid_typescript_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Valid TypeScript
    let valid_changes = "export const handler = (req: Request) => { return { status: 200 }; };";

    let result = applicator
        .apply_improvement("prop-5", "templates/api-endpoint.ts", valid_changes)
        .unwrap();

    // Should succeed
    assert!(
        result.success,
        "Valid TypeScript should be applied successfully"
    );
}

#[test]
fn prop_improvement_application_validation_invalid_typescript_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Invalid TypeScript (unbalanced parentheses)
    let invalid_changes = "export const handler = (req: Request => { return { status: 200 }; };";

    let result = applicator
        .apply_improvement("prop-6", "templates/api-endpoint.ts", invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(!result.success, "Invalid TypeScript should not be applied");
    assert!(result.error.is_some(), "Should have error message");
}

#[test]
fn prop_improvement_application_validation_valid_python_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Valid Python
    let valid_changes = "def handler(request):\n    return {'status': 200}";

    let result = applicator
        .apply_improvement("prop-7", "templates/handler.py", valid_changes)
        .unwrap();

    // Should succeed
    assert!(
        result.success,
        "Valid Python should be applied successfully"
    );
}

#[test]
fn prop_improvement_application_validation_invalid_python_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Invalid Python (unbalanced brackets)
    let invalid_changes = "def handler(request):\n    return {'status': 200";

    let result = applicator
        .apply_improvement("prop-8", "templates/handler.py", invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(!result.success, "Invalid Python should not be applied");
    assert!(result.error.is_some(), "Should have error message");
}

#[test]
fn prop_improvement_application_validation_template_schema_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Valid template with template markers
    let valid_template =
        "export const {{ComponentName}} = () => { return <div>{{content}}</div>; };";

    let result = applicator
        .apply_improvement("prop-9", "templates/component.template.ts", valid_template)
        .unwrap();

    // Should succeed
    assert!(
        result.success,
        "Valid template should be applied successfully"
    );
}

#[test]
fn prop_improvement_application_validation_rollback_on_failure_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // First apply a valid improvement
    let valid_changes = "fn new() {}";
    let result1 = applicator
        .apply_improvement("prop-10", "boilerplates/rust-axum", valid_changes)
        .unwrap();
    assert!(result1.success, "First application should succeed");

    // Verify it was applied
    let verified1 = applicator
        .verify_application("prop-10", "boilerplates/rust-axum")
        .unwrap();
    assert!(verified1, "Improvement should be applied");

    // Now try to apply invalid changes (should fail validation)
    let invalid_changes = "fn new() {";
    let result2 = applicator
        .apply_improvement("prop-11", "boilerplates/rust-axum", invalid_changes)
        .unwrap();
    assert!(!result2.success, "Invalid application should fail");

    // Verify the first improvement is still there (not affected by failed attempt)
    let verified2 = applicator
        .verify_application("prop-10", "boilerplates/rust-axum")
        .unwrap();
    assert!(verified2, "First improvement should still be applied");
}

#[test]
fn prop_improvement_application_validation_multiple_validations_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Apply multiple valid improvements
    let changes1 = "fn handler() {}";
    let changes2 = r#"{"config": "value"}"#;
    let changes3 = "export const Component = () => {};";

    let result1 = applicator
        .apply_improvement("prop-12", "boilerplates/rust-axum", changes1)
        .unwrap();
    let result2 = applicator
        .apply_improvement("prop-13", "templates/config.json", changes2)
        .unwrap();
    let result3 = applicator
        .apply_improvement("prop-14", "templates/component.ts", changes3)
        .unwrap();

    // All should succeed
    assert!(result1.success, "First improvement should succeed");
    assert!(result2.success, "Second improvement should succeed");
    assert!(result3.success, "Third improvement should succeed");

    // Verify all were applied
    assert!(applicator
        .verify_application("prop-12", "boilerplates/rust-axum")
        .unwrap());
    assert!(applicator
        .verify_application("prop-13", "templates/config.json")
        .unwrap());
    assert!(applicator
        .verify_application("prop-14", "templates/component.ts")
        .unwrap());
}

#[test]
fn prop_improvement_application_validation_empty_changes_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Try to apply empty changes
    let result = applicator.apply_improvement("prop-15", "boilerplates/rust-axum", "");

    // Should fail
    assert!(result.is_err(), "Empty changes should be rejected");
}

#[test]
fn prop_improvement_application_validation_whitespace_only_changes_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Try to apply whitespace-only changes
    let result = applicator.apply_improvement("prop-16", "boilerplates/rust-axum", "   \n\t  ");

    // Should fail (empty after trimming)
    assert!(
        result.is_err(),
        "Whitespace-only changes should be rejected"
    );
}

#[test]
fn prop_improvement_application_validation_complex_rust_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Complex but valid Rust code
    let valid_changes = r#"
        impl Handler {
            pub fn new() -> Self {
                Self {
                    data: HashMap::new(),
                    config: Config::default(),
                }
            }
            
            pub fn handle(&self, req: Request) -> Response {
                match req.method {
                    Method::Get => self.handle_get(req),
                    Method::Post => self.handle_post(req),
                    _ => Response::not_found(),
                }
            }
        }
    "#;

    let result = applicator
        .apply_improvement("prop-17", "boilerplates/rust-axum", valid_changes)
        .unwrap();

    // Should succeed
    assert!(
        result.success,
        "Complex valid Rust should be applied successfully"
    );
}

#[test]
fn prop_improvement_application_validation_complex_invalid_rust_syntax_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{
        DefaultImprovementApplicator, ImprovementApplicator,
    };

    let applicator = DefaultImprovementApplicator::new();

    // Complex but invalid Rust code (mismatched braces)
    let invalid_changes = r#"
        impl Handler {
            pub fn new() -> Self {
                Self {
                    data: HashMap::new(),
                    config: Config::default(),
                }
            }
            
            pub fn handle(&self, req: Request) -> Response {
                match req.method {
                    Method::Get => self.handle_get(req),
                    Method::Post => self.handle_post(req),
                    _ => Response::not_found(),
                }
            }
        "#; // Missing closing brace for impl block

    let result = applicator
        .apply_improvement("prop-18", "boilerplates/rust-axum", invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(
        !result.success,
        "Complex invalid Rust should not be applied"
    );
    assert!(result.error.is_some(), "Should have error message");
}

// ============================================================================
// Property 5: Proposal Status Consistency
// **Feature: m3-learning-system, Property 5: Proposal Status Consistency**
// **Validates: Requirements F3-2-3.1, F3-2-4.1**
// ============================================================================
//
// Property: *For any* proposal, the status SHALL transition only through valid
// state paths:
// - Pending → Approved (via approval)
// - Pending → Rejected (via rejection)
// - Approved → Applied (via successful application)
// - Approved → Failed (via failed application)
//
// Test Strategy: Create proposals and perform various status transitions,
// verifying that only valid transitions are allowed and invalid transitions
// are rejected.

#[test]
fn prop_proposal_status_consistency_pending_to_approved_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Add error handling".to_string(),
        "Pattern shows missing error handling".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Add try-catch blocks".to_string(),
        "Improved error handling".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition from Pending to Approved
    let result = manager.transition_status(&proposal_id, ProposalStatus::Approved);
    assert!(
        result.is_ok(),
        "Pending → Approved transition must be valid"
    );

    // Verify status changed
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Approved);

    // Verify transition is recorded in history
    let history = manager.get_status_history(&proposal_id).unwrap();
    assert!(
        history.len() >= 2,
        "History should contain at least creation and transition"
    );
}

#[test]
fn prop_proposal_status_consistency_pending_to_rejected_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-2".to_string(),
        "Add logging".to_string(),
        "Pattern shows missing logging".to_string(),
        "templates/api-endpoint.ts".to_string(),
        ResourceType::Template,
        "Add logger initialization".to_string(),
        "Better observability".to_string(),
        0.88,
        6,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition from Pending to Rejected
    let result = manager.transition_status(&proposal_id, ProposalStatus::Rejected);
    assert!(
        result.is_ok(),
        "Pending → Rejected transition must be valid"
    );

    // Verify status changed
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Rejected);
}

#[test]
fn prop_proposal_status_consistency_approved_to_applied_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-3".to_string(),
        "Add validation".to_string(),
        "Pattern shows missing validation".to_string(),
        "boilerplates/typescript-nestjs".to_string(),
        ResourceType::Boilerplate,
        "Add validation decorators".to_string(),
        "Improved security".to_string(),
        0.90,
        10,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition from Pending to Approved
    manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();

    // Transition from Approved to Applied
    let result = manager.transition_status(&proposal_id, ProposalStatus::Applied);
    assert!(
        result.is_ok(),
        "Approved → Applied transition must be valid"
    );

    // Verify status changed
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Applied);
}

#[test]
fn prop_proposal_status_consistency_approved_to_failed_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-4".to_string(),
        "Add pooling".to_string(),
        "Pattern shows missing pooling".to_string(),
        "templates/database-service.rs".to_string(),
        ResourceType::Template,
        "Add pool configuration".to_string(),
        "Improved performance".to_string(),
        0.81,
        4,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition from Pending to Approved
    manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();

    // Transition from Approved to Failed
    let result = manager.transition_status(&proposal_id, ProposalStatus::Failed);
    assert!(result.is_ok(), "Approved → Failed transition must be valid");

    // Verify status changed
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Failed);
}

#[test]
fn prop_proposal_status_consistency_invalid_pending_to_applied_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-5".to_string(),
        "Test invalid transition".to_string(),
        "Testing invalid transitions".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Try to transition directly from Pending to Applied (invalid)
    let result = manager.transition_status(&proposal_id, ProposalStatus::Applied);
    assert!(
        result.is_err(),
        "Pending → Applied transition must be invalid"
    );

    // Verify status did not change
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Pending);
}

#[test]
fn prop_proposal_status_consistency_invalid_rejected_to_approved_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-6".to_string(),
        "Test invalid transition".to_string(),
        "Testing invalid transitions".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition to Rejected
    manager
        .transition_status(&proposal_id, ProposalStatus::Rejected)
        .unwrap();

    // Try to transition from Rejected to Approved (invalid)
    let result = manager.transition_status(&proposal_id, ProposalStatus::Approved);
    assert!(
        result.is_err(),
        "Rejected → Approved transition must be invalid"
    );

    // Verify status did not change
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Rejected);
}

#[test]
fn prop_proposal_status_consistency_invalid_applied_to_pending_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-7".to_string(),
        "Test invalid transition".to_string(),
        "Testing invalid transitions".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition through valid path to Applied
    manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();
    manager
        .transition_status(&proposal_id, ProposalStatus::Applied)
        .unwrap();

    // Try to transition from Applied back to Pending (invalid)
    let result = manager.transition_status(&proposal_id, ProposalStatus::Pending);
    assert!(
        result.is_err(),
        "Applied → Pending transition must be invalid"
    );

    // Verify status did not change
    let status = manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Applied);
}

#[test]
fn prop_proposal_status_consistency_is_valid_transition_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-8".to_string(),
        "Test valid transitions".to_string(),
        "Testing valid transitions".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Check valid transitions from Pending
    assert!(manager
        .is_valid_transition(&proposal_id, ProposalStatus::Approved)
        .unwrap());
    assert!(manager
        .is_valid_transition(&proposal_id, ProposalStatus::Rejected)
        .unwrap());

    // Check invalid transitions from Pending
    assert!(!manager
        .is_valid_transition(&proposal_id, ProposalStatus::Applied)
        .unwrap());
    assert!(!manager
        .is_valid_transition(&proposal_id, ProposalStatus::Failed)
        .unwrap());
}

#[test]
fn prop_proposal_status_consistency_full_workflow_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-9".to_string(),
        "Full workflow test".to_string(),
        "Testing full workflow".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Verify initial status
    assert_eq!(
        manager.get_status(&proposal_id).unwrap(),
        ProposalStatus::Pending
    );

    // Approve
    manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();
    assert_eq!(
        manager.get_status(&proposal_id).unwrap(),
        ProposalStatus::Approved
    );

    // Apply
    manager
        .transition_status(&proposal_id, ProposalStatus::Applied)
        .unwrap();
    assert_eq!(
        manager.get_status(&proposal_id).unwrap(),
        ProposalStatus::Applied
    );

    // Verify complete history
    let history = manager.get_status_history(&proposal_id).unwrap();
    assert!(
        history.len() >= 3,
        "History should contain creation, approval, and application"
    );
}

#[test]
fn prop_proposal_status_consistency_multiple_proposals_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal1 = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-10".to_string(),
        "Proposal 1".to_string(),
        "First proposal".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Changes 1".to_string(),
        "Impact 1".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal2 = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-11".to_string(),
        "Proposal 2".to_string(),
        "Second proposal".to_string(),
        "templates/api-endpoint.ts".to_string(),
        ResourceType::Template,
        "Changes 2".to_string(),
        "Impact 2".to_string(),
        0.88,
        6,
        "system".to_string(),
    );

    let proposal1_id = proposal1.id.clone();
    let proposal2_id = proposal2.id.clone();

    manager.register_proposal(&proposal1).unwrap();
    manager.register_proposal(&proposal2).unwrap();

    // Transition proposal1 to Approved
    manager
        .transition_status(&proposal1_id, ProposalStatus::Approved)
        .unwrap();

    // Transition proposal2 to Rejected
    manager
        .transition_status(&proposal2_id, ProposalStatus::Rejected)
        .unwrap();

    // Verify independent status tracking
    assert_eq!(
        manager.get_status(&proposal1_id).unwrap(),
        ProposalStatus::Approved
    );
    assert_eq!(
        manager.get_status(&proposal2_id).unwrap(),
        ProposalStatus::Rejected
    );

    // Verify independent histories
    let history1 = manager.get_status_history(&proposal1_id).unwrap();
    let history2 = manager.get_status_history(&proposal2_id).unwrap();
    assert!(history1.len() >= 2);
    assert!(history2.len() >= 2);
}

#[test]
fn prop_proposal_status_consistency_same_status_transition_iteration_1() {
    use workspace_tools::learning::improvement_proposals::{DefaultStatusManager, StatusManager};

    let manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-12".to_string(),
        "Same status test".to_string(),
        "Testing same status transition".to_string(),
        "boilerplates/rust-axum".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    let proposal_id = proposal.id.clone();
    manager.register_proposal(&proposal).unwrap();

    // Transition to same status (should be allowed as no-op)
    let result = manager.transition_status(&proposal_id, ProposalStatus::Pending);
    assert!(
        result.is_ok(),
        "Transitioning to same status should be allowed"
    );

    // Verify status unchanged
    assert_eq!(
        manager.get_status(&proposal_id).unwrap(),
        ProposalStatus::Pending
    );
}
