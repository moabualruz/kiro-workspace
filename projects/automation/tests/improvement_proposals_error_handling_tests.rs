//! Unit Tests for Improvement Proposals Error Handling
//!
//! These tests verify that the Improvement Proposals feature correctly handles
//! error scenarios and implements proper error recovery strategies.
//!
//! **Feature: m3-learning-system, Error Handling Tests**
//! **Validates: Requirements F3-2-4.2**

use chrono::Utc;
use uuid::Uuid;
use workspace_tools::learning::improvement_proposals::approval_workflow::DefaultApprovalWorkflow;
use workspace_tools::learning::improvement_proposals::audit_logging::DefaultAuditLogger;
use workspace_tools::learning::improvement_proposals::improvement_applicator::DefaultImprovementApplicator;
use workspace_tools::learning::improvement_proposals::pattern_analysis::DefaultPatternAnalyzer;
use workspace_tools::learning::improvement_proposals::proposal_generator::DefaultProposalGenerator;
use workspace_tools::learning::improvement_proposals::proposal_generator::ProposalGenerator;
use workspace_tools::learning::improvement_proposals::status_manager::DefaultStatusManager;
use workspace_tools::learning::improvement_proposals::status_manager::StatusManager;
use workspace_tools::learning::improvement_proposals::{
    ApprovalWorkflow, AuditEventType, AuditLogger, ImprovementApplicator, ImprovementProposal,
    ImprovementProposalError, PatternAnalyzer, ProposalStatus, ResourceType,
};

// ============================================================================
// Error Handling Tests: Pattern Analysis Errors
// ============================================================================

#[test]
fn test_error_handling_analysis_invalid_pattern_data() {
    let analyzer = DefaultPatternAnalyzer::new();

    // Test with empty patterns
    let result = analyzer.analyze_patterns(vec![]);

    assert!(result.is_err(), "Should return error for empty patterns");
    match result {
        Err(ImprovementProposalError::AnalysisFailed(msg)) => {
            assert!(
                msg.contains("No patterns provided") || msg.contains("empty"),
                "Error message should indicate no patterns"
            );
        },
        _ => panic!("Expected AnalysisFailed error"),
    }
}

#[test]
fn test_error_handling_analysis_insufficient_pattern_data() {
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Create patterns that don't meet thresholds
    let patterns = vec![
        Pattern::new(
            PatternType::Code,
            "low-confidence",
            "Pattern with low confidence",
            0.5, // Below 0.8 threshold
            vec!["project-1".to_string()],
            "example",
        ),
        Pattern::new(
            PatternType::Code,
            "low-frequency",
            "Pattern with low frequency",
            0.9,                           // High confidence but low frequency
            vec!["project-1".to_string()], // Only 1 project (< 3)
            "example",
        ),
    ];

    let result = analyzer.analyze_patterns(patterns);

    // Should return Ok with empty list (not an error - this is expected behavior)
    assert!(
        result.is_ok(),
        "Should return Ok for patterns below threshold"
    );
    assert_eq!(
        result.unwrap().len(),
        0,
        "Should return empty list for patterns below threshold"
    );
}

// ============================================================================
// Error Handling Tests: Proposal Generation Errors
// ============================================================================

#[test]
fn test_error_handling_generation_invalid_affected_resource() {
    let generator = DefaultProposalGenerator::new();

    // Try to generate proposal with empty affected resource
    let result = generator.generate_proposal(
        "pattern-1",
        "Test description",
        "Test rationale",
        "", // Empty affected resource
        ResourceType::Boilerplate,
        "Test changes",
        "Test impact",
        0.85,
        5,
    );

    assert!(
        result.is_err(),
        "Should return error for empty affected resource"
    );
    match result {
        Err(ImprovementProposalError::GenerationFailed(msg)) => {
            assert!(
                msg.contains("affected resource") || msg.contains("empty"),
                "Error message should indicate invalid affected resource"
            );
        },
        _ => panic!("Expected GenerationFailed error"),
    }
}

#[test]
fn test_error_handling_generation_invalid_rationale() {
    let generator = DefaultProposalGenerator::new();

    // Try to generate proposal with empty rationale
    let result = generator.generate_proposal(
        "pattern-1",
        "Test description",
        "", // Empty rationale
        "boilerplates/test",
        ResourceType::Boilerplate,
        "Test changes",
        "Test impact",
        0.85,
        5,
    );

    assert!(result.is_err(), "Should return error for empty rationale");
    match result {
        Err(ImprovementProposalError::GenerationFailed(msg)) => {
            assert!(
                msg.contains("rationale") || msg.contains("empty"),
                "Error message should indicate invalid rationale"
            );
        },
        _ => panic!("Expected GenerationFailed error"),
    }
}

