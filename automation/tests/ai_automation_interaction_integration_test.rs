//! Integration tests for AI-Automation interaction
//!
//! Tests the complete AI-Automation collaboration workflow including:
//! - Message protocol communication
//! - Phase handoffs between workflow phases
//! - Disagreement detection and resolution
//! - Context loading and application
//! - Requirements 20, 68, 69

use serde_json::json;
use std::fs;
use tempfile::TempDir;
use workspace_tools::workflow::{
    context::WorkflowContext as ContextWorkflowContext, AIPayload, Authority, AutomationPayload,
    ContextApplier, ContextLoader, ContextType, ContextValidator, DefaultContextApplier,
    DefaultContextValidator, Disagreement, DisagreementApprovalRequest, DisagreementDetector,
    DisagreementLogger, DisagreementResolver, DisagreementType, FileSystemContextLoader,
    MessageConstraints, MessageMetadata, MessageRouter, MessageValidator, ProtocolMessage,
    ProtocolMessageType, WorkflowPhase,
};

// ============================================================================
// MESSAGE PROTOCOL TESTS
// ============================================================================

/// Test AI → Automation message creation and validation
#[test]
fn test_ai_to_automation_message_protocol() {
    // Create AI analysis complete message
    let mut message = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Set AI payload with analysis results
    if let Some(ref mut payload) = message.ai_payload {
        payload.intent = Some("Add User entity with authentication".to_string());
        payload.domain_logic = Some("User has email, password, created_at".to_string());
        payload.confidence = Some(0.95);
        payload.assumptions = Some(vec![
            "Email is unique identifier".to_string(),
            "Password is hashed before storage".to_string(),
        ]);
    }

    // Validate message
    assert!(MessageValidator::validate(&message).is_ok());
    assert_eq!(message.message_type, ProtocolMessageType::AnalysisComplete);
    assert_eq!(message.phase, WorkflowPhase::Analysis);
    assert_eq!(message.metadata.sender, "AI");
    assert_eq!(message.metadata.receiver, "Automation");

    // Verify payload
    if let Some(payload) = &message.ai_payload {
        assert_eq!(
            payload.intent,
            Some("Add User entity with authentication".to_string())
        );
        assert_eq!(payload.confidence, Some(0.95));
        assert_eq!(payload.assumptions.as_ref().unwrap().len(), 2);
    }
}

/// Test Automation → AI message creation and validation
#[test]
fn test_automation_to_ai_message_protocol() {
    // Create Automation request analysis message
    let mut message = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestAnalysis,
        WorkflowPhase::Analysis,
        "Automation".to_string(),
        "AI".to_string(),
    );

    // Set Automation payload with developer input
    if let Some(ref mut payload) = message.automation_payload {
        payload.developer_input = Some("Create a User entity with email and password".to_string());
        payload.context = Some(json!({
            "project_id": "my-api",
            "technology_stack": "rust-axum",
            "database": "postgresql"
        }));
    }

    // Set constraints
    let mut constraints = MessageConstraints::new();
    constraints.workspace_rules = Some(vec![
        "Explicit sharing only when requested".to_string(),
        "No implicit dependencies between projects".to_string(),
    ]);
    message.constraints = Some(constraints);

    // Validate message
    assert!(MessageValidator::validate(&message).is_ok());
    assert_eq!(message.message_type, ProtocolMessageType::RequestAnalysis);
    assert_eq!(message.phase, WorkflowPhase::Analysis);

    // Verify payload
    if let Some(payload) = &message.automation_payload {
        assert!(payload.developer_input.is_some());
        assert!(payload.context.is_some());
    }

    // Verify constraints
    assert!(message.constraints.is_some());
    if let Some(constraints) = &message.constraints {
        assert_eq!(constraints.workspace_rules.as_ref().unwrap().len(), 2);
    }
}

/// Test message serialization and deserialization
#[test]
fn test_message_serialization_deserialization() {
    // Create original message
    let mut original = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    if let Some(ref mut payload) = original.ai_payload {
        payload.intent = Some("Add User entity".to_string());
        payload.confidence = Some(0.92);
    }

    // Serialize to JSON
    let json = original.to_json().expect("Failed to serialize");
    assert!(json.contains("analysis_complete"));
    assert!(json.contains("Add User entity"));

    // Deserialize from JSON
    let deserialized = ProtocolMessage::from_json(&json).expect("Failed to deserialize");

    // Verify deserialized message matches original
    assert_eq!(deserialized.message_type, original.message_type);
    assert_eq!(deserialized.phase, original.phase);
    assert_eq!(deserialized.metadata.sender, original.metadata.sender);
    assert_eq!(deserialized.metadata.receiver, original.metadata.receiver);

    if let Some(payload) = &deserialized.ai_payload {
        assert_eq!(payload.intent, Some("Add User entity".to_string()));
        assert_eq!(payload.confidence, Some(0.92));
    }
}

