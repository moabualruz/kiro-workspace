//! Integration tests for disagreement resolution system
//!
//! Tests the complete disagreement detection, resolution, and logging workflow.

use workspace_tools::workflow::disagreement_resolution::{
    Authority, Disagreement, DisagreementApprovalDecision, DisagreementApprovalRequest,
    DisagreementDetector, DisagreementLogger, DisagreementResolver, DisagreementType,
};
use workspace_tools::workflow::message_protocol::{
    MessageConstraints, MessageType, ProtocolMessage,
};
use workspace_tools::workflow::WorkflowPhase;

#[test]
fn test_disagreement_detection_workspace_rule_violation() {
    let mut message = ProtocolMessage::from_ai(
        MessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Set up AI payload with recommendation that violates workspace rules
    if let Some(ref mut payload) = message.ai_payload {
        payload.recommendations =
            Some(vec!["Create implicit sharing between projects".to_string()]);
    }

    // Set up constraints with workspace rules
    let mut constraints = MessageConstraints::new();
    constraints.workspace_rules = Some(vec![
        "Explicit sharing only when requested".to_string(),
        "No implicit dependencies between projects".to_string(),
    ]);
    message.constraints = Some(constraints);

    let disagreements = DisagreementDetector::detect(&message);

    // Should detect at least one disagreement
    assert!(!disagreements.is_empty());
    assert_eq!(
        disagreements[0].disagreement_type,
        DisagreementType::WorkspaceRuleViolation
    );
}

#[test]
fn test_disagreement_detection_low_confidence() {
    let mut message = ProtocolMessage::from_ai(
        MessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Set up AI payload with low confidence
    if let Some(ref mut payload) = message.ai_payload {
        payload.confidence = Some(0.5); // Below 0.7 threshold
    }

    let disagreements = DisagreementDetector::detect(&message);

    // Should detect confidence issue
    assert!(!disagreements.is_empty());
    assert_eq!(
        disagreements[0].disagreement_type,
        DisagreementType::AssumptionMismatch
    );
}

#[test]
fn test_disagreement_detection_validation_errors() {
    let mut message = ProtocolMessage::from_ai(
        MessageType::ValidationResult,
        WorkflowPhase::Validation,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Set up AI payload with validation errors
    if let Some(ref mut payload) = message.ai_payload {
        payload.validation_errors = Some(vec![
            "Type mismatch in User entity".to_string(),
            "Missing required field: email".to_string(),
        ]);
    }

    let disagreements = DisagreementDetector::detect(&message);

    // Should detect validation conflict
    assert!(!disagreements.is_empty());
    assert_eq!(
        disagreements[0].disagreement_type,
        DisagreementType::ValidationConflict
    );
}

#[test]
fn test_disagreement_resolver_workspace_rule_violation() {
    let mut disagreement = Disagreement::new(
        DisagreementType::WorkspaceRuleViolation,
        WorkflowPhase::Analysis,
        "Recommendation violates workspace rule".to_string(),
        "Create implicit sharing".to_string(),
        "Explicit sharing only when requested".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::Automation);
    assert!(disagreement.is_resolved());
    assert!(disagreement.resolution.is_some());
    assert!(disagreement
        .resolution
        .as_ref()
        .unwrap()
        .contains("Automation wins"));
}

#[test]
fn test_disagreement_resolver_steering_rule_interpretation() {
    let mut disagreement = Disagreement::new(
        DisagreementType::SteeringRuleInterpretation,
        WorkflowPhase::Refinement,
        "Disagreement about steering rule interpretation".to_string(),
        "Use camelCase for variable names".to_string(),
        "Use snake_case for variable names".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::AI);
    assert!(disagreement.is_resolved());
    assert!(disagreement.resolution.is_some());
    assert!(disagreement
        .resolution
        .as_ref()
        .unwrap()
        .contains("AI wins"));
}

#[test]
fn test_disagreement_resolver_domain_logic() {
    let mut disagreement = Disagreement::new(
        DisagreementType::DomainLogic,
        WorkflowPhase::Refinement,
        "Disagreement about domain logic".to_string(),
        "User has many Orders".to_string(),
        "User has one Order".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::AI);
    assert!(disagreement.is_resolved());
}

#[test]
fn test_disagreement_resolver_technical_implementation() {
    let mut disagreement = Disagreement::new(
        DisagreementType::TechnicalImplementation,
        WorkflowPhase::Generation,
        "Disagreement about technical implementation".to_string(),
        "Use dynamic typing".to_string(),
        "Use static typing".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::Automation);
    assert!(disagreement.is_resolved());
}

#[test]
fn test_disagreement_resolver_assumption_mismatch() {
    let mut disagreement = Disagreement::new(
        DisagreementType::AssumptionMismatch,
        WorkflowPhase::Analysis,
        "Disagreement about assumptions".to_string(),
        "Assume multi-tenant architecture".to_string(),
        "Assume single-tenant architecture".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(!resolved); // Should require human approval
    assert_eq!(disagreement.authority, Authority::Human);
    assert!(disagreement.requires_human_approval);
}

#[test]
fn test_disagreement_resolver_recommendation_conflict() {
    let mut disagreement = Disagreement::new(
        DisagreementType::RecommendationConflict,
        WorkflowPhase::Refinement,
        "Disagreement about recommendations".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
    );

    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(!resolved); // Should require human approval
    assert_eq!(disagreement.authority, Authority::Human);
    assert!(disagreement.requires_human_approval);
}

#[test]
fn test_disagreement_resolver_validation_conflict() {
    let mut disagreement = Disagreement::new(
        DisagreementType::ValidationConflict,
        WorkflowPhase::Validation,
        "Disagreement about validation".to_string(),
        "Type mismatch detected".to_string(),
        "Type is correct".to_string(),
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
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended for simplicity".to_string(),
        vec!["architect@example.com".to_string()],
    );

    assert_eq!(request.disagreement_id, "disagreement-1");
    assert!(!request.all_approved);
    assert_eq!(request.pending_approvers().len(), 1);
    assert!(!request.is_resolved());
}

#[test]
fn test_approval_request_single_approver() {
    let mut request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended".to_string(),
        vec!["architect@example.com".to_string()],
    );

    // Approve
    let approved = request.approve("architect@example.com".to_string(), None);

    assert!(approved);
    assert!(request.all_approved);
    assert!(request.is_resolved());
    assert_eq!(request.pending_approvers().len(), 0);
}

#[test]
fn test_approval_request_multiple_approvers() {
    let mut request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended".to_string(),
        vec![
            "architect@example.com".to_string(),
            "developer@example.com".to_string(),
        ],
    );

    // First approval
    request.approve("architect@example.com".to_string(), None);
    assert!(!request.all_approved);
    assert_eq!(request.pending_approvers().len(), 1);

    // Second approval
    request.approve("developer@example.com".to_string(), None);
    assert!(request.all_approved);
    assert!(request.is_resolved());
    assert_eq!(request.pending_approvers().len(), 0);
}

#[test]
fn test_approval_request_rejection() {
    let mut request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended".to_string(),
        vec!["architect@example.com".to_string()],
    );

    // Reject
    let rejected = request.reject(
        "architect@example.com".to_string(),
        "Need more analysis".to_string(),
    );

    assert!(rejected);
    assert!(!request.all_approved);
    assert!(request.is_resolved());
}

#[test]
fn test_approval_request_invalid_approver() {
    let mut request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended".to_string(),
        vec!["architect@example.com".to_string()],
    );

    // Try to approve with invalid approver
    let approved = request.approve("invalid@example.com".to_string(), None);

    assert!(!approved);
    assert!(!request.all_approved);
}

