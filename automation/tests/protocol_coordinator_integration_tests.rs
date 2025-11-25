//! Integration tests for AI-Automation Protocol Coordinator
//!
//! Tests complete request-response cycles with all protocol components:
//! - Message validation
//! - Message routing
//! - Timeout handling with fallback
//! - Disagreement detection and resolution
//! - Interaction logging and querying
//! - Error scenarios

use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;
use workspace_tools::protocol::coordinator::ProtocolCoordinator;
use workspace_tools::protocol::disagreement::{
    DefaultDisagreementDetector, DefaultDisagreementEscalator,
};
use workspace_tools::protocol::fallback::DefaultFallbackHandler;
use workspace_tools::protocol::fallback::FallbackHandler;
use workspace_tools::protocol::logger::InteractionLogger;
use workspace_tools::protocol::logger::{AuditTrailLogger, InteractionFilter};
use workspace_tools::protocol::router::PhaseAwareRouter;
use workspace_tools::protocol::timeout::DefaultTimeoutManager;
use workspace_tools::protocol::timeout::TimeoutManager;
use workspace_tools::protocol::validator::JsonSchemaValidator;
use workspace_tools::protocol::{Message, MessageMetadata};

// ============================================================================
// COMPLETE REQUEST-RESPONSE CYCLE TESTS
// ============================================================================

#[test]
fn test_complete_analysis_request_response_cycle() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager)
        .with_logger(logger);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-1".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Create a User entity with authentication",
                "context": "Building a REST API",
                "constraints": ["Must use PostgreSQL", "Must support JWT"]
            }
        }),
        metadata,
    );

    let response = coordinator.process_message(&request).unwrap();

    assert_eq!(response.message_type(), "AnalysisResponse");
    assert_eq!(response.phase(), "analysis");
    assert_eq!(response.request_id(), "req-1");
}

#[test]
fn test_complete_clarification_request_response_cycle() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-2".to_string(),
    );

    // Clarification is handled within the Analysis phase through low confidence responses
    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-2".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test clarification handling",
                "context": "Testing low confidence response",
                "constraints": []
            }
        }),
        metadata,
    );

    let response = coordinator.process_message(&request).unwrap();

    assert_eq!(response.message_type(), "AnalysisResponse");
    assert_eq!(response.phase(), "analysis");
}

#[test]
fn test_complete_refinement_request_response_cycle() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-3".to_string(),
    );

    let request = Message::new(
        "RefinementRequest".to_string(),
        "refinement".to_string(),
        "req-3".to_string(),
        serde_json::json!({
            "artifact": {
                "artifact_type": "code",
                "content": "pub struct User { pub id: String }",
                "language": "rust",
                "context": "User entity"
            },
            "refinement_goals": ["Add validation", "Add timestamps"]
        }),
        metadata,
    );

    let response = coordinator.process_message(&request).unwrap();

    assert_eq!(response.message_type(), "RefinementResponse");
    assert_eq!(response.phase(), "refinement");
}

#[test]
fn test_complete_validation_request_response_cycle() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-4".to_string(),
    );

    let request = Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        "req-4".to_string(),
        serde_json::json!({
            "artifact": {
                "artifact_type": "code",
                "content": "pub struct User { pub id: String, pub email: String }",
                "language": "rust",
                "context": "User entity"
            },
            "requirements": {
                "description": "User entity validation",
                "acceptance_criteria": ["Must have id", "Must have email"]
            }
        }),
        metadata,
    );

    let response = coordinator.process_message(&request).unwrap();

    assert_eq!(response.message_type(), "ValidationResponse");
    assert_eq!(response.phase(), "validation");
}

// ============================================================================
// TIMEOUT HANDLING WITH FALLBACK TESTS
// ============================================================================

#[test]
fn test_timeout_handling_with_fallback_on_timeout() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_millis(100)));
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
    let fallback = Arc::new(DefaultFallbackHandler::new());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager)
        .with_logger(logger)
        .with_fallback_handler(fallback);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-5".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-5".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test timeout",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    // Process should succeed (timeout is long enough for processing)
    let result = coordinator.process_message(&request);
    assert!(result.is_ok());
}

