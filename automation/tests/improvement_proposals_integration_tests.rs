//! Integration Tests for Improvement Proposals Feature
//!
//! These tests verify end-to-end workflows for the Improvement Proposals feature,
//! including:
//! - Complete workflow from pattern analysis to improvement application
//! - Interaction with Pattern Extraction component (M3-1)
//! - Interaction with storage components (boilerplates, templates, standards)
//! - Concurrent proposal approvals
//! - Audit trail consistency across all operations
//!
//! **Feature: m3-learning-system, Improvement Proposals Integration Tests**
//! **Validates: Requirements F3-2-1.1, F3-2-2.1, F3-2-3.1, F3-2-4.1, F3-2-5.1**

use chrono::Utc;
use uuid::Uuid;
use workspace_tools::learning::improvement_proposals::approval_workflow::DefaultApprovalWorkflow;
use workspace_tools::learning::improvement_proposals::audit_logging::DefaultAuditLogger;
use workspace_tools::learning::improvement_proposals::improvement_applicator::DefaultImprovementApplicator;
use workspace_tools::learning::improvement_proposals::pattern_analysis::DefaultPatternAnalyzer;
use workspace_tools::learning::improvement_proposals::status_manager::DefaultStatusManager;
use workspace_tools::learning::improvement_proposals::status_manager::StatusManager;
use workspace_tools::learning::improvement_proposals::{
    ApprovalDecision, ApprovalWorkflow, AuditEventType, AuditLogger, ImprovementApplicator,
    ImprovementProposal, PatternAnalyzer, ProposalStatus, ResourceType,
};

// ============================================================================
// Integration Test 1: Complete Workflow from Pattern Analysis to Application
// ============================================================================
//
// This test verifies the complete end-to-end workflow:
// 1. Analyze patterns from Pattern Extraction
// 2. Generate improvement proposals
// 3. Present proposals for approval
// 4. Record approval decision
// 5. Apply approved improvements
// 6. Verify audit trail consistency

#[test]
fn integration_complete_workflow_pattern_to_application() {
    // Step 1: Analyze patterns
    let analyzer = DefaultPatternAnalyzer::new();

    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let patterns = vec![Pattern::new(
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
    )];

    let proposals = analyzer.analyze_patterns(patterns).unwrap();
    assert_eq!(
        proposals.len(),
        1,
        "Should generate one proposal from pattern analysis"
    );

    let proposal = &proposals[0];
    assert!(
        proposal.is_complete(),
        "Generated proposal must be complete"
    );
    assert_eq!(
        proposal.status,
        ProposalStatus::Pending,
        "Proposal should start in Pending status"
    );

    // Step 2: Present proposal for approval
    let workflow = DefaultApprovalWorkflow::new();
    workflow.add_proposal(proposal.clone()).unwrap();

    let presentation = workflow.present_for_approval(&proposal.id).unwrap();
    assert!(
        !presentation.proposal.description.is_empty(),
        "Presentation should include description"
    );
    assert!(
        !presentation.proposal.rationale.is_empty(),
        "Presentation should include rationale"
    );

    // Step 3: Record approval decision
    let approval_record = workflow.approve_proposal(&proposal.id, "admin-1").unwrap();
    assert_eq!(approval_record.decision, ApprovalDecision::Approved);
    assert_eq!(approval_record.approver_id, "admin-1");
    assert!(approval_record.rejection_reason.is_none());

    // Step 4: Update proposal status
    let status_manager = DefaultStatusManager::new();
    status_manager.register_proposal(proposal).unwrap();
    status_manager
        .transition_status(&proposal.id, ProposalStatus::Approved)
        .unwrap();

    let current_status = status_manager.get_status(&proposal.id).unwrap();
    assert_eq!(current_status, ProposalStatus::Approved);

    // Step 5: Apply improvement
    let applicator = DefaultImprovementApplicator::new();
    // Use valid Rust code for the test with proper file extension
    let valid_changes = "fn handle_error() { println!(\"Error handled\"); }";
    let resource_with_ext = format!("{}.rs", proposal.affected_resource);
    let result = applicator
        .apply_improvement(&proposal.id, &resource_with_ext, valid_changes)
        .unwrap();

    assert!(
        result.is_successful,
        "Improvement application should succeed"
    );

    // Update status to Applied
    status_manager
        .transition_status(&proposal.id, ProposalStatus::Applied)
        .unwrap();
    let final_status = status_manager.get_status(&proposal.id).unwrap();
    assert_eq!(final_status, ProposalStatus::Applied);

    // Step 6: Verify audit trail
    let logger = DefaultAuditLogger::new();
    logger
        .log_approval(&proposal.id, "admin-1", Utc::now())
        .unwrap();
    logger
        .log_application(&proposal.id, &proposal.affected_resource, Utc::now())
        .unwrap();

    let audit_trail = logger.get_audit_trail(&proposal.id).unwrap();
    assert_eq!(audit_trail.len(), 2, "Should have two audit entries");

    for entry in &audit_trail {
        assert!(entry.immutable, "All audit entries must be immutable");
    }
}

