//! End-to-end tests for AI-Automation Protocol
//!
//! Tests complete request-response cycles for all message types:
//! - AnalysisRequest/Response
//! - ClarificationRequest/Response
//! - RefinementRequest/Response
//! - ValidationRequest/Response
//! - Error scenarios

use chrono::Utc;
use serde_json::json;
use uuid::Uuid;
use workspace_tools::protocol::{
    Ambiguity, Analysis, AnalysisRequest, AnalysisRequirements, AnalysisResponse, Artifact,
    Clarification, ClarificationRequest, ClarificationResponse, ConfidenceScore, Message,
    MessageMetadata, RefinedArtifact, RefinementRequest, RefinementResponse, Validation,
    ValidationIssue, ValidationRequest, ValidationRequirements, ValidationResponse,
};

// ============================================================================
// ANALYSIS REQUEST/RESPONSE CYCLE TESTS
// ============================================================================

#[test]
fn test_analysis_request_response_cycle() {
    // Create analysis request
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
            ],
        },
    };

    let request_message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        request_id.clone(),
        serde_json::to_value(&analysis_req).unwrap(),
        metadata.clone(),
    );

    // Verify request message
    assert_eq!(request_message.message_type(), "AnalysisRequest");
    assert_eq!(request_message.phase(), "analysis");
    assert_eq!(request_message.request_id(), &request_id);
    assert_eq!(request_message.metadata.project_id, "project-1");

    // Create analysis response
    let analysis_resp = AnalysisResponse {
        analysis: Analysis {
            summary: "User entity with email and password fields".to_string(),
            insights: vec![
                "Email should be unique".to_string(),
                "Password should be hashed".to_string(),
            ],
            recommendations: vec![
                "Use bcrypt for password hashing".to_string(),
                "Add created_at timestamp".to_string(),
            ],
            risks: vec!["Password storage security".to_string()],
        },
        confidence: 0.95,
    };

    let response_message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        request_id.clone(),
        serde_json::to_value(&analysis_resp).unwrap(),
        metadata
            .with_processing_time(150)
            .with_model("gpt-4".to_string()),
    );

    // Verify response message
    assert_eq!(response_message.message_type(), "AnalysisResponse");
    assert_eq!(response_message.phase(), "analysis");
    assert_eq!(response_message.request_id(), &request_id);
    assert_eq!(response_message.metadata.processing_time, Some(150));
    assert_eq!(response_message.metadata.model, Some("gpt-4".to_string()));

    // Verify response content
    let resp_data: AnalysisResponse = serde_json::from_value(response_message.content).unwrap();
    assert_eq!(resp_data.confidence, 0.95);
    assert_eq!(resp_data.analysis.insights.len(), 2);
    assert_eq!(resp_data.analysis.recommendations.len(), 2);
}

#[test]
fn test_analysis_with_confidence_factors() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-1".to_string(),
    );

    let mut confidence = ConfidenceScore::new(0.0, "Analysis confidence".to_string())
        .add_factor("requirement_clarity".to_string(), 0.4, 0.95)
        .add_factor("domain_knowledge".to_string(), 0.3, 0.90)
        .add_factor("context_completeness".to_string(), 0.3, 0.85);

    confidence.calculate_from_factors();

    let analysis_resp = AnalysisResponse {
        analysis: Analysis {
            summary: "Comprehensive analysis".to_string(),
            insights: vec!["Insight 1".to_string()],
            recommendations: vec!["Recommendation 1".to_string()],
            risks: vec![],
        },
        confidence: confidence.score,
    };

    let response_message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        request_id,
        serde_json::to_value(&analysis_resp).unwrap(),
        metadata,
    );

    let resp_data: AnalysisResponse = serde_json::from_value(response_message.content).unwrap();
    assert!(resp_data.confidence > 0.88 && resp_data.confidence < 0.92);
}

// ============================================================================
// CLARIFICATION REQUEST/RESPONSE CYCLE TESTS
// ============================================================================

#[test]
fn test_clarification_request_response_cycle() {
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
                    "JWT tokens".to_string(),
                    "Session cookies".to_string(),
                    "OAuth2".to_string(),
                ],
            },
            Ambiguity {
                topic: "Database choice".to_string(),
                description: "PostgreSQL or MongoDB?".to_string(),
                options: vec!["PostgreSQL".to_string(), "MongoDB".to_string()],
            },
        ],
    };

    let request_message = Message::new(
        "ClarificationRequest".to_string(),
        "clarification".to_string(),
        request_id.clone(),
        serde_json::to_value(&clarification_req).unwrap(),
        metadata.clone(),
    );

    // Verify request
    assert_eq!(request_message.message_type(), "ClarificationRequest");
    assert_eq!(request_message.phase(), "clarification");

    let req_data: ClarificationRequest =
        serde_json::from_value(request_message.content.clone()).unwrap();
    assert_eq!(req_data.ambiguities.len(), 2);

    // Create clarification response
    let clarification_resp = ClarificationResponse {
        clarifications: vec![
            Clarification {
                topic: "Authentication method".to_string(),
                resolution: "JWT tokens".to_string(),
                rationale: "Stateless, scalable, and suitable for REST APIs".to_string(),
            },
            Clarification {
                topic: "Database choice".to_string(),
                resolution: "PostgreSQL".to_string(),
                rationale: "ACID compliance and relational data model fit requirements".to_string(),
            },
        ],
        confidence: 0.92,
    };

    let response_message = Message::new(
        "ClarificationResponse".to_string(),
        "clarification".to_string(),
        request_id,
        serde_json::to_value(&clarification_resp).unwrap(),
        metadata.with_processing_time(200),
    );

    // Verify response
    assert_eq!(response_message.message_type(), "ClarificationResponse");
    let resp_data: ClarificationResponse =
        serde_json::from_value(response_message.content).unwrap();
    assert_eq!(resp_data.clarifications.len(), 2);
    assert_eq!(resp_data.confidence, 0.92);
}

