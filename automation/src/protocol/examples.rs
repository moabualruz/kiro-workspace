//! Usage examples for AI-Automation Protocol
//!
//! This module contains comprehensive examples demonstrating how to use the protocol.
//! These examples are for documentation purposes and show best practices.

#![allow(dead_code)]

use crate::protocol::{
    Ambiguity, Analysis, AnalysisRequest, AnalysisRequirements, AnalysisResponse, Artifact,
    Clarification, ClarificationRequest, ClarificationResponse, ConfidenceScore, Message,
    MessageMetadata, RefinedArtifact, RefinementRequest, RefinementResponse, Validation,
    ValidationIssue, ValidationRequest, ValidationRequirements, ValidationResponse,
};
use uuid::Uuid;

/// Example: Creating an Analysis Request
///
/// This example shows how to create an analysis request message for the AI component
/// to analyze requirements and provide initial insights.
pub fn example_analysis_request() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );

    let analysis_req = AnalysisRequest {
        requirements: AnalysisRequirements {
            description: "Create a User entity with authentication".to_string(),
            context: "Building a REST API with Rust and Axum".to_string(),
            constraints: vec![
                "Must use PostgreSQL".to_string(),
                "Must support JWT tokens".to_string(),
                "Must validate email format".to_string(),
            ],
        },
    };

    Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        request_id,
        serde_json::to_value(&analysis_req).unwrap(),
        metadata,
    )
}

/// Example: Creating an Analysis Response
///
/// This example shows how to create an analysis response with confidence scoring.
pub fn example_analysis_response() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    )
    .with_processing_time(150)
    .with_model("gpt-4".to_string());

    let analysis_resp = AnalysisResponse {
        analysis: Analysis {
            summary: "User entity with email and password fields".to_string(),
            insights: vec![
                "Email should be unique".to_string(),
                "Password should be hashed with bcrypt".to_string(),
                "Consider adding created_at timestamp".to_string(),
            ],
            recommendations: vec![
                "Use bcrypt for password hashing".to_string(),
                "Add email validation using regex or validator crate".to_string(),
                "Implement proper error handling".to_string(),
            ],
            risks: vec![
                "Password storage security".to_string(),
                "Email uniqueness constraint".to_string(),
            ],
        },
        confidence: 0.95,
    };

    Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        request_id,
        serde_json::to_value(&analysis_resp).unwrap(),
        metadata,
    )
}

/// Example: Creating a Clarification Request
///
/// This example shows how to create a clarification request when requirements are ambiguous.
pub fn example_clarification_request() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-2".to_string(),
    );

    let clarification_req = ClarificationRequest {
        ambiguities: vec![
            Ambiguity {
                topic: "Authentication method".to_string(),
                description: "Should we use JWT or session-based auth?".to_string(),
                options: vec![
                    "JWT tokens (stateless)".to_string(),
                    "Session cookies (stateful)".to_string(),
                    "OAuth2 (third-party)".to_string(),
                ],
            },
            Ambiguity {
                topic: "Database choice".to_string(),
                description: "PostgreSQL or MongoDB?".to_string(),
                options: vec![
                    "PostgreSQL (relational)".to_string(),
                    "MongoDB (document)".to_string(),
                ],
            },
        ],
    };

    Message::new(
        "ClarificationRequest".to_string(),
        "clarification".to_string(),
        request_id,
        serde_json::to_value(&clarification_req).unwrap(),
        metadata,
    )
}

/// Example: Creating a Clarification Response
///
/// This example shows how to create a clarification response with resolutions.
pub fn example_clarification_response() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-2".to_string(),
    )
    .with_processing_time(200);

    let clarification_resp = ClarificationResponse {
        clarifications: vec![
            Clarification {
                topic: "Authentication method".to_string(),
                resolution: "JWT tokens".to_string(),
                rationale: "Stateless, scalable, and suitable for REST APIs. Easier to implement and test."
                    .to_string(),
            },
            Clarification {
                topic: "Database choice".to_string(),
                resolution: "PostgreSQL".to_string(),
                rationale: "ACID compliance and relational data model fit requirements. Better for structured data."
                    .to_string(),
            },
        ],
        confidence: 0.92,
    };

    Message::new(
        "ClarificationResponse".to_string(),
        "clarification".to_string(),
        request_id,
        serde_json::to_value(&clarification_resp).unwrap(),
        metadata,
    )
}