// ============================================================================
// Integration Test 2: Interaction with Pattern Extraction Component
// ============================================================================
//
// This test verifies that the Improvement Proposals system correctly consumes
// patterns from the Pattern Extraction component (M3-1) and generates proposals.

#[test]
fn integration_pattern_extraction_interaction() {
    use workspace_tools::learning::pattern_analyzer::{Pattern, PatternType};

    let analyzer = DefaultPatternAnalyzer::new();

    // Simulate patterns from Pattern Extraction component
    let extracted_patterns = vec![
        Pattern::new(
            PatternType::Code,
            "logging-pattern",
            "Inconsistent logging patterns",
            0.88,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
                "project-4".to_string(),
            ],
            "logger initialization",
        ),
        Pattern::new(
            PatternType::Code,
            "validation-pattern",
            "Missing input validation",
            0.92,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
                "project-4".to_string(),
                "project-5".to_string(),
            ],
            "validation decorators",
        ),
        // This pattern should be filtered out (low confidence)
        Pattern::new(
            PatternType::Code,
            "low-confidence-pattern",
            "Low confidence pattern",
            0.5,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            "example",
        ),
    ];

    // Analyze patterns
    let proposals = analyzer.analyze_patterns(extracted_patterns).unwrap();

    // Should generate 2 proposals (filtering out low-confidence pattern)
    assert_eq!(
        proposals.len(),
        2,
        "Should generate proposals for high-confidence patterns only"
    );

    // Verify all generated proposals are complete
    for proposal in &proposals {
        assert!(proposal.is_complete(), "All proposals must be complete");
        assert!(
            proposal.pattern_confidence >= 0.8,
            "All proposals must have confidence >= 0.8"
        );
        assert!(
            proposal.pattern_frequency >= 3,
            "All proposals must have frequency >= 3"
        );
    }
}

// ============================================================================
// Integration Test 3: Interaction with Storage Components
// ============================================================================
//
// This test verifies that approved improvements are correctly applied to
// boilerplates, templates, and standards storage.

#[test]
fn integration_storage_component_interaction() {
    let applicator = DefaultImprovementApplicator::new();
    let logger = DefaultAuditLogger::new();

    // Test applying improvements to different resource types
    let test_cases = vec![
        (
            "prop-1",
            "boilerplates/rust-axum",
            ResourceType::Boilerplate,
            "fn new() {}",
        ),
        (
            "prop-2",
            "templates/api-endpoint.ts",
            ResourceType::Template,
            "export const handler = () => {};",
        ),
        (
            "prop-3",
            "standards/naming-conventions.md",
            ResourceType::Standard,
            "# Naming Conventions\n\nUse camelCase for variables",
        ),
    ];

    for (proposal_id, resource_path, _resource_type, changes) in test_cases {
        // Add file extension based on resource type
        let resource_with_ext = match _resource_type {
            ResourceType::Boilerplate => format!("{}.rs", resource_path),
            ResourceType::Template => format!("{}.ts", resource_path),
            ResourceType::Standard => format!("{}.md", resource_path),
        };

        // Apply improvement
        let result = applicator
            .apply_improvement(proposal_id, &resource_with_ext, changes)
            .unwrap();

        assert!(
            result.is_successful,
            "Improvement should be applied successfully"
        );

        // Verify application
        let verified = applicator
            .verify_application(proposal_id, &resource_with_ext)
            .unwrap();
        assert!(verified, "Improvement should be verified as applied");

        // Log application
        logger
            .log_application(proposal_id, &resource_with_ext, Utc::now())
            .unwrap();

        // Verify audit trail
        let trail = logger.get_audit_trail(proposal_id).unwrap();
        assert_eq!(trail.len(), 1, "Should have one audit entry");
        assert_eq!(trail[0].event_type, AuditEventType::ImprovementApplied);
    }
}