/// Test message validation with invalid confidence
#[test]
fn test_message_validation_invalid_confidence() {
    let mut message = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Set invalid confidence (> 1.0)
    if let Some(ref mut payload) = message.ai_payload {
        payload.confidence = Some(1.5);
    }

    // Validation should fail
    let result = MessageValidator::validate(&message);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(!errors.is_empty());
    assert!(errors[0].message.contains("Confidence"));
}

/// Test message validation with missing payload
#[test]
fn test_message_validation_missing_payload() {
    let mut message = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // Remove both payloads
    message.ai_payload = None;
    message.automation_payload = None;

    // Validation should fail
    let result = MessageValidator::validate(&message);
    assert!(result.is_err());
}

// ============================================================================
// PHASE HANDOFF TESTS
// ============================================================================

/// Test Analysis → Clarification phase handoff
#[test]
fn test_phase_handoff_analysis_to_clarification() {
    // AI completes analysis
    let mut analysis_message = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    if let Some(ref mut payload) = analysis_message.ai_payload {
        payload.intent = Some("Add User entity".to_string());
        payload.confidence = Some(0.65); // Below threshold, needs clarification
        payload.questions = Some(vec![
            "Should User have a phone number field?".to_string(),
            "Should User support multiple email addresses?".to_string(),
        ]);
    }

    // Automation receives analysis and requests clarification
    let correlation_id = analysis_message.metadata.correlation_id.clone();
    let mut clarification_message = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestClarification,
        WorkflowPhase::Clarification,
        "Automation".to_string(),
        "AI".to_string(),
    );

    // Maintain correlation
    clarification_message.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = clarification_message.automation_payload {
        payload.clarification_answers = Some(
            vec![
                (
                    "Should User have a phone number field?".to_string(),
                    "No, email only".to_string(),
                ),
                (
                    "Should User support multiple email addresses?".to_string(),
                    "No, one email per user".to_string(),
                ),
            ]
            .into_iter()
            .collect(),
        );
    }

    // Verify phase transition
    assert_eq!(analysis_message.phase, WorkflowPhase::Analysis);
    assert_eq!(clarification_message.phase, WorkflowPhase::Clarification);
    assert_eq!(
        analysis_message.metadata.correlation_id,
        clarification_message.metadata.correlation_id
    );
}

/// Test Clarification → Refinement phase handoff
#[test]
fn test_phase_handoff_clarification_to_refinement() {
    // Automation sends clarification answers
    let mut clarification_message = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestClarification,
        WorkflowPhase::Clarification,
        "Automation".to_string(),
        "AI".to_string(),
    );

    let correlation_id = clarification_message.metadata.correlation_id.clone();

    if let Some(ref mut payload) = clarification_message.automation_payload {
        payload.clarification_answers = Some(
            vec![(
                "Should User have a phone number field?".to_string(),
                "No".to_string(),
            )]
            .into_iter()
            .collect(),
        );
    }

    // AI refines understanding based on answers
    let mut refinement_message = ProtocolMessage::from_ai(
        ProtocolMessageType::RefinementComplete,
        WorkflowPhase::Refinement,
        "AI".to_string(),
        "Automation".to_string(),
    );

    refinement_message.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = refinement_message.ai_payload {
        payload.domain_logic =
            Some("User has email (unique), password, created_at, updated_at".to_string());
        payload.confidence = Some(0.98);
        payload.assumptions = Some(vec![
            "Email is unique identifier".to_string(),
            "Password is hashed".to_string(),
        ]);
    }

    // Verify phase transition
    assert_eq!(clarification_message.phase, WorkflowPhase::Clarification);
    assert_eq!(refinement_message.phase, WorkflowPhase::Refinement);
    assert_eq!(
        clarification_message.metadata.correlation_id,
        refinement_message.metadata.correlation_id
    );
}