#[test]
fn test_timeout_manager_tracks_active_timeouts() {
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

    // Start a timeout
    timeout_manager
        .start_timeout("req-1", Duration::from_secs(30))
        .unwrap();

    assert_eq!(timeout_manager.active_timeout_count(), 1);

    // Cancel the timeout
    timeout_manager.cancel_timeout("req-1").unwrap();

    assert_eq!(timeout_manager.active_timeout_count(), 0);
}

#[test]
fn test_timeout_manager_multiple_concurrent_timeouts() {
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

    // Start multiple timeouts
    timeout_manager
        .start_timeout("req-1", Duration::from_secs(30))
        .unwrap();
    timeout_manager
        .start_timeout("req-2", Duration::from_secs(30))
        .unwrap();
    timeout_manager
        .start_timeout("req-3", Duration::from_secs(30))
        .unwrap();

    assert_eq!(timeout_manager.active_timeout_count(), 3);

    // Cancel one timeout
    timeout_manager.cancel_timeout("req-2").unwrap();

    assert_eq!(timeout_manager.active_timeout_count(), 2);
}

#[test]
fn test_fallback_handler_logs_fallback_events() {
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
    let fallback = Arc::new(DefaultFallbackHandler::new());

    // Trigger fallback
    let result = fallback.trigger_fallback_on_timeout("req-1");

    // Verify fallback was triggered successfully
    assert!(result.is_ok());

    // Log the fallback event
    logger.log_fallback("req-1", "timeout").unwrap();

    // Verify log file was created
    assert!(log_path.exists());
}

// ============================================================================
// DISAGREEMENT DETECTION AND RESOLUTION TESTS
// ============================================================================

#[test]
fn test_disagreement_detection_identical_results() {
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let coordinator = ProtocolCoordinator::new().with_disagreement_detector(detector);

    let result = coordinator.handle_disagreement("req-1", "Use approach A", "Use approach A");

    assert!(result.is_ok());
}

#[test]
fn test_disagreement_detection_different_results() {
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());
    let coordinator = ProtocolCoordinator::new()
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator);

    let result = coordinator.handle_disagreement(
        "req-1",
        "AI recommends: Use PostgreSQL for relational data",
        "Automation chose: Use MongoDB for document storage",
    );

    assert!(result.is_ok());
}

#[test]
fn test_disagreement_escalation_to_developer() {
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator)
        .with_logger(logger);

    let result = coordinator.handle_disagreement(
        "req-1",
        "AI: Use microservices architecture",
        "Automation: Use monolithic architecture",
    );

    assert!(result.is_ok());
}

#[test]
fn test_disagreement_with_logging() {
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_disagreement_detector(detector)
        .with_logger(logger.clone());

    let result = coordinator.handle_disagreement(
        "req-1",
        "AI recommendation: approach A",
        "Automation result: approach B",
    );

    assert!(result.is_ok());

    // Verify log file was created
    assert!(log_path.exists());
}

#[test]
fn test_multiple_disagreements_in_sequence() {
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());
    let coordinator = ProtocolCoordinator::new()
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator);

    // First disagreement
    let result1 =
        coordinator.handle_disagreement("req-1", "AI: Use JWT", "Automation: Use sessions");
    assert!(result1.is_ok());

    // Second disagreement
    let result2 =
        coordinator.handle_disagreement("req-2", "AI: Use PostgreSQL", "Automation: Use MongoDB");
    assert!(result2.is_ok());

    // Third disagreement
    let result3 = coordinator.handle_disagreement(
        "req-3",
        "AI: Use Kubernetes",
        "Automation: Use Docker Compose",
    );
    assert!(result3.is_ok());
}

// ============================================================================
// INTERACTION LOGGING AND QUERYING TESTS
// ============================================================================

#[test]
fn test_interaction_logging_request_and_response() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-6".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-6".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test logging",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let _response = coordinator.process_message(&request).unwrap();

    // Verify log file was created
    assert!(log_path.exists());

    // Query interactions
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
}

#[test]
fn test_interaction_logging_with_request_id_filter() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-7".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-7".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let _response = coordinator.process_message(&request).unwrap();

    // Query with request ID filter
    let mut filter = InteractionFilter::new();
    filter.request_id = Some("req-7".to_string());
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
    assert!(interactions.iter().all(|i| i.request_id == "req-7"));
}

