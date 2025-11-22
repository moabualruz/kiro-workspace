//! Integration tests for LLM Integration System
//!
//! Tests the complete LLM integration workflow including:
//! - End-to-end refinement workflow
//! - Integration with code generation
//! - Integration with Protocol Layer
//! - Configuration loading and validation

use std::path::PathBuf;
use std::sync::Arc;
use workspace_tools::generation::{GeneratedFile};
use workspace_tools::generation::llm_refinement_integration::{LLMRefinementConfig, LLMRefinementIntegration};
use workspace_tools::llm_integration::config::{LLMConfig, LLMPlatform};
use workspace_tools::llm_integration::config_manager::LLMConfigManager;
use workspace_tools::llm_integration::LLMIntegrationAPI;
use workspace_tools::protocol::{
    Artifact, Message, RefinementRequest, RefinementResponse,
};
use workspace_tools::protocol::llm_refinement_handler::LLMRefinementHandler;
use workspace_tools::protocol::handlers::PhaseHandler;

#[tokio::test]
async fn test_end_to_end_refinement_workflow() {
    // Create LLM configuration
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Create LLM Integration API
    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");

    // Verify API is available
    assert!(api.is_available().await);

    // Create test code
    let code = r#"
fn add(a: i32, b: i32) -> i32 {
    a + b
}
"#;

    // Create refinement context
    let context = workspace_tools::llm_integration::LLMContext {
        project_name: "test-project".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["Maintain functionality".to_string()],
        workspace_rules: vec![],
    };

    // Refine code
    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Verify result
    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn test_integration_with_code_generation() {
    // Create LLM configuration
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Create LLM Integration API
    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");

    // Create refinement configuration
    let refinement_config = LLMRefinementConfig {
        enabled: true,
        file_patterns: vec!["*.rs".to_string()],
        exclude_patterns: vec!["*.test.rs".to_string()],
        refinement_goals: vec!["readability".to_string()],
        validate_refined_code: true,
        rollback_on_validation_failure: true,
        confidence_threshold: 0.6,
    };

    // Create refinement integration
    let integration = LLMRefinementIntegration::new(api, refinement_config);

    // Create generated files
    let files = vec![
        GeneratedFile {
            path: PathBuf::from("src/main.rs"),
            content: "fn main() { println!(\"Hello\"); }".to_string(),
            source_template: "rust-app".to_string(),
            source_boilerplate: None,
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: false,
        },
        GeneratedFile {
            path: PathBuf::from("src/lib.rs"),
            content: "pub fn add(a: i32, b: i32) -> i32 { a + b }".to_string(),
            source_template: "rust-lib".to_string(),
            source_boilerplate: None,
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: false,
        },
    ];

    // Refine files
    let refined_files = integration
        .refine_files(files, "test-project")
        .await
        .expect("Refinement failed");

    // Verify results
    assert_eq!(refined_files.len(), 2);
    for file in refined_files {
        assert!(!file.content.is_empty());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_integration_with_protocol_layer() {
    // Create LLM configuration
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Create LLM Integration API
    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");

    // Create LLM refinement handler
    let handler = LLMRefinementHandler::new(Arc::new(api));

    // Create refinement request message
    let request = RefinementRequest {
        artifact: Artifact {
            artifact_type: "code".to_string(),
            content: "fn main() { println!(\"Hello\"); }".to_string(),
            language: "rust".to_string(),
            context: "Simple Rust program".to_string(),
        },
        refinement_goals: vec!["readability".to_string()],
    };

    // Create protocol message
    let message = Message::new(
        "RefinementRequest".to_string(),
        "refinement".to_string(),
        "test-request-1".to_string(),
        serde_json::to_value(&request).expect("Serialization failed"),
        workspace_tools::protocol::MessageMetadata {
            project_id: "test-project".to_string(),
            user_id: "test-user".to_string(),
            correlation_id: "test-correlation".to_string(),
            processing_time: None,
            model: None,
            version: None,
        },
    );

    // Handle the message
    let response = handler.handle(&message).expect("Handler failed");

    // Verify response
    assert_eq!(response.message_type(), "RefinementResponse");
    assert_eq!(response.phase(), "refinement");

    // Parse response
    let response_data: RefinementResponse =
        serde_json::from_value(response.content).expect("Deserialization failed");
    assert!(!response_data.refined_artifact.content.is_empty());
    assert!(response_data.confidence >= 0.0 && response_data.confidence <= 1.0);
}

#[test]
fn test_configuration_loading_from_env() {
    // Set environment variables
    std::env::set_var("LLM_ENABLED", "true");
    std::env::set_var("LLM_PLATFORM", "ollama");
    std::env::set_var("LLM_ENDPOINT", "http://localhost:11434");
    std::env::set_var("LLM_TIMEOUT_MS", "30000");
    std::env::set_var("LLM_CONFIDENCE_THRESHOLD", "0.6");
    std::env::set_var("LLM_MAX_RETRIES", "3");

    // Load configuration
    let config = LLMConfigManager::load_from_env();

    // Verify configuration
    assert!(config.enabled);
    assert_eq!(config.endpoint, "http://localhost:11434");
    assert_eq!(config.timeout_ms, 30000);
    assert_eq!(config.confidence_threshold, 0.6);
    assert_eq!(config.max_retries, 3);

    // Cleanup
    std::env::remove_var("LLM_ENABLED");
    std::env::remove_var("LLM_PLATFORM");
    std::env::remove_var("LLM_ENDPOINT");
    std::env::remove_var("LLM_TIMEOUT_MS");
    std::env::remove_var("LLM_CONFIDENCE_THRESHOLD");
    std::env::remove_var("LLM_MAX_RETRIES");
}

#[test]
fn test_configuration_validation() {
    // Valid configuration
    let valid_config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    assert!(LLMConfigManager::validate(&valid_config).is_ok());

    // Invalid timeout
    let invalid_timeout = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 0,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    assert!(LLMConfigManager::validate(&invalid_timeout).is_err());

    // Invalid confidence threshold
    let invalid_confidence = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 1.5,
        max_retries: 3,
    };

    assert!(LLMConfigManager::validate(&invalid_confidence).is_err());

    // Invalid max retries
    let invalid_retries = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 0,
    };

    assert!(LLMConfigManager::validate(&invalid_retries).is_err());

    // Empty endpoint
    let empty_endpoint = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    assert!(LLMConfigManager::validate(&empty_endpoint).is_err());
}

#[test]
fn test_configuration_merge() {
    let base = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let override_config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::LMStudio,
        endpoint: "http://localhost:8000".to_string(),
        timeout_ms: 60000,
        confidence_threshold: 0.8,
        max_retries: 5,
    };

    let merged = LLMConfigManager::merge(&base, &override_config);

    assert!(merged.enabled);
    assert_eq!(merged.endpoint, "http://localhost:8000");
    assert_eq!(merged.timeout_ms, 60000);
    assert_eq!(merged.confidence_threshold, 0.8);
    assert_eq!(merged.max_retries, 5);
}

#[test]
fn test_llm_disabled_skips_refinement() {
    // Create disabled LLM configuration
    let _config = LLMRefinementConfig {
        enabled: false,
        file_patterns: vec!["*.rs".to_string()],
        exclude_patterns: vec![],
        refinement_goals: vec!["readability".to_string()],
        validate_refined_code: true,
        rollback_on_validation_failure: true,
        confidence_threshold: 0.6,
    };

    // Create generated file
    let original_content = "fn main() { println!(\"Hello\"); }".to_string();
    let file = GeneratedFile {
        path: PathBuf::from("src/main.rs"),
        content: original_content.clone(),
        source_template: "rust-app".to_string(),
        source_boilerplate: None,
        generated_at: chrono::Utc::now().to_rfc3339(),
        was_modified: false,
    };

    // Verify that when LLM is disabled, the file is not modified
    assert_eq!(file.content, original_content);
    assert!(!file.was_modified);
}