// ============================================================================
// REFINEMENT REQUEST/RESPONSE CYCLE TESTS
// ============================================================================

#[test]
fn test_refinement_request_response_cycle() {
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
        ],
    };

    let request_message = Message::new(
        "RefinementRequest".to_string(),
        "refinement".to_string(),
        request_id.clone(),
        serde_json::to_value(&refinement_req).unwrap(),
        metadata.clone(),
    );

    // Verify request
    assert_eq!(request_message.message_type(), "RefinementRequest");
    assert_eq!(request_message.phase(), "refinement");

    let req_data: RefinementRequest = serde_json::from_value(request_message.content).unwrap();
    assert_eq!(req_data.refinement_goals.len(), 3);

    // Create refinement response
    let refined_artifact = RefinedArtifact {
        artifact_type: "code".to_string(),
        content: r#"
use chrono::{DateTime, Utc};
use validator::validate_email;

pub struct User {
    pub id: String,
    pub email: String,
    pub password: String,
    pub created_at: DateTime<Utc>,
}

impl User {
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
        ],
    };

    let refinement_resp = RefinementResponse {
        refined_artifact,
        confidence: 0.88,
    };

    let response_message = Message::new(
        "RefinementResponse".to_string(),
        "refinement".to_string(),
        request_id,
        serde_json::to_value(&refinement_resp).unwrap(),
        metadata.with_processing_time(300),
    );

    // Verify response
    assert_eq!(response_message.message_type(), "RefinementResponse");
    let resp_data: RefinementResponse = serde_json::from_value(response_message.content).unwrap();
    assert_eq!(resp_data.confidence, 0.88);
    assert_eq!(resp_data.refined_artifact.changes.len(), 3);
}

// ============================================================================
// VALIDATION REQUEST/RESPONSE CYCLE TESTS
// ============================================================================

#[test]
fn test_validation_request_response_cycle_success() {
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
            ],
        },
    };

    let request_message = Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        request_id.clone(),
        serde_json::to_value(&validation_req).unwrap(),
        metadata.clone(),
    );

    // Verify request
    assert_eq!(request_message.message_type(), "ValidationRequest");
    assert_eq!(request_message.phase(), "validation");

    // Create validation response (success)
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

    let response_message = Message::new(
        "ValidationResponse".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_resp).unwrap(),
        metadata.with_processing_time(250),
    );

    // Verify response
    let resp_data: ValidationResponse = serde_json::from_value(response_message.content).unwrap();
    assert!(resp_data.validation.is_valid);
    assert_eq!(resp_data.validation.issues.len(), 0);
    assert_eq!(resp_data.validation.suggestions.len(), 2);
    assert_eq!(resp_data.confidence, 0.96);
}

#[test]
fn test_validation_request_response_cycle_with_errors() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-5".to_string(),
    );

    let code_artifact = Artifact {
        artifact_type: "code".to_string(),
        content: r#"
pub struct User {
    pub id: String,
    pub email: String,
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
            ],
        },
    };

    let _request_message = Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        request_id.clone(),
        serde_json::to_value(&validation_req).unwrap(),
        metadata.clone(),
    );

    // Create validation response (with errors)
    let validation_resp = ValidationResponse {
        validation: Validation {
            is_valid: false,
            issues: vec![ValidationIssue {
                severity: "error".to_string(),
                message: "Missing password field".to_string(),
                location: "User struct".to_string(),
            }],
            suggestions: vec!["Add password field to User struct".to_string()],
        },
        confidence: 0.98,
    };

    let response_message = Message::new(
        "ValidationResponse".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_resp).unwrap(),
        metadata.with_processing_time(200),
    );

    // Verify response
    let resp_data: ValidationResponse = serde_json::from_value(response_message.content).unwrap();
    assert!(!resp_data.validation.is_valid);
    assert_eq!(resp_data.validation.issues.len(), 1);
    assert_eq!(resp_data.validation.issues[0].severity, "error");
}

// ============================================================================
// ERROR SCENARIO TESTS
// ============================================================================