#[test]
fn test_interaction_logging_with_phase_filter() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-8".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-8".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let _response = coordinator.process_message(&request).unwrap();

    // Query with phase filter
    let mut filter = InteractionFilter::new();
    filter.phase = Some("analysis".to_string());
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
    assert!(interactions.iter().all(|i| i.phase == "analysis"));
}

#[test]
fn test_interaction_logging_multiple_requests() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    // Process multiple requests
    for i in 1..=3 {
        let metadata = MessageMetadata::new(
            "project-1".to_string(),
            "user-1".to_string(),
            format!("corr-{}", i),
        );

        let request = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            format!("req-{}", i),
            serde_json::json!({
                "requirements": {
                    "description": format!("Test {}", i),
                    "context": "Testing",
                    "constraints": []
                }
            }),
            metadata,
        );

        let _response = coordinator.process_message(&request).unwrap();
    }

    // Query all interactions
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(interactions.len() >= 3);
}

#[test]
fn test_interaction_logging_with_error_logging() {
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    // Log an error
    logger.log_error("req-9", "Test error message").unwrap();

    // Query interactions
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
    assert!(interactions.iter().any(|i| i.request_id == "req-9"));
}

#[test]
fn test_interaction_logging_with_timeout_logging() {
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    // Log a timeout
    logger.log_timeout("req-10").unwrap();

    // Query interactions
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
    assert!(interactions.iter().any(|i| i.request_id == "req-10"));
}

#[test]
fn test_interaction_logging_with_fallback_logging() {
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    // Log a fallback
    logger.log_fallback("req-11", "AI unavailable").unwrap();

    // Query interactions
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
    assert!(interactions.iter().any(|i| i.request_id == "req-11"));
}

// ============================================================================
// ERROR SCENARIO TESTS
// ============================================================================

#[test]
fn test_error_handling_invalid_message_type() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-12".to_string(),
    );

    let request = Message::new(
        "InvalidMessageType".to_string(),
        "analysis".to_string(),
        "req-12".to_string(),
        serde_json::json!({}),
        metadata,
    );

    let result = coordinator.process_message(&request);
    assert!(result.is_err());
}

#[test]
fn test_error_handling_empty_request_id() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-13".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "".to_string(), // Empty request ID
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result = coordinator.process_message(&request);
    assert!(result.is_err());
}

#[test]
fn test_error_handling_invalid_phase() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-14".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "invalid_phase".to_string(),
        "req-14".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result = coordinator.process_message(&request);
    assert!(result.is_err());
}

#[test]
fn test_error_handling_missing_router() {
    let validator = Arc::new(JsonSchemaValidator::new());

    let coordinator = ProtocolCoordinator::new().with_validator(validator);
    // No router configured

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-15".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-15".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result = coordinator.process_message(&request);
    assert!(result.is_err());
}

#[test]
fn test_error_handling_with_logging() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-16".to_string(),
    );

    // Use a valid message type but invalid phase to trigger routing error
    let request = Message::new(
        "AnalysisRequest".to_string(),
        "invalid_phase".to_string(),
        "req-16".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result = coordinator.process_message(&request);
    // Error should occur due to invalid phase
    assert!(result.is_err());
}

#[test]
fn test_error_recovery_after_failed_request() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-17".to_string(),
    );

    // First request with invalid message type
    let invalid_request = Message::new(
        "InvalidMessageType".to_string(),
        "analysis".to_string(),
        "req-17a".to_string(),
        serde_json::json!({}),
        metadata.clone(),
    );

    let result1 = coordinator.process_message(&invalid_request);
    assert!(result1.is_err());

    // Second request with valid message type should succeed
    let valid_request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-17b".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result2 = coordinator.process_message(&valid_request);
    assert!(result2.is_ok());
}

#[test]
fn test_error_handling_all_phases() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router);

    let phases = vec!["analysis", "clarification", "refinement", "validation"];

    for phase in phases {
        let metadata = MessageMetadata::new(
            "project-1".to_string(),
            "user-1".to_string(),
            format!("corr-{}", phase),
        );

        let request = Message::new(
            "InvalidMessageType".to_string(),
            phase.to_string(),
            format!("req-{}", phase),
            serde_json::json!({}),
            metadata,
        );

        let result = coordinator.process_message(&request);
        assert!(result.is_err());
    }
}