/// Test Refinement → Generation phase handoff
#[test]
fn test_phase_handoff_refinement_to_generation() {
    // AI completes refinement
    let mut refinement_message = ProtocolMessage::from_ai(
        ProtocolMessageType::RefinementComplete,
        WorkflowPhase::Refinement,
        "AI".to_string(),
        "Automation".to_string(),
    );

    let correlation_id = refinement_message.metadata.correlation_id.clone();

    if let Some(ref mut payload) = refinement_message.ai_payload {
        payload.domain_logic = Some("User entity with email, password, timestamps".to_string());
        payload.confidence = Some(0.98);
    }

    // Automation generates code
    let mut generation_message = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestValidation,
        WorkflowPhase::Generation,
        "Automation".to_string(),
        "AI".to_string(),
    );

    generation_message.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = generation_message.automation_payload {
        payload.generated_code = Some(
            "pub struct User {\n    pub id: i32,\n    pub email: String,\n    pub password: String,\n}".to_string()
        );
        payload.metadata = Some(json!({
            "entity_name": "User",
            "fields": ["id", "email", "password"]
        }));
    }

    // Verify phase transition
    assert_eq!(refinement_message.phase, WorkflowPhase::Refinement);
    assert_eq!(generation_message.phase, WorkflowPhase::Generation);
}

/// Test Generation → Validation phase handoff
#[test]
fn test_phase_handoff_generation_to_validation() {
    // Automation generates code
    let mut generation_message = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestValidation,
        WorkflowPhase::Generation,
        "Automation".to_string(),
        "AI".to_string(),
    );

    let correlation_id = generation_message.metadata.correlation_id.clone();

    if let Some(ref mut payload) = generation_message.automation_payload {
        payload.generated_code = Some("pub struct User { pub email: String }".to_string());
    }

    // AI validates generated code
    let mut validation_message = ProtocolMessage::from_ai(
        ProtocolMessageType::ValidationResult,
        WorkflowPhase::Validation,
        "AI".to_string(),
        "Automation".to_string(),
    );

    validation_message.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = validation_message.ai_payload {
        payload.validation_errors = Some(vec![]);
        payload.validation_warnings = Some(vec!["Consider adding password field".to_string()]);
        payload.recommendations = Some(vec!["Add password field for authentication".to_string()]);
    }

    // Verify phase transition
    assert_eq!(generation_message.phase, WorkflowPhase::Generation);
    assert_eq!(validation_message.phase, WorkflowPhase::Validation);
}

// ============================================================================
// DISAGREEMENT RESOLUTION TESTS
// ============================================================================

/// Test disagreement detection in message protocol
#[test]
fn test_disagreement_detection_in_protocol() {
    let mut message = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    // AI recommends implicit sharing (violates workspace rules)
    if let Some(ref mut payload) = message.ai_payload {
        payload.recommendations = Some(vec![
            "Create implicit sharing between User and Order entities".to_string(),
        ]);
    }

    // Set workspace rules
    let mut constraints = MessageConstraints::new();
    constraints.workspace_rules = Some(vec![
        "Explicit sharing only when requested".to_string(),
        "No implicit dependencies between projects".to_string(),
    ]);
    message.constraints = Some(constraints);

    // Detect disagreements
    let disagreements = DisagreementDetector::detect(&message);

    // Should detect workspace rule violation
    assert!(!disagreements.is_empty());
    assert_eq!(
        disagreements[0].disagreement_type,
        DisagreementType::WorkspaceRuleViolation
    );
}

/// Test disagreement resolution with authority model
#[test]
fn test_disagreement_resolution_with_authority() {
    // Create workspace rule violation disagreement
    let mut disagreement = Disagreement::new(
        DisagreementType::WorkspaceRuleViolation,
        WorkflowPhase::Analysis,
        "AI recommends implicit sharing".to_string(),
        "Create implicit sharing between entities".to_string(),
        "Explicit sharing only when requested".to_string(),
    );

    // Resolve using authority model
    let resolved = DisagreementResolver::resolve(&mut disagreement);

    // Automation should win for workspace rule violations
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

/// Test disagreement resolution for domain logic
#[test]
fn test_disagreement_resolution_domain_logic() {
    // Create domain logic disagreement
    let mut disagreement = Disagreement::new(
        DisagreementType::DomainLogic,
        WorkflowPhase::Refinement,
        "Disagreement about entity relationships".to_string(),
        "User has many Orders".to_string(),
        "User has one Order".to_string(),
    );

    // Resolve using authority model
    let resolved = DisagreementResolver::resolve(&mut disagreement);

    // AI should win for domain logic
    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::AI);
    assert!(disagreement.is_resolved());
    assert!(disagreement
        .resolution
        .as_ref()
        .unwrap()
        .contains("AI wins"));
}