#[test]
fn test_approval_request_timeout() {
    let request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Decide between REST and GraphQL".to_string(),
        "Use REST API".to_string(),
        "Use GraphQL API".to_string(),
        "REST API recommended".to_string(),
        vec!["architect@example.com".to_string()],
    )
    .with_timeout(1); // 1 second timeout

    // Wait a bit
    std::thread::sleep(std::time::Duration::from_millis(100));

    // Should not be expired yet
    assert!(!request.is_expired());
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
    assert!(log.contains(&disagreement.id));
    assert!(log.contains("WorkspaceRuleViolation"));
    assert!(log.contains("Analysis")); // Phase displays as "Analysis" not "analysis"
}

#[test]
fn test_disagreement_logger_approval_request() {
    let request = DisagreementApprovalRequest::new(
        "disagreement-1".to_string(),
        "Test approval".to_string(),
        "Option A".to_string(),
        "Option B".to_string(),
        "Option A recommended".to_string(),
        vec!["architect@example.com".to_string()],
    );

    let log = DisagreementLogger::log_approval_request(&request);

    assert!(log.contains("Approval Request"));
    assert!(log.contains(&request.id));
    assert!(log.contains("disagreement-1"));
}

#[test]
fn test_disagreement_logger_approval_decision() {
    let decision = DisagreementApprovalDecision {
        approver: "architect@example.com".to_string(),
        approved: true,
        comment: Some("Looks good".to_string()),
        timestamp: chrono::Utc::now(),
    };

    let log = DisagreementLogger::log_approval_decision("request-1", &decision);

    assert!(log.contains("Approval Decision"));
    assert!(log.contains("request-1"));
    assert!(log.contains("APPROVED"));
    assert!(log.contains("Looks good"));
}