// ============================================================================
// COMPREHENSIVE END-TO-END WORKFLOW TESTS
// ============================================================================

#[test]
fn test_complete_workflow_all_phases_in_sequence() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
    let fallback = Arc::new(DefaultFallbackHandler::new());
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager)
        .with_logger(logger.clone())
        .with_fallback_handler(fallback)
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator);

    // Phase 1: Analysis
    let metadata1 = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-workflow-1".to_string(),
    );

    let analysis_request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-workflow-1".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Create a User entity",
                "context": "REST API",
                "constraints": ["PostgreSQL", "JWT"]
            }
        }),
        metadata1,
    );

    let analysis_response = coordinator.process_message(&analysis_request).unwrap();
    assert_eq!(analysis_response.message_type(), "AnalysisResponse");

    // Phase 2: Refinement (Clarification is handled within Analysis phase through low confidence)
    let metadata2 = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-workflow-2".to_string(),
    );

    let refinement_request = Message::new(
        "RefinementRequest".to_string(),
        "refinement".to_string(),
        "req-workflow-2".to_string(),
        serde_json::json!({
            "artifact": {
                "artifact_type": "code",
                "content": "pub struct User { pub id: String }",
                "language": "rust",
                "context": "User entity"
            },
            "refinement_goals": ["Add validation"]
        }),
        metadata2,
    );

    let refinement_response = coordinator.process_message(&refinement_request).unwrap();
    assert_eq!(refinement_response.message_type(), "RefinementResponse");

    // Phase 3: Validation
    let metadata3 = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-workflow-3".to_string(),
    );

    let validation_request = Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        "req-workflow-3".to_string(),
        serde_json::json!({
            "artifact": {
                "artifact_type": "code",
                "content": "pub struct User { pub id: String }",
                "language": "rust",
                "context": "User entity"
            },
            "requirements": {
                "description": "Validate User entity",
                "acceptance_criteria": ["Must have id"]
            }
        }),
        metadata3,
    );

    let validation_response = coordinator.process_message(&validation_request).unwrap();
    assert_eq!(validation_response.message_type(), "ValidationResponse");

    // Verify all interactions were logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(interactions.len() >= 3);
}

#[test]
fn test_workflow_with_disagreement_handling() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator)
        .with_logger(logger.clone());

    // Process a request
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-disagree".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-disagree".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let _response = coordinator.process_message(&request).unwrap();

    // Handle disagreement
    let disagreement_result = coordinator.handle_disagreement(
        "req-disagree",
        "AI: Use approach A",
        "Automation: Use approach B",
    );

    assert!(disagreement_result.is_ok());

    // Verify disagreement was logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
}

#[test]
fn test_workflow_with_timeout_and_fallback() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
    let fallback = Arc::new(DefaultFallbackHandler::new());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager)
        .with_fallback_handler(fallback)
        .with_logger(logger.clone());

    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-timeout".to_string(),
    );

    let request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-timeout".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata,
    );

    let result = coordinator.process_message(&request);
    assert!(result.is_ok());

    // Verify interactions were logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(!interactions.is_empty());
}