/// Example: Creating a Refinement Request
///
/// This example shows how to create a refinement request for improving generated code.
pub fn example_refinement_request() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-3".to_string(),
    );

    let code_artifact = Artifact {
        artifact_type: "code".to_string(),
        content: r#"
pub struct User {
    pub id: String,
    pub email: String,
    pub password: String,
}
        "#
        .to_string(),
        language: "rust".to_string(),
        context: "User entity for authentication".to_string(),
    };

    let refinement_req = RefinementRequest {
        artifact: code_artifact,
        refinement_goals: vec![
            "Add validation for email format".to_string(),
            "Add created_at timestamp".to_string(),
            "Add proper error handling".to_string(),
            "Add documentation comments".to_string(),
        ],
    };

    Message::new(
        "RefinementRequest".to_string(),
        "refinement".to_string(),
        request_id,
        serde_json::to_value(&refinement_req).unwrap(),
        metadata,
    )
}

/// Example: Creating a Refinement Response
///
/// This example shows how to create a refinement response with improved code.
pub fn example_refinement_response() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-3".to_string(),
    )
    .with_processing_time(300);

    let refined_artifact = RefinedArtifact {
        artifact_type: "code".to_string(),
        content: r#"
use chrono::{DateTime, Utc};
use validator::validate_email;

/// Represents a user in the system
#[derive(Debug, Clone)]
pub struct User {
    /// Unique identifier
    pub id: String,
    /// Email address (must be valid)
    pub email: String,
    /// Hashed password
    pub password: String,
    /// Account creation timestamp
    pub created_at: DateTime<Utc>,
}

impl User {
    /// Creates a new user with validation
    ///
    /// # Errors
    /// Returns an error if email format is invalid
    pub fn new(id: String, email: String, password: String) -> Result<Self, String> {
        if !validate_email(&email) {
            return Err("Invalid email format".to_string());
        }
        Ok(Self {
            id,
            email,
            password,
            created_at: Utc::now(),
        })
    }
}
        "#
        .to_string(),
        language: "rust".to_string(),
        changes: vec![
            "Added email validation".to_string(),
            "Added created_at timestamp".to_string(),
            "Added constructor with error handling".to_string(),
            "Added documentation comments".to_string(),
        ],
    };

    let refinement_resp = RefinementResponse {
        refined_artifact,
        confidence: 0.88,
    };

    Message::new(
        "RefinementResponse".to_string(),
        "refinement".to_string(),
        request_id,
        serde_json::to_value(&refinement_resp).unwrap(),
        metadata,
    )
}

/// Example: Creating a Validation Request
///
/// This example shows how to create a validation request to verify code against requirements.
pub fn example_validation_request() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-4".to_string(),
    );

    let code_artifact = Artifact {
        artifact_type: "code".to_string(),
        content: r#"
pub struct User {
    pub id: String,
    pub email: String,
    pub password: String,
}
        "#
        .to_string(),
        language: "rust".to_string(),
        context: "User entity".to_string(),
    };

    let validation_req = ValidationRequest {
        artifact: code_artifact,
        requirements: ValidationRequirements {
            description: "User entity must have id, email, and password".to_string(),
            acceptance_criteria: vec![
                "Must have id field".to_string(),
                "Must have email field".to_string(),
                "Must have password field".to_string(),
                "Must have validation logic".to_string(),
            ],
        },
    };

    Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_req).unwrap(),
        metadata,
    )
}

/// Example: Creating a Validation Response (Success)
///
/// This example shows how to create a validation response when validation passes.
pub fn example_validation_response_success() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-4".to_string(),
    )
    .with_processing_time(250);

    let validation_resp = ValidationResponse {
        validation: Validation {
            is_valid: true,
            issues: vec![],
            suggestions: vec![
                "Consider adding created_at timestamp".to_string(),
                "Consider adding email validation".to_string(),
            ],
        },
        confidence: 0.96,
    };

    Message::new(
        "ValidationResponse".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_resp).unwrap(),
        metadata,
    )
}