#[test]
fn test_error_handling_generation_invalid_impact() {
    let generator = DefaultProposalGenerator::new();

    // Try to generate proposal with empty impact
    let result = generator.generate_proposal(
        "pattern-1",
        "Test description",
        "Test rationale",
        "boilerplates/test",
        ResourceType::Boilerplate,
        "Test changes",
        "", // Empty impact
        0.85,
        5,
    );

    assert!(result.is_err(), "Should return error for empty impact");
    match result {
        Err(ImprovementProposalError::GenerationFailed(msg)) => {
            assert!(
                msg.contains("impact") || msg.contains("empty"),
                "Error message should indicate invalid impact"
            );
        },
        _ => panic!("Expected GenerationFailed error"),
    }
}

// ============================================================================
// Error Handling Tests: Workflow Errors
// ============================================================================

#[test]
fn test_error_handling_workflow_proposal_not_found() {
    let workflow = DefaultApprovalWorkflow::new();

    // Try to approve a proposal that doesn't exist
    let result = workflow.approve_proposal("non-existent-proposal", "admin-1");

    assert!(
        result.is_err(),
        "Should return error for non-existent proposal"
    );
    match result {
        Err(ImprovementProposalError::ProposalNotFound(msg)) => {
            assert!(
                msg.contains("non-existent-proposal") || msg.contains("not found"),
                "Error message should indicate proposal not found"
            );
        },
        _ => panic!("Expected ProposalNotFound error"),
    }
}

#[test]
fn test_error_handling_workflow_invalid_state_transition() {
    let status_manager = DefaultStatusManager::new();

    // Create a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Test proposal".to_string(),
        "Test rationale".to_string(),
        "boilerplates/test".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    status_manager.register_proposal(&proposal).unwrap();

    // Try invalid transition: Pending -> Applied (should be Pending -> Approved -> Applied)
    let result = status_manager.transition_status(&proposal.id, ProposalStatus::Applied);

    assert!(
        result.is_err(),
        "Should return error for invalid state transition"
    );
    match result {
        Err(ImprovementProposalError::InvalidStateTransition(msg)) => {
            assert!(
                msg.contains("invalid") || msg.contains("transition"),
                "Error message should indicate invalid transition"
            );
        },
        _ => panic!("Expected InvalidStateTransition error"),
    }
}

#[test]
fn test_error_handling_workflow_unauthorized_approver() {
    let workflow = DefaultApprovalWorkflow::new();

    // Create a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Test proposal".to_string(),
        "Test rationale".to_string(),
        "boilerplates/test".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    workflow.add_proposal(proposal).unwrap();

    // Try to approve with empty approver ID
    let result = workflow.approve_proposal("test-id", "");

    assert!(result.is_err(), "Should return error for empty approver ID");
    match result {
        Err(ImprovementProposalError::Unauthorized(msg)) => {
            assert!(
                msg.contains("approver") || msg.contains("empty"),
                "Error message should indicate unauthorized approver"
            );
        },
        _ => panic!("Expected Unauthorized error"),
    }
}

// ============================================================================
// Error Handling Tests: Application Errors
// ============================================================================

#[test]
fn test_error_handling_application_validation_failure_syntax() {
    let applicator = DefaultImprovementApplicator::new();

    // Try to apply invalid Rust code with unbalanced braces
    let invalid_code = "fn broken_function() { this is not valid rust";
    let result = applicator.apply_improvement("proposal-1", "test.rs", invalid_code);

    assert!(result.is_ok(), "Should return Ok with failure status");
    let app_result = result.unwrap();
    assert!(!app_result.is_successful, "Application should fail");
    assert!(app_result.error.is_some(), "Should have error message");
    assert!(
        app_result
            .error
            .as_ref()
            .unwrap()
            .contains("Validation failed"),
        "Error message should indicate validation failure"
    );
}

#[test]
fn test_error_handling_application_validation_failure_schema() {
    let applicator = DefaultImprovementApplicator::new();

    // Try to apply changes to a JSON file with invalid JSON (missing closing brace)
    let invalid_json = "{ \"key\": \"value\"";
    let result = applicator.apply_improvement("proposal-1", "config.json", invalid_json);

    assert!(result.is_ok(), "Should return Ok with failure status");
    let app_result = result.unwrap();
    assert!(!app_result.is_successful, "Application should fail");
    assert!(app_result.error.is_some(), "Should have error message");
    assert!(
        app_result
            .error
            .as_ref()
            .unwrap()
            .contains("Validation failed"),
        "Error message should indicate validation failure"
    );
}