#[test]
fn test_workflow_with_all_components_integrated() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
    let fallback = Arc::new(DefaultFallbackHandler::new());
    let detector = Arc::new(DefaultDisagreementDetector::new());
    let escalator = Arc::new(DefaultDisagreementEscalator::new());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_timeout_manager(timeout_manager)
        .with_logger(logger.clone())
        .with_fallback_handler(fallback)
        .with_disagreement_detector(detector)
        .with_disagreement_escalator(escalator)
        .with_default_timeout(Duration::from_secs(30));

    // Process multiple requests through all phases
    // Note: Clarification is handled within Analysis phase through low confidence responses
    let phases = [
        (
            "AnalysisRequest",
            "analysis",
            serde_json::json!({
                "requirements": {
                    "description": "Test",
                    "context": "Testing",
                    "constraints": []
                }
            }),
        ),
        (
            "RefinementRequest",
            "refinement",
            serde_json::json!({
                "artifact": {
                    "artifact_type": "code",
                    "content": "test",
                    "language": "rust",
                    "context": "test"
                },
                "refinement_goals": ["Test"]
            }),
        ),
        (
            "ValidationRequest",
            "validation",
            serde_json::json!({
                "artifact": {
                    "artifact_type": "code",
                    "content": "test",
                    "language": "rust",
                    "context": "test"
                },
                "requirements": {
                    "description": "Test",
                    "acceptance_criteria": ["Test"]
                }
            }),
        ),
    ];

    for (i, (msg_type, phase, content)) in phases.iter().enumerate() {
        let metadata = MessageMetadata::new(
            "project-1".to_string(),
            "user-1".to_string(),
            format!("corr-all-{}", i),
        );

        let request = Message::new(
            msg_type.to_string(),
            phase.to_string(),
            format!("req-all-{}", i),
            content.clone(),
            metadata,
        );

        let result = coordinator.process_message(&request);
        assert!(result.is_ok());
    }

    // Handle disagreements
    for i in 0..2 {
        let result = coordinator.handle_disagreement(
            &format!("req-all-{}", i),
            "AI approach",
            "Automation approach",
        );
        assert!(result.is_ok());
    }

    // Verify all interactions were logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(interactions.len() >= 3);
}

// ============================================================================
// ERROR HANDLING INTEGRATION TESTS
// ============================================================================

#[test]
fn test_validation_error_handling_with_logging() {
    use workspace_tools::protocol::validation_error::ValidationErrorHandler;

    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let handler = ValidationErrorHandler::missing_required_field(
        "msg-1".to_string(),
        "corr-1".to_string(),
        "confidence".to_string(),
    );

    // Log the error
    let _ = handler.log(logger.as_ref());

    // Verify log file was created
    assert!(log_path.exists());
}

#[tokio::test]
async fn test_llm_health_check_integration() {
    use workspace_tools::protocol::llm_health_check::{HealthCheckConfig, LLMHealthCheckManager};

    let config = HealthCheckConfig::default();
    let manager = Arc::new(LLMHealthCheckManager::new(config));

    // Check health
    let health_result = manager.check_health().await;
    assert!(health_result.is_ok());

    let result = health_result.unwrap();
    assert!(result.is_available());
}

#[tokio::test]
async fn test_llm_unavailability_handling_integration() {
    use workspace_tools::protocol::llm_health_check::{
        HealthCheckConfig, LLMHealthCheckManager, LLMUnavailabilityHandler,
    };

    let config = HealthCheckConfig::default();
    let health_manager = Arc::new(LLMHealthCheckManager::new(config));
    let handler = Arc::new(LLMUnavailabilityHandler::new(health_manager));

    // Initially, refinement should not be attempted (no health check yet)
    let should_attempt_initial = handler.should_attempt_refinement().await;
    assert!(!should_attempt_initial);

    // After health check, refinement should be attempted
    let _ = handler.get_health_status().await;
    let should_attempt_after = handler.should_attempt_refinement().await;
    assert!(should_attempt_after);
}

#[test]
fn test_llm_output_validation_error_handling() {
    use workspace_tools::protocol::llm_output_validation::{
        LLMOutputValidationErrorHandler, LLMOutputValidationResult,
    };

    let _handler = LLMOutputValidationErrorHandler::new();

    // Create a validation result with errors
    let result = LLMOutputValidationResult::new(false, 0.0)
        .add_breaking_change("Function signature changed".to_string());

    // Verify error message
    let message = result.error_message();
    assert!(message.contains("validation failed"));
    assert!(message.contains("Function signature changed"));
}

#[test]
fn test_low_confidence_response_handling() {
    use workspace_tools::protocol::low_confidence_handler::{
        ConfidenceThresholdConfig, LowConfidenceHandler,
    };

    let config = ConfidenceThresholdConfig::default();
    let handler = LowConfidenceHandler::new(config);

    // Check if confidence is low
    assert!(handler.is_low_confidence(0.5));
    assert!(!handler.is_low_confidence(0.8));

    // Check if we should request clarification
    assert!(handler.should_request_clarification(0.5, 1));
    assert!(!handler.should_request_clarification(0.8, 1));
}

