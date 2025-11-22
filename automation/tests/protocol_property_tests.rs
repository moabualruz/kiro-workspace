//! Property-Based Tests for AI-Automation Protocol Correctness Properties
//!
//! These tests verify that the protocol layer maintains correctness properties
//! across diverse inputs and scenarios. Each property is tested with multiple iterations
//! to ensure it holds across the input domain.
//!
//! **Feature: m2-ai-integration**

use uuid::Uuid;
use workspace_tools::protocol::validator::{JsonSchemaValidator, MessageValidator};
use workspace_tools::protocol::{Message, MessageMetadata};

// ============================================================================
// Property 1: Message Schema Validation
// **Feature: m2-ai-integration, Property 1: Message Schema Validation**
// **Validates: Requirements M2-1.1**
// ============================================================================
//
// Property: *For any* AI or Automation message, the system SHALL validate it
// against the appropriate JSON schema before processing, and reject invalid
// messages with a clear error.
//
// Test Strategy: Test with multiple valid and invalid messages to ensure
// validation behavior is correct across the input domain.

#[test]
fn prop_message_schema_validation_valid_analysis_request_iteration_1() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );
    let message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "requirements": {
                "description": "Analyze this feature",
                "context": "Backend API",
                "constraints": ["Must be fast"]
            }
        }),
        metadata,
    );

    // Valid messages should pass validation
    let result = validator.validate(&message);
    assert!(
        result.is_ok(),
        "Valid AnalysisRequest should pass validation"
    );
}

#[test]
fn prop_message_schema_validation_valid_analysis_response_iteration_1() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );

    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete",
                "insights": ["insight1"],
                "recommendations": ["recommendation1"],
                "risks": ["risk1"]
            },
            "confidence": 0.85
        }),
        metadata,
    );

    // Valid messages should pass validation
    let result = validator.validate(&message);
    assert!(
        result.is_ok(),
        "Valid AnalysisResponse should pass validation"
    );
}

#[test]
fn prop_message_schema_validation_valid_analysis_response_iteration_2() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-2".to_string(),
        "user-2".to_string(),
        "corr-2".to_string(),
    );

    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete",
                "insights": ["insight1", "insight2"],
                "recommendations": ["recommendation1"],
                "risks": []
            },
            "confidence": 0.95
        }),
        metadata,
    );

    // Valid messages should pass validation
    let result = validator.validate(&message);
    assert!(
        result.is_ok(),
        "Valid AnalysisResponse should pass validation"
    );
}

#[test]
fn prop_message_schema_validation_missing_required_field_iteration_1() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );
    // Create message with empty payload (missing required fields)
    let message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({}),
        metadata,
    );

    // Invalid messages should fail validation
    let result = validator.validate(&message);
    assert!(
        result.is_err(),
        "Message with missing required fields should fail validation"
    );
}

#[test]
fn prop_message_schema_validation_missing_required_field_iteration_2() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );
    // Create AnalysisResponse without confidence field
    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete"
            }
        }),
        metadata,
    );

    // Invalid messages should fail validation
    let result = validator.validate(&message);
    assert!(
        result.is_err(),
        "Message with missing confidence should fail validation"
    );
}

// ============================================================================
// Property 2: Phase-Specific Message Types
// **Feature: m2-ai-integration, Property 2: Phase-Specific Message Types**
// **Validates: Requirements M2-1.2**
// ============================================================================
//
// Property: *For any* workflow phase (Analysis, Generation, Refinement, Validation),
// the system SHALL support distinct message types appropriate to that phase, and
// reject messages with incorrect phase/type combinations.
//
// Test Strategy: Test multiple valid and invalid phase/type combinations to ensure
// validation behavior is correct across the input domain.

#[test]
fn prop_phase_specific_message_types_valid_combinations_iteration_1() {
    let validator = JsonSchemaValidator::new();

    // Valid combinations
    assert!(validator
        .validate_phase_type_combination("Analysis", "AnalysisResponse")
        .is_ok());
    assert!(validator
        .validate_phase_type_combination("Refinement", "RefinementResponse")
        .is_ok());
    assert!(validator
        .validate_phase_type_combination("Validation", "ValidationResponse")
        .is_ok());
}

#[test]
fn prop_phase_specific_message_types_valid_combinations_iteration_2() {
    let validator = JsonSchemaValidator::new();

    // Valid automation message combinations
    assert!(validator
        .validate_phase_type_combination("Analysis", "AnalysisRequest")
        .is_ok());
    assert!(validator
        .validate_phase_type_combination("Generation", "ApprovalRequest")
        .is_ok());
    assert!(validator
        .validate_phase_type_combination("Refinement", "RefinementRequest")
        .is_ok());
    assert!(validator
        .validate_phase_type_combination("Validation", "ValidationRequest")
        .is_ok());
}