/// Test disagreement requiring human approval
#[test]
fn test_disagreement_requiring_human_approval() {
    // Create assumption mismatch disagreement
    let mut disagreement = Disagreement::new(
        DisagreementType::AssumptionMismatch,
        WorkflowPhase::Analysis,
        "Disagreement about assumptions".to_string(),
        "Email is unique identifier".to_string(),
        "Email is not unique".to_string(),
    );

    // Resolve using authority model
    let resolved = DisagreementResolver::resolve(&mut disagreement);

    // Human approval required
    assert!(!resolved);
    assert_eq!(disagreement.authority, Authority::Human);
    assert!(disagreement.requires_human_approval);
}

/// Test disagreement approval workflow
#[test]
fn test_disagreement_approval_workflow() {
    // Create disagreement requiring approval
    let disagreement = Disagreement::new(
        DisagreementType::AssumptionMismatch,
        WorkflowPhase::Analysis,
        "Disagreement about assumptions".to_string(),
        "Email is unique identifier".to_string(),
        "Email is not unique".to_string(),
    );

    // Create approval request
    let mut approval_request = DisagreementApprovalRequest::new(
        disagreement.id.clone(),
        "Should email be unique identifier?".to_string(),
        "Email is unique identifier".to_string(),
        "Email is not unique".to_string(),
        "Email is unique identifier".to_string(),
        vec![
            "architect@example.com".to_string(),
            "developer@example.com".to_string(),
        ],
    );

    // Verify initial state
    assert!(!approval_request.all_approved);
    assert_eq!(approval_request.pending_approvers().len(), 2);

    // Architect approves
    approval_request.approve(
        "architect@example.com".to_string(),
        Some("Agreed".to_string()),
    );
    assert!(!approval_request.all_approved);
    assert_eq!(approval_request.pending_approvers().len(), 1);

    // Developer approves
    approval_request.approve("developer@example.com".to_string(), None);
    assert!(approval_request.all_approved);
    assert!(approval_request.is_resolved());
    assert_eq!(approval_request.pending_approvers().len(), 0);
}

/// Test disagreement logging
#[test]
fn test_disagreement_logging() {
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
    assert!(log.contains("Analysis"));
    assert!(log.contains(&disagreement.id));
}

// ============================================================================
// CONTEXT LOADING AND APPLICATION TESTS
// ============================================================================