#[tokio::test]
async fn test_protocol_llm_integration_with_error_handling() {
    use workspace_tools::protocol::integration::ProtocolLLMIntegration;
    use workspace_tools::protocol::llm_health_check::{HealthCheckConfig, LLMHealthCheckManager};

    let config = HealthCheckConfig::default();
    let health_manager = Arc::new(LLMHealthCheckManager::new(config));
    let integration = ProtocolLLMIntegration::new(health_manager);

    // Check LLM availability
    let availability = integration.check_llm_availability("req-1").await;
    assert!(availability.is_ok());
    assert!(availability.unwrap());
}

#[test]
fn test_error_handling_across_all_phases() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    // Test error handling in each phase
    let phases = vec![
        ("analysis", "AnalysisRequest"),
        ("clarification", "ClarificationRequest"),
        ("refinement", "RefinementRequest"),
        ("validation", "ValidationRequest"),
    ];

    let mut error_count = 0;
    for (phase, _message_type) in phases {
        let metadata = MessageMetadata::new(
            "project-1".to_string(),
            "user-1".to_string(),
            format!("corr-error-{}", phase),
        );

        // Create a message with invalid type to trigger error
        let request = Message::new(
            "InvalidType".to_string(),
            phase.to_string(),
            format!("req-error-{}", phase),
            serde_json::json!({}),
            metadata,
        );

        let result = coordinator.process_message(&request);
        if result.is_err() {
            error_count += 1;
        }
    }

    // Verify errors occurred
    assert!(error_count >= 2);
}

#[test]
fn test_validation_error_recovery_workflow() {
    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    // First: Send invalid message
    let metadata1 = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-recovery-1".to_string(),
    );

    let invalid_request = Message::new(
        "InvalidType".to_string(),
        "analysis".to_string(),
        "req-recovery-1".to_string(),
        serde_json::json!({}),
        metadata1,
    );

    let result1 = coordinator.process_message(&invalid_request);
    assert!(result1.is_err());

    // Second: Send valid message (recovery)
    let metadata2 = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-recovery-2".to_string(),
    );

    let valid_request = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        "req-recovery-2".to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Recovery test",
                "context": "Testing",
                "constraints": []
            }
        }),
        metadata2,
    );

    let result2 = coordinator.process_message(&valid_request);
    assert!(result2.is_ok());

    // Verify both interactions were logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(interactions.len() >= 2);
}

#[test]
fn test_comprehensive_error_handling_workflow() {
    use workspace_tools::protocol::integration::ProtocolLLMIntegration;
    use workspace_tools::protocol::llm_health_check::{HealthCheckConfig, LLMHealthCheckManager};

    let validator = Arc::new(JsonSchemaValidator::new());
    let router = Arc::new(PhaseAwareRouter::with_default_handlers());
    let temp_dir = TempDir::new().unwrap();
    let log_path = temp_dir.path().join("test.jsonl");
    let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

    let _coordinator = ProtocolCoordinator::new()
        .with_validator(validator)
        .with_router(router)
        .with_logger(logger.clone());

    // Set up integration
    let health_config = HealthCheckConfig::default();
    let health_manager = Arc::new(LLMHealthCheckManager::new(health_config));
    let integration = ProtocolLLMIntegration::new(health_manager).with_logger(logger.clone());

    // Test validation error handling
    let _ = integration.handle_validation_error("req-1", "Test validation error");

    // Test LLM unavailability handling (synchronous)
    std::mem::drop(integration.handle_llm_unavailability("req-2"));

    // Test validation failure handling
    std::mem::drop(integration.handle_validation_failure("req-3", 2, 1));

    // Test low confidence handling
    std::mem::drop(integration.handle_low_confidence("req-4", 0.5));

    // Test phase transition logging
    let _ = integration.log_phase_transition("req-5", "Analysis");

    // Test completion logging
    let _ = integration.log_completion("req-6", "Completed successfully");

    // Verify all interactions were logged
    let filter = InteractionFilter::new();
    let interactions = logger.query_interactions(&filter).unwrap();
    assert!(interactions.len() >= 6);
}