#[test]
fn test_disagreement_with_context() {
    let disagreement = Disagreement::new(
        DisagreementType::DomainLogic,
        WorkflowPhase::Refinement,
        "Test disagreement".to_string(),
        "AI position".to_string(),
        "Automation position".to_string(),
    )
    .with_context("project".to_string(), "my-api".to_string())
    .with_context("entity".to_string(), "User".to_string());

    assert_eq!(disagreement.context.len(), 2);
    assert_eq!(
        disagreement.context.get("project"),
        Some(&"my-api".to_string())
    );
    assert_eq!(
        disagreement.context.get("entity"),
        Some(&"User".to_string())
    );
}

#[test]
fn test_authority_ordering() {
    assert!(Authority::Automation > Authority::AI);
    assert!(Authority::AI > Authority::Human);
    assert!(Authority::Human > Authority::Unresolvable);
}

#[test]
fn test_complete_disagreement_workflow() {
    // 1. Detect disagreement
    let mut message = ProtocolMessage::from_ai(
        MessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    if let Some(ref mut payload) = message.ai_payload {
        payload.confidence = Some(0.5); // Low confidence
    }

    let disagreements = DisagreementDetector::detect(&message);
    assert!(!disagreements.is_empty());

    // 2. Resolve disagreement
    let mut disagreement = disagreements[0].clone();
    let resolved = DisagreementResolver::resolve(&mut disagreement);

    // Low confidence requires human approval
    assert!(!resolved);
    assert_eq!(disagreement.authority, Authority::Human);
    assert!(disagreement.requires_human_approval);

    // 3. Create approval request
    let mut approval_request = DisagreementApprovalRequest::new(
        disagreement.id.clone(),
        disagreement.description.clone(),
        disagreement.ai_position.clone(),
        disagreement.automation_position.clone(),
        "Recommend AI position".to_string(),
        vec!["developer@example.com".to_string()],
    );

    // 4. Log approval request
    let log = DisagreementLogger::log_approval_request(&approval_request);
    assert!(log.contains("Approval Request"));

    // 5. Get approval
    approval_request.approve(
        "developer@example.com".to_string(),
        Some("Approved".to_string()),
    );
    assert!(approval_request.all_approved);

    // 6. Log approval decision
    if let Some(decision) = approval_request.approvals.get("developer@example.com") {
        let log = DisagreementLogger::log_approval_decision(&approval_request.id, decision);
        assert!(log.contains("APPROVED"));
    }
}