/// Test context loading during workflow
#[test]
fn test_context_loading_during_workflow() {
    let temp_dir = TempDir::new().unwrap();

    // Create context directory structure
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    let domain_dir = temp_dir.path().join(".kiro/specs/project-1/context/domain");
    fs::create_dir_all(&business_dir).unwrap();
    fs::create_dir_all(&domain_dir).unwrap();

    // Create context files
    fs::write(
        business_dir.join("requirements.md"),
        "# Business Requirements\n\nUser authentication is required",
    )
    .unwrap();

    fs::write(
        domain_dir.join("glossary.md"),
        "# Domain Glossary\n\nUser: A person using the system",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Verify context loaded
    assert_eq!(all_context.len(), 2);
    assert!(all_context.contains_key(&ContextType::Business));
    assert!(all_context.contains_key(&ContextType::Domain));

    // Verify content
    let business_items = all_context.get(&ContextType::Business).unwrap();
    assert!(!business_items.is_empty());
    assert!(business_items[0].content.contains("Business Requirements"));
}

/// Test context validation during workflow
#[test]
fn test_context_validation_during_workflow() {
    let temp_dir = TempDir::new().unwrap();

    // Create context
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(
        business_dir.join("requirements.md"),
        "# Business Requirements\n\nUser authentication is required",
    )
    .unwrap();

    // Load and validate
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let items = loader
        .load_context("project-1", &ContextType::Business)
        .unwrap();

    let validator = DefaultContextValidator::default();
    let result = validator.validate(&items);

    // Verify validation
    assert!(result.is_valid);
    assert!(result.completeness_score > 0.0);
}

/// Test context application to workflow state
#[test]
fn test_context_application_to_workflow_state() {
    let temp_dir = TempDir::new().unwrap();

    // Create context
    let business_dir = temp_dir
        .path()
        .join(".kiro/specs/project-1/context/business");
    fs::create_dir_all(&business_dir).unwrap();
    fs::write(
        business_dir.join("requirements.md"),
        "# Business Requirements\n\nUser authentication is required",
    )
    .unwrap();

    // Load context
    let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
    let all_context = loader.load_all_context("project-1").unwrap();

    // Create workflow context
    let mut workflow_context =
        ContextWorkflowContext::new("project-1".to_string(), "analysis".to_string());
    for (context_type, items) in all_context {
        for item in items {
            workflow_context.add_item(context_type.clone(), item);
        }
    }

    // Apply to workflow state
    let applier = DefaultContextApplier::new();
    let mut workflow_state = json!({
        "phase": "analysis",
        "constraints": []
    });

    let result = applier.apply_to_workflow(&workflow_context, &mut workflow_state);
    assert!(result.is_ok());

    // Verify context was applied
    assert!(workflow_state.get("constraints").is_some());
}

// ============================================================================
// END-TO-END WORKFLOW TESTS
// ============================================================================

/// Test complete AI-Automation workflow from Analysis to Validation
#[test]
fn test_complete_ai_automation_workflow() {
    // Phase 1: Analysis
    let mut analysis_msg = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    let correlation_id = analysis_msg.metadata.correlation_id.clone();

    if let Some(ref mut payload) = analysis_msg.ai_payload {
        payload.intent = Some("Add User entity".to_string());
        payload.confidence = Some(0.95);
    }

    assert!(MessageValidator::validate(&analysis_msg).is_ok());

    // Phase 2: Refinement
    let mut refinement_msg = ProtocolMessage::from_ai(
        ProtocolMessageType::RefinementComplete,
        WorkflowPhase::Refinement,
        "AI".to_string(),
        "Automation".to_string(),
    );

    refinement_msg.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = refinement_msg.ai_payload {
        payload.domain_logic = Some("User with email, password, timestamps".to_string());
        payload.confidence = Some(0.98);
    }

    assert!(MessageValidator::validate(&refinement_msg).is_ok());

    // Phase 3: Generation
    let mut generation_msg = ProtocolMessage::from_automation(
        ProtocolMessageType::RequestValidation,
        WorkflowPhase::Generation,
        "Automation".to_string(),
        "AI".to_string(),
    );

    generation_msg.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = generation_msg.automation_payload {
        payload.generated_code = Some("pub struct User { pub email: String }".to_string());
    }

    assert!(MessageValidator::validate(&generation_msg).is_ok());

    // Phase 4: Validation
    let mut validation_msg = ProtocolMessage::from_ai(
        ProtocolMessageType::ValidationResult,
        WorkflowPhase::Validation,
        "AI".to_string(),
        "Automation".to_string(),
    );

    validation_msg.metadata.correlation_id = correlation_id.clone();

    if let Some(ref mut payload) = validation_msg.ai_payload {
        payload.validation_errors = Some(vec![]);
        payload.validation_warnings = Some(vec![]);
    }

    assert!(MessageValidator::validate(&validation_msg).is_ok());

    // Verify workflow progression
    assert_eq!(analysis_msg.phase, WorkflowPhase::Analysis);
    assert_eq!(refinement_msg.phase, WorkflowPhase::Refinement);
    assert_eq!(generation_msg.phase, WorkflowPhase::Generation);
    assert_eq!(validation_msg.phase, WorkflowPhase::Validation);

    // Verify correlation IDs match
    assert_eq!(analysis_msg.metadata.correlation_id, correlation_id);
    assert_eq!(refinement_msg.metadata.correlation_id, correlation_id);
    assert_eq!(generation_msg.metadata.correlation_id, correlation_id);
    assert_eq!(validation_msg.metadata.correlation_id, correlation_id);
}

/// Test workflow with disagreement detection and resolution
#[test]
fn test_workflow_with_disagreement_detection_and_resolution() {
    // Create analysis message with recommendation that violates workspace rules
    let mut analysis_msg = ProtocolMessage::from_ai(
        ProtocolMessageType::AnalysisComplete,
        WorkflowPhase::Analysis,
        "AI".to_string(),
        "Automation".to_string(),
    );

    if let Some(ref mut payload) = analysis_msg.ai_payload {
        payload.recommendations = Some(vec![
            "Create implicit sharing between User and Order".to_string()
        ]);
    }

    // Set workspace rules
    let mut constraints = MessageConstraints::new();
    constraints.workspace_rules = Some(vec!["Explicit sharing only when requested".to_string()]);
    analysis_msg.constraints = Some(constraints);

    // Detect disagreements
    let disagreements = DisagreementDetector::detect(&analysis_msg);
    assert!(!disagreements.is_empty());

    // Resolve disagreement
    let mut disagreement = disagreements[0].clone();
    let resolved = DisagreementResolver::resolve(&mut disagreement);

    assert!(resolved);
    assert_eq!(disagreement.authority, Authority::Automation);
    assert!(disagreement.is_resolved());
}