#[test]
fn test_validation_with_multiple_issues() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-6".to_string(),
    );

    let code_artifact = Artifact {
        artifact_type: "code".to_string(),
        content: "pub struct User {}".to_string(),
        language: "rust".to_string(),
        context: "User entity".to_string(),
    };

    let validation_req = ValidationRequest {
        artifact: code_artifact,
        requirements: ValidationRequirements {
            description: "User entity requirements".to_string(),
            acceptance_criteria: vec![
                "Must have id field".to_string(),
                "Must have email field".to_string(),
                "Must have password field".to_string(),
            ],
        },
    };

    let _request_message = Message::new(
        "ValidationRequest".to_string(),
        "validation".to_string(),
        request_id.clone(),
        serde_json::to_value(&validation_req).unwrap(),
        metadata.clone(),
    );

    // Create validation response with multiple issues
    let validation_resp = ValidationResponse {
        validation: Validation {
            is_valid: false,
            issues: vec![
                ValidationIssue {
                    severity: "error".to_string(),
                    message: "Missing id field".to_string(),
                    location: "User struct".to_string(),
                },
                ValidationIssue {
                    severity: "error".to_string(),
                    message: "Missing email field".to_string(),
                    location: "User struct".to_string(),
                },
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
                "Add required fields".to_string(),
                "Add validation methods".to_string(),
            ],
        },
        confidence: 0.99,
    };

    let response_message = Message::new(
        "ValidationResponse".to_string(),
        "validation".to_string(),
        request_id,
        serde_json::to_value(&validation_resp).unwrap(),
        metadata,
    );

    let resp_data: ValidationResponse = serde_json::from_value(response_message.content).unwrap();
    assert!(!resp_data.validation.is_valid);
    assert_eq!(resp_data.validation.issues.len(), 4);

    let errors: Vec<_> = resp_data
        .validation
        .issues
        .iter()
        .filter(|i| i.severity == "error")
        .collect();
    assert_eq!(errors.len(), 3);

    let warnings: Vec<_> = resp_data
        .validation
        .issues
        .iter()
        .filter(|i| i.severity == "warning")
        .collect();
    assert_eq!(warnings.len(), 1);
}

#[test]
fn test_message_with_all_metadata_fields() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-7".to_string(),
    )
    .with_processing_time(500)
    .with_model("gpt-4-turbo".to_string())
    .with_version("1.0.0".to_string());

    let analysis_req = AnalysisRequest {
        requirements: AnalysisRequirements {
            description: "Test".to_string(),
            context: "Test context".to_string(),
            constraints: vec![],
        },
    };

    let message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        request_id,
        serde_json::to_value(&analysis_req).unwrap(),
        metadata,
    );

    assert_eq!(message.metadata.project_id, "project-1");
    assert_eq!(message.metadata.user_id, "user-1");
    assert_eq!(message.metadata.correlation_id, "corr-7");
    assert_eq!(message.metadata.processing_time, Some(500));
    assert_eq!(message.metadata.model, Some("gpt-4-turbo".to_string()));
    assert_eq!(message.metadata.version, Some("1.0.0".to_string()));
}

#[test]
fn test_message_timestamp_is_set() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-8".to_string(),
    );

    let before = Utc::now();
    let message = Message::new(
        "AnalysisRequest".to_string(),
        "analysis".to_string(),
        request_id,
        json!({}),
        metadata,
    );
    let after = Utc::now();

    assert!(message.timestamp >= before);
    assert!(message.timestamp <= after);
}

#[test]
fn test_complex_analysis_with_multiple_insights() {
    let request_id = Uuid::new_v4().to_string();
    let metadata = MessageMetadata::new(
        "project-1".to_string(),
        "user-1".to_string(),
        "corr-9".to_string(),
    );

    let analysis_resp = AnalysisResponse {
        analysis: Analysis {
            summary: "Comprehensive system design".to_string(),
            insights: vec![
                "Microservices architecture recommended".to_string(),
                "Event-driven communication needed".to_string(),
                "Database sharding required for scale".to_string(),
                "Caching layer essential".to_string(),
                "Load balancing across regions".to_string(),
            ],
            recommendations: vec![
                "Use Kubernetes for orchestration".to_string(),
                "Implement circuit breakers".to_string(),
                "Add distributed tracing".to_string(),
                "Set up monitoring and alerting".to_string(),
            ],
            risks: vec![
                "Increased operational complexity".to_string(),
                "Network latency between services".to_string(),
                "Data consistency challenges".to_string(),
            ],
        },
        confidence: 0.87,
    };

    let message = Message::new(
        "AnalysisResponse".to_string(),
        "analysis".to_string(),
        request_id,
        serde_json::to_value(&analysis_resp).unwrap(),
        metadata,
    );

    let resp_data: AnalysisResponse = serde_json::from_value(message.content).unwrap();
    assert_eq!(resp_data.analysis.insights.len(), 5);
    assert_eq!(resp_data.analysis.recommendations.len(), 4);
    assert_eq!(resp_data.analysis.risks.len(), 3);
}