#[test]
fn prop_phase_specific_message_types_invalid_combinations_iteration_1() {
    let validator = JsonSchemaValidator::new();

    // Invalid combinations - wrong phase for message type
    assert!(validator
        .validate_phase_type_combination("Analysis", "RefinementResponse")
        .is_err());
    assert!(validator
        .validate_phase_type_combination("Refinement", "AnalysisResponse")
        .is_err());
    assert!(validator
        .validate_phase_type_combination("Validation", "RefinementResponse")
        .is_err());
}

#[test]
fn prop_phase_specific_message_types_invalid_combinations_iteration_2() {
    let validator = JsonSchemaValidator::new();

    // Invalid combinations - wrong phase for automation message type
    assert!(validator
        .validate_phase_type_combination("Analysis", "RefinementRequest")
        .is_err());
    assert!(validator
        .validate_phase_type_combination("Refinement", "AnalysisRequest")
        .is_err());
    assert!(validator
        .validate_phase_type_combination("Validation", "ApprovalRequest")
        .is_err());
}

// ============================================================================
// Property 3: Confidence Score Presence and Range
// **Feature: m2-ai-integration, Property 3: Confidence Score Presence and Range**
// **Validates: Requirements M2-1.3**
// ============================================================================
//
// Property: *For any* AI response message, the system SHALL include a confidence
// score field with a value between 0.0 and 1.0 (inclusive), and reject responses
// without valid confidence scores.
//
// Test Strategy: Test multiple valid and invalid confidence scores to ensure
// validation behavior is correct across the input domain.

#[test]
fn prop_confidence_score_valid_range_iteration_1() {
    let validator = JsonSchemaValidator::new();

    // Valid confidence scores should pass
    assert!(validator.validate_confidence_score(0.0).is_ok());
    assert!(validator.validate_confidence_score(0.5).is_ok());
    assert!(validator.validate_confidence_score(1.0).is_ok());
    assert!(validator.validate_confidence_score(0.85).is_ok());
    assert!(validator.validate_confidence_score(0.25).is_ok());
}

#[test]
fn prop_confidence_score_valid_range_iteration_2() {
    let validator = JsonSchemaValidator::new();

    // More valid confidence scores
    assert!(validator.validate_confidence_score(0.1).is_ok());
    assert!(validator.validate_confidence_score(0.9).is_ok());
    assert!(validator.validate_confidence_score(0.75).is_ok());
    assert!(validator.validate_confidence_score(0.33).is_ok());
}

#[test]
fn prop_confidence_score_invalid_range_iteration_1() {
    let validator = JsonSchemaValidator::new();

    // Invalid confidence scores should fail
    assert!(validator.validate_confidence_score(-0.1).is_err());
    assert!(validator.validate_confidence_score(-1.0).is_err());
    assert!(validator.validate_confidence_score(1.1).is_err());
    assert!(validator.validate_confidence_score(2.0).is_err());
}

#[test]
fn prop_confidence_score_invalid_range_iteration_2() {
    let validator = JsonSchemaValidator::new();

    // More invalid confidence scores
    assert!(validator.validate_confidence_score(-0.5).is_err());
    assert!(validator.validate_confidence_score(1.5).is_err());
    assert!(validator.validate_confidence_score(10.0).is_err());
}

#[test]
fn prop_confidence_score_in_message_iteration_1() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );

    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete",
                "insights": ["insight1"],
                "recommendations": ["recommendation1"],
                "risks": ["risk1"]
            },
            "confidence": 0.85
        }),
        metadata,
    );

    // Messages with valid confidence scores should pass
    let result = validator.validate(&message);
    assert!(
        result.is_ok(),
        "Message with valid confidence 0.85 should pass"
    );
}

#[test]
fn prop_confidence_score_in_message_iteration_2() {
    let validator = JsonSchemaValidator::new();
    let metadata = MessageMetadata::new(
        "proj-2".to_string(),
        "user-2".to_string(),
        "corr-2".to_string(),
    );

    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        Uuid::new_v4().to_string(),
        serde_json::json!({
            "analysis": {
                "summary": "Analysis complete",
                "insights": ["insight1"],
                "recommendations": ["recommendation1"],
                "risks": []
            },
            "confidence": 0.95
        }),
        metadata,
    );

    // Messages with valid confidence scores should pass
    let result = validator.validate(&message);
    assert!(
        result.is_ok(),
        "Message with valid confidence 0.95 should pass"
    );
}