// ============================================================================
// Integration Test 4: Concurrent Proposal Approvals
// ============================================================================
//
// This test verifies that the system correctly handles concurrent approvals
// of multiple proposals without data corruption or race conditions.

#[test]
fn integration_concurrent_proposal_approvals() {
    use std::sync::Arc;
    use std::thread;

    let workflow = Arc::new(DefaultApprovalWorkflow::new());
    let status_manager = Arc::new(DefaultStatusManager::new());
    let logger = Arc::new(DefaultAuditLogger::new());

    // Create multiple proposals
    let proposals: Vec<_> = (0..5)
        .map(|i| {
            ImprovementProposal::new(
                Uuid::new_v4().to_string(),
                format!("pattern-{}", i),
                format!("Proposal {}", i),
                format!("Rationale for proposal {}", i),
                format!("boilerplates/resource-{}", i),
                ResourceType::Boilerplate,
                format!("Changes for proposal {}", i),
                format!("Impact for proposal {}", i),
                0.85 + (i as f64 * 0.01),
                5 + i,
                "system".to_string(),
            )
        })
        .collect();

    // Add proposals to workflow
    for proposal in &proposals {
        workflow.add_proposal(proposal.clone()).unwrap();
        status_manager.register_proposal(proposal).unwrap();
    }

    // Spawn threads to approve proposals concurrently
    let mut handles = vec![];

    for (i, proposal) in proposals.iter().enumerate() {
        let workflow_clone = Arc::clone(&workflow);
        let status_manager_clone = Arc::clone(&status_manager);
        let logger_clone = Arc::clone(&logger);
        let proposal_id = proposal.id.clone();

        let handle = thread::spawn(move || {
            let approver_id = format!("admin-{}", i);

            // Approve proposal
            let record = workflow_clone
                .approve_proposal(&proposal_id, &approver_id)
                .unwrap();

            assert_eq!(record.decision, ApprovalDecision::Approved);

            // Update status
            status_manager_clone
                .transition_status(&proposal_id, ProposalStatus::Approved)
                .unwrap();

            // Log approval
            logger_clone
                .log_approval(&proposal_id, &approver_id, Utc::now())
                .unwrap();

            (proposal_id, approver_id)
        });

        handles.push(handle);
    }

    // Wait for all threads to complete
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    assert_eq!(results.len(), 5, "All approvals should complete");

    // Verify all proposals were approved
    for (proposal_id, approver_id) in results {
        let status = status_manager.get_status(&proposal_id).unwrap();
        assert_eq!(status, ProposalStatus::Approved);

        let trail = logger.get_audit_trail(&proposal_id).unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].actor_id, approver_id);
    }
}

// ============================================================================
// Integration Test 5: Audit Trail Consistency
// ============================================================================
//
// This test verifies that the audit trail remains consistent and immutable
// across all operations (creation, approval, rejection, application).