/// Example: Creating a Validation Response (With Errors)
///
/// This example shows how to create a validation response when validation fails.
pub fn example_validation_response_with_errors() -> Message {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-5".to_string(),
    )
    .with_processing_time(200);

    let validation_resp = ValidationResponse {
        validation: Validation {
            is_valid: false,
            issues: vec![
                ValidationIssue {
                    severity: "error".to_string(),
                    message: "Missing password field".to_string(),
                    location: "User struct".to_string(),
                },
                ValidationIssue {
                    severity: "warning".to_string(),
                    message: "No validation logic".to_string(),
                    location: "User struct".to_string(),
                },
            ],
            suggestions: vec![
                "Add password field to User struct".to_string(),
                "Add validation methods".to_string(),
            ],
        },
        confidence: 0.98,
    };

    Message::new(
        "ValidationResponse".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_resp).unwrap(),
        metadata,
    )
}

/// Example: Working with Confidence Scores
///
/// This example shows how to create and calculate confidence scores from factors.
pub fn example_confidence_scoring() -> ConfidenceScore {
    let mut confidence = ConfidenceScore::new(0.0, "Analysis confidence".to_string())
        .add_factor("requirement_clarity".to_string(), 0.4, 0.95)
        .add_factor("domain_knowledge".to_string(), 0.3, 0.90)
        .add_factor("context_completeness".to_string(), 0.3, 0.85);

    confidence.calculate_from_factors();
    confidence
}

/// Example: Creating Metadata with All Fields
///
/// This example shows how to create message metadata with all optional fields.
pub fn example_metadata_with_all_fields() -> MessageMetadata {
    MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    )
    .with_processing_time(500)
    .with_model("gpt-4-turbo".to_string())
    .with_version("1.0.0".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_analysis_request() {
        let msg = example_analysis_request();
        assert_eq!(msg.message_type(), "AnalysisRequest");
        assert_eq!(msg.phase(), "analysis");
    }

    #[test]
    fn test_example_analysis_response() {
        let msg = example_analysis_response();
        assert_eq!(msg.message_type(), "AnalysisResponse");
        assert_eq!(msg.phase(), "analysis");
    }

    #[test]
    fn test_example_clarification_request() {
        let msg = example_clarification_request();
        assert_eq!(msg.message_type(), "ClarificationRequest");
        assert_eq!(msg.phase(), "clarification");
    }

    #[test]
    fn test_example_clarification_response() {
        let msg = example_clarification_response();
        assert_eq!(msg.message_type(), "ClarificationResponse");
        assert_eq!(msg.phase(), "clarification");
    }

    #[test]
    fn test_example_refinement_request() {
        let msg = example_refinement_request();
        assert_eq!(msg.message_type(), "RefinementRequest");
        assert_eq!(msg.phase(), "refinement");
    }

    #[test]
    fn test_example_refinement_response() {
        let msg = example_refinement_response();
        assert_eq!(msg.message_type(), "RefinementResponse");
        assert_eq!(msg.phase(), "refinement");
    }

    #[test]
    fn test_example_validation_request() {
        let msg = example_validation_request();
        assert_eq!(msg.message_type(), "ValidationRequest");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_validation_response_success() {
        let msg = example_validation_response_success();
        assert_eq!(msg.message_type(), "ValidationResponse");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_validation_response_with_errors() {
        let msg = example_validation_response_with_errors();
        assert_eq!(msg.message_type(), "ValidationResponse");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_confidence_scoring() {
        let confidence = example_confidence_scoring();
        assert!(confidence.score > 0.88 && confidence.score < 0.92);
    }

    #[test]
    fn test_example_metadata_with_all_fields() {
        let metadata = example_metadata_with_all_fields();
        assert_eq!(metadata.processing_time, Some(500));
        assert_eq!(metadata.model, Some("gpt-4-turbo".to_string()));
        assert_eq!(metadata.version, Some("1.0.0".to_string()));
    }
}