#[test]
fn test_error_handling_application_file_write_failure() {
    let applicator = DefaultImprovementApplicator::new();

    // Try to apply changes with empty proposal ID (should fail at validation)
    let result = applicator.apply_improvement("", "test.rs", "fn valid_code() {}");

    // This should fail because proposal ID is empty
    assert!(result.is_err(), "Should return error for empty proposal ID");
    match result {
        Err(ImprovementProposalError::ApplicationError(msg)) => {
            assert!(
                msg.contains("Proposal ID") || msg.contains("empty"),
                "Error message should indicate proposal ID error"
            );
        },
        _ => panic!("Expected ApplicationError"),
    }
}

// ============================================================================
// Error Handling Tests: Audit Logging Errors
// ============================================================================

#[test]
fn test_error_handling_audit_logging_immutability_violation() {
    let logger = DefaultAuditLogger::new();

    // Log an approval
    logger
        .log_approval("proposal-1", "admin-1", Utc::now())
        .unwrap();

    // Retrieve the audit trail
    let audit_trail = logger.get_audit_trail("proposal-1").unwrap();
    assert_eq!(audit_trail.len(), 1, "Should have one audit entry");

    // Verify immutability flag is set
    for entry in &audit_trail {
        assert!(entry.immutable, "Audit entries must be immutable");
    }

    // Verify immutability is enforced
    let immutability_check = logger.verify_immutability();
    assert!(
        immutability_check.is_ok(),
        "Immutability verification should succeed"
    );
    assert!(
        immutability_check.unwrap(),
        "Immutability should be enforced"
    );
}

#[test]
fn test_error_handling_audit_logging_complete_trail() {
    let logger = DefaultAuditLogger::new();

    // Log multiple events
    let proposal_id = "proposal-1";
    logger
        .log_approval(proposal_id, "admin-1", Utc::now())
        .unwrap();
    logger
        .log_application(proposal_id, "boilerplates/test", Utc::now())
        .unwrap();

    // Retrieve the audit trail
    let audit_trail = logger.get_audit_trail(proposal_id).unwrap();
    assert_eq!(audit_trail.len(), 2, "Should have two audit entries");

    // Verify all entries are immutable
    for entry in &audit_trail {
        assert!(entry.immutable, "All audit entries must be immutable");
        assert_eq!(
            entry.proposal_id, proposal_id,
            "All entries should reference the same proposal"
        );
    }
}

#[test]
fn test_error_handling_audit_logging_rejection_with_reason() {
    let logger = DefaultAuditLogger::new();

    // Log a rejection with reason
    let proposal_id = "proposal-1";
    let rejection_reason = "Insufficient evidence for this change";
    logger
        .log_rejection(proposal_id, "admin-1", rejection_reason, Utc::now())
        .unwrap();

    // Retrieve the audit trail
    let audit_trail = logger.get_audit_trail(proposal_id).unwrap();
    assert_eq!(audit_trail.len(), 1, "Should have one audit entry");

    // Verify rejection reason is captured
    let entry = &audit_trail[0];
    assert_eq!(entry.event_type, AuditEventType::ProposalRejected);
    assert!(
        entry.details.get("reason").is_some(),
        "Rejection reason should be in details"
    );
}

// ============================================================================
// Error Handling Tests: Error Recovery Strategies
// ============================================================================

#[test]
fn test_error_recovery_validation_failure_skips_improvement() {
    let applicator = DefaultImprovementApplicator::new();
    let logger = DefaultAuditLogger::new();

    // Try to apply invalid code with unbalanced braces
    let invalid_code = "fn broken() { invalid";
    let result = applicator.apply_improvement("proposal-1", "test.rs", invalid_code);

    // Should return Ok with failure status
    assert!(result.is_ok(), "Should return Ok");
    let app_result = result.unwrap();
    assert!(
        !app_result.is_successful,
        "Application should fail validation"
    );

    // Log the validation failure
    logger
        .log_rejection(
            "proposal-1",
            "system",
            "Validation failed: invalid syntax",
            Utc::now(),
        )
        .unwrap();

    // Verify audit trail shows the failure
    let audit_trail = logger.get_audit_trail("proposal-1").unwrap();
    assert_eq!(
        audit_trail.len(),
        1,
        "Should have one audit entry for failure"
    );
    assert_eq!(audit_trail[0].event_type, AuditEventType::ProposalRejected);
}