#[test]
fn integration_audit_trail_consistency() {
    let logger = DefaultAuditLogger::new();
    let workflow = DefaultApprovalWorkflow::new();
    let status_manager = DefaultStatusManager::new();

    // Create a proposal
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

    // Log proposal creation
    logger
        .log_approval(&proposal_id, "system", Utc::now())
        .unwrap();

    // Approve proposal
    workflow.add_proposal(proposal.clone()).unwrap();
    let _approval_record = workflow.approve_proposal(&proposal_id, "admin-1").unwrap();
    logger
        .log_approval(&proposal_id, "admin-1", Utc::now())
        .unwrap();

    // Update status
    status_manager.register_proposal(&proposal).unwrap();
    status_manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();

    // Apply improvement
    logger
        .log_application(&proposal_id, &proposal.affected_resource, Utc::now())
        .unwrap();

    // Retrieve complete audit trail
    let trail = logger.get_audit_trail(&proposal_id).unwrap();

    // Verify trail consistency
    assert!(trail.len() >= 3, "Should have at least 3 audit entries");

    // Verify all entries are immutable
    for entry in &trail {
        assert!(entry.immutable, "All entries must be immutable");
        assert_eq!(entry.proposal_id, proposal_id);
    }

    // Verify entry types
    let event_types: Vec<_> = trail.iter().map(|e| &e.event_type).collect();
    assert!(
        event_types.contains(&&AuditEventType::ProposalApproved),
        "Should have approval event"
    );
    assert!(
        event_types.contains(&&AuditEventType::ImprovementApplied),
        "Should have application event"
    );

    // Verify immutability is enforced
    let is_immutable = logger.verify_immutability().unwrap();
    assert!(is_immutable, "All audit logs must be immutable");
}

// ============================================================================
// Integration Test 6: Rejection Workflow with Audit Trail
// ============================================================================
//
// This test verifies that rejected proposals are correctly recorded in the
// audit trail with rejection reasons.

#[test]
fn integration_rejection_workflow_audit_trail() {
    let logger = DefaultAuditLogger::new();
    let workflow = DefaultApprovalWorkflow::new();
    let status_manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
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

    // Add proposal to workflow
    workflow.add_proposal(proposal.clone()).unwrap();
    status_manager.register_proposal(&proposal).unwrap();

    // Reject proposal
    let rejection_reason = "Needs more evidence before applying";
    let rejection_record = workflow
        .reject_proposal(&proposal_id, "admin-2", rejection_reason)
        .unwrap();

    assert_eq!(rejection_record.decision, ApprovalDecision::Rejected);
    assert_eq!(
        rejection_record.rejection_reason,
        Some(rejection_reason.to_string())
    );

    // Update status
    status_manager
        .transition_status(&proposal_id, ProposalStatus::Rejected)
        .unwrap();

    // Log rejection
    logger
        .log_rejection(&proposal_id, "admin-2", rejection_reason, Utc::now())
        .unwrap();

    // Verify audit trail
    let trail = logger.get_audit_trail(&proposal_id).unwrap();
    assert_eq!(trail.len(), 1);
    assert_eq!(trail[0].event_type, AuditEventType::ProposalRejected);
    assert!(trail[0].immutable);

    // Verify status
    let status = status_manager.get_status(&proposal_id).unwrap();
    assert_eq!(status, ProposalStatus::Rejected);
}

// ============================================================================
// Integration Test 7: Validation Failure Handling
// ============================================================================
//
// This test verifies that validation failures are correctly handled and
// logged without corrupting the system state.