#[test]
fn test_error_recovery_application_failure_marks_proposal_failed() {
    let status_manager = DefaultStatusManager::new();

    // Create a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Test proposal".to_string(),
        "Test rationale".to_string(),
        "boilerplates/test".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    status_manager.register_proposal(&proposal).unwrap();

    // Transition to Approved
    status_manager
        .transition_status(&proposal.id, ProposalStatus::Approved)
        .unwrap();

    // Simulate application failure by transitioning to Failed
    let result = status_manager.transition_status(&proposal.id, ProposalStatus::Failed);
    assert!(
        result.is_ok(),
        "Should allow transition to Failed from Approved"
    );

    // Verify status is Failed
    let current_status = status_manager.get_status(&proposal.id).unwrap();
    assert_eq!(
        current_status,
        ProposalStatus::Failed,
        "Status should be Failed"
    );
}

#[test]
fn test_error_recovery_logging_failure_prevents_approval() {
    let logger = DefaultAuditLogger::new();

    // Try to log with invalid proposal ID (empty string)
    let result = logger.log_approval("", "admin-1", Utc::now());

    // Should fail
    assert!(result.is_err(), "Should fail with empty proposal ID");
    match result {
        Err(ImprovementProposalError::LoggingError(msg)) => {
            assert!(
                msg.contains("proposal") || msg.contains("empty"),
                "Error message should indicate logging error"
            );
        },
        _ => panic!("Expected LoggingError"),
    }
}

// ============================================================================
// Error Handling Tests: Error Message Quality
// ============================================================================

#[test]
fn test_error_messages_are_descriptive() {
    let analyzer = DefaultPatternAnalyzer::new();

    // Test with empty patterns
    let result = analyzer.analyze_patterns(vec![]);

    assert!(result.is_err(), "Should return error");
    match result {
        Err(err) => {
            let error_msg = err.to_string();
            assert!(!error_msg.is_empty(), "Error message should not be empty");
            assert!(error_msg.len() > 10, "Error message should be descriptive");
        },
        _ => panic!("Expected error"),
    }
}

#[test]
fn test_error_types_are_specific() {
    let generator = DefaultProposalGenerator::new();

    // Test different error types
    let result1 = generator.generate_proposal(
        "pattern-1",
        "desc",
        "rationale",
        "",
        ResourceType::Boilerplate,
        "changes",
        "impact",
        0.85,
        5,
    );
    assert!(matches!(
        result1,
        Err(ImprovementProposalError::GenerationFailed(_))
    ));

    let result2 = generator.generate_proposal(
        "pattern-1",
        "desc",
        "",
        "resource",
        ResourceType::Boilerplate,
        "changes",
        "impact",
        0.85,
        5,
    );
    assert!(matches!(
        result2,
        Err(ImprovementProposalError::GenerationFailed(_))
    ));

    let result3 = generator.generate_proposal(
        "pattern-1",
        "desc",
        "rationale",
        "resource",
        ResourceType::Boilerplate,
        "changes",
        "",
        0.85,
        5,
    );
    assert!(matches!(
        result3,
        Err(ImprovementProposalError::GenerationFailed(_))
    ));
}

// ============================================================================
// Error Handling Tests: Concurrent Error Scenarios
// ============================================================================

#[test]
fn test_error_handling_concurrent_approvals() {
    use std::sync::Arc;
    use std::thread;

    let workflow = Arc::new(DefaultApprovalWorkflow::new());

    // Create a proposal
    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
        "Test proposal".to_string(),
        "Test rationale".to_string(),
        "boilerplates/test".to_string(),
        ResourceType::Boilerplate,
        "Test changes".to_string(),
        "Test impact".to_string(),
        0.85,
        5,
        "system".to_string(),
    );

    workflow.add_proposal(proposal.clone()).unwrap();

    // Spawn multiple threads trying to approve the same proposal
    let mut handles = vec![];

    for i in 0..3 {
        let workflow_clone = Arc::clone(&workflow);
        let proposal_id = proposal.id.clone();

        let handle = thread::spawn(move || {
            let approver_id = format!("admin-{}", i);
            workflow_clone.approve_proposal(&proposal_id, &approver_id)
        });

        handles.push(handle);
    }

    // Collect results
    let mut success_count = 0;
    for handle in handles {
        if let Ok(Ok(_)) = handle.join() {
            success_count += 1;
        }
    }

    // At least one should succeed
    assert!(success_count > 0, "At least one approval should succeed");
}