#[test]
fn integration_validation_failure_handling() {
    let applicator = DefaultImprovementApplicator::new();
    let _logger = DefaultAuditLogger::new();
    let status_manager = DefaultStatusManager::new();

    let proposal = ImprovementProposal::new(
        Uuid::new_v4().to_string(),
        "pattern-1".to_string(),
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
    status_manager.register_proposal(&proposal).unwrap();
    status_manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();

    // Try to apply invalid changes
    let invalid_changes = "export const handler = (req: Request => { return { status: 200 }; };";
    let result = applicator
        .apply_improvement(&proposal_id, &proposal.affected_resource, invalid_changes)
        .unwrap();

    // Should fail validation
    assert!(
        !result.is_successful,
        "Invalid changes should not be applied"
    );
    assert!(result.error.is_some(), "Should have error message");

    // Status should remain Approved (not changed to Failed)
    let status = status_manager.get_status(&proposal_id).unwrap();
    assert_eq!(
        status,
        ProposalStatus::Approved,
        "Status should not change on validation failure"
    );

    // Verify improvement was not applied
    let verified = applicator
        .verify_application(&proposal_id, &proposal.affected_resource)
        .unwrap();
    assert!(!verified, "Invalid improvement should not be applied");
}

// ============================================================================
// Integration Test 8: Multiple Proposals with Different Outcomes
// ============================================================================
//
// This test verifies that the system correctly handles multiple proposals
// with different outcomes (approved, rejected, applied, failed).

#[test]
fn integration_multiple_proposals_different_outcomes() {
    let workflow = DefaultApprovalWorkflow::new();
    let status_manager = DefaultStatusManager::new();
    let logger = DefaultAuditLogger::new();
    let applicator = DefaultImprovementApplicator::new();

    // Create proposals with different outcomes
    let proposals = vec![
        (
            "prop-1",
            "pattern-1",
            "Proposal 1",
            "boilerplates/rust-axum",
            "fn new() {}",
            "approved_and_applied",
        ),
        (
            "prop-2",
            "pattern-2",
            "Proposal 2",
            "templates/api-endpoint.ts",
            "export const handler = () => {};",
            "rejected",
        ),
        (
            "prop-3",
            "pattern-3",
            "Proposal 3",
            "boilerplates/rust-handler",
            "fn handler() { println!(\"test\"); ",
            "approved_but_failed",
        ),
    ];

    for (prop_id, pattern_id, description, resource, changes, outcome) in proposals {
        let proposal = ImprovementProposal::new(
            prop_id.to_string(),
            pattern_id.to_string(),
            description.to_string(),
            "Rationale".to_string(),
            resource.to_string(),
            ResourceType::Boilerplate,
            changes.to_string(),
            "Impact".to_string(),
            0.85,
            5,
            "system".to_string(),
        );

        workflow.add_proposal(proposal.clone()).unwrap();
        status_manager.register_proposal(&proposal).unwrap();

        match outcome {
            "approved_and_applied" => {
                // Approve and apply
                workflow.approve_proposal(prop_id, "admin-1").unwrap();
                status_manager
                    .transition_status(prop_id, ProposalStatus::Approved)
                    .unwrap();
                logger.log_approval(prop_id, "admin-1", Utc::now()).unwrap();

                let resource_with_ext = format!("{}.rs", resource);
                let result = applicator
                    .apply_improvement(prop_id, &resource_with_ext, changes)
                    .unwrap();
                assert!(result.is_successful);

                status_manager
                    .transition_status(prop_id, ProposalStatus::Applied)
                    .unwrap();
                logger
                    .log_application(prop_id, &resource_with_ext, Utc::now())
                    .unwrap();
            },
            "rejected" => {
                // Reject
                workflow
                    .reject_proposal(prop_id, "admin-2", "Not ready")
                    .unwrap();
                status_manager
                    .transition_status(prop_id, ProposalStatus::Rejected)
                    .unwrap();
                logger
                    .log_rejection(prop_id, "admin-2", "Not ready", Utc::now())
                    .unwrap();
            },
            "approved_but_failed" => {
                // Approve but fail application
                workflow.approve_proposal(prop_id, "admin-1").unwrap();
                status_manager
                    .transition_status(prop_id, ProposalStatus::Approved)
                    .unwrap();
                logger.log_approval(prop_id, "admin-1", Utc::now()).unwrap();

                // Try to apply invalid Rust changes (unbalanced braces)
                let invalid_changes = "fn handler() { println!(\"test\"); ";
                let resource_with_ext = format!("{}.rs", resource);
                let result = applicator
                    .apply_improvement(prop_id, &resource_with_ext, invalid_changes)
                    .unwrap();
                assert!(
                    !result.is_successful,
                    "Invalid Rust code should fail validation"
                );

                status_manager
                    .transition_status(prop_id, ProposalStatus::Failed)
                    .unwrap();
            },
            _ => panic!("Unknown outcome"),
        }
    }

    // Verify final states
    assert_eq!(
        status_manager.get_status("prop-1").unwrap(),
        ProposalStatus::Applied
    );
    assert_eq!(
        status_manager.get_status("prop-2").unwrap(),
        ProposalStatus::Rejected
    );
    assert_eq!(
        status_manager.get_status("prop-3").unwrap(),
        ProposalStatus::Failed
    );

    // Verify audit trails
    let trail1 = logger.get_audit_trail("prop-1").unwrap();
    assert!(
        trail1.len() >= 2,
        "Applied proposal should have multiple audit entries"
    );

    let trail2 = logger.get_audit_trail("prop-2").unwrap();
    assert_eq!(
        trail2.len(),
        1,
        "Rejected proposal should have one audit entry"
    );

    let trail3 = logger.get_audit_trail("prop-3").unwrap();
    assert!(
        !trail3.is_empty(),
        "Failed proposal should have audit entries"
    );
}

// ============================================================================
// Integration Test 9: Audit Trail Filtering and Retrieval
// ============================================================================
//
// This test verifies that audit logs can be correctly filtered and retrieved
// by event type and actor ID.

#[test]
fn integration_audit_trail_filtering() {
    let logger = DefaultAuditLogger::new();

    // Create multiple audit entries
    logger
        .log_approval("prop-1", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_rejection("prop-2", "admin-2", "Not ready", Utc::now())
        .unwrap();
    logger
        .log_approval("prop-3", "admin-1", Utc::now())
        .unwrap();
    logger
        .log_application("prop-4", "boilerplates/rust-axum", Utc::now())
        .unwrap();

    // Filter by event type
    let approvals = logger
        .get_all_audit_logs(Some(AuditEventType::ProposalApproved), None)
        .unwrap();
    assert_eq!(approvals.len(), 2, "Should have 2 approval entries");

    let rejections = logger
        .get_all_audit_logs(Some(AuditEventType::ProposalRejected), None)
        .unwrap();
    assert_eq!(rejections.len(), 1, "Should have 1 rejection entry");

    // Filter by actor ID
    let admin1_logs = logger.get_all_audit_logs(None, Some("admin-1")).unwrap();
    assert_eq!(admin1_logs.len(), 2, "Should have 2 entries from admin-1");

    let admin2_logs = logger.get_all_audit_logs(None, Some("admin-2")).unwrap();
    assert_eq!(admin2_logs.len(), 1, "Should have 1 entry from admin-2");

    // Verify all entries are immutable
    for entry in approvals
        .iter()
        .chain(rejections.iter())
        .chain(admin1_logs.iter())
    {
        assert!(entry.immutable, "All entries must be immutable");
    }
}

// ============================================================================
// Integration Test 10: Complete Workflow with Status History
// ============================================================================
//
// This test verifies that the complete status history is maintained
// throughout the proposal lifecycle.

#[test]
fn integration_complete_workflow_status_history() {
    let status_manager = DefaultStatusManager::new();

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
    status_manager.register_proposal(&proposal).unwrap();

    // Verify initial status
    let initial_status = status_manager.get_status(&proposal_id).unwrap();
    assert_eq!(initial_status, ProposalStatus::Pending);

    // Transition to Approved
    status_manager
        .transition_status(&proposal_id, ProposalStatus::Approved)
        .unwrap();
    let approved_status = status_manager.get_status(&proposal_id).unwrap();
    assert_eq!(approved_status, ProposalStatus::Approved);

    // Transition to Applied
    status_manager
        .transition_status(&proposal_id, ProposalStatus::Applied)
        .unwrap();
    let applied_status = status_manager.get_status(&proposal_id).unwrap();
    assert_eq!(applied_status, ProposalStatus::Applied);

    // Verify complete history
    let history = status_manager.get_status_history(&proposal_id).unwrap();
    assert!(
        history.len() >= 3,
        "History should contain at least 3 entries"
    );

    // Verify history order
    assert_eq!(
        history[0].to_status,
        ProposalStatus::Pending,
        "First status should be Pending"
    );
    assert_eq!(
        history[1].to_status,
        ProposalStatus::Approved,
        "Second status should be Approved"
    );
    assert_eq!(
        history[2].to_status,
        ProposalStatus::Applied,
        "Third status should be Applied"
    );
}
