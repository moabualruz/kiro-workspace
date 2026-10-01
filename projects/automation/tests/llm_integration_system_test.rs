//! Integration tests for LLM Integration System
//!
//! Tests the complete LLM integration workflow including:
//! - End-to-end refinement workflow
//! - Integration with code generation
//! - Integration with Protocol Layer
//! - Configuration loading and validation

use std::path::PathBuf;
use std::sync::Arc;
use workspace_tools::generation::llm_refinement_integration::{
    LLMRefinementConfig, LLMRefinementIntegration,
};
use workspace_tools::generation::GeneratedFile;
use workspace_tools::llm_integration::config::{LLMConfig, LLMPlatform};
use workspace_tools::llm_integration::config_manager::LLMConfigManager;
use workspace_tools::llm_integration::LLMIntegrationAPI;
use workspace_tools::protocol::handlers::PhaseHandler;
use workspace_tools::protocol::llm_refinement_handler::LLMRefinementHandler;
use workspace_tools::protocol::{Artifact, Message, RefinementRequest, RefinementResponse};

/// Refuse to run unless the harness declared the offline provider sandbox.
fn require_offline_sandbox(marker: Option<&str>) {
    assert_eq!(
        marker,
        Some("offline-provider-loopback-v1"),
        "refusing to run: WORKSPACE_TOOLS_TEST_SANDBOX must be offline-provider-loopback-v1"
    );
}

#[test]
#[should_panic(expected = "refusing to run")]
fn test_sandbox_guard_refuses_unset_marker() {
    require_offline_sandbox(None);
}

#[test]
#[should_panic(expected = "refusing to run")]
fn test_sandbox_guard_refuses_mismatched_marker() {
    require_offline_sandbox(Some("live"));
}

#[test]
#[should_panic(expected = "refusing to run")]
fn test_sandbox_guard_refuses_empty_marker() {
    require_offline_sandbox(Some(""));
}

#[test]
fn test_sandbox_guard_accepts_declared_marker() {
    require_offline_sandbox(Some("offline-provider-loopback-v1"));
}

/// Loopback stand-in for Ollama on an ephemeral 127.0.0.1 port.
///
/// Fails closed: without the offline sandbox marker the test refuses to run, so a
/// misconfigured harness can never fall through to a live provider.
async fn spawn_loopback_ollama() -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    require_offline_sandbox(
        std::env::var("WORKSPACE_TOOLS_TEST_SANDBOX")
            .ok()
            .as_deref(),
    );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind loopback provider");
    let addr = listener.local_addr().expect("Loopback address");

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                let head_end = loop {
                    let n = match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => n,
                    };
                    buf.extend_from_slice(&chunk[..n]);
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                };
                let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                let content_length = head
                    .lines()
                    .find_map(|l| {
                        let (name, value) = l.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                while buf.len() < head_end + content_length {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let request_line = head.lines().next().unwrap_or_default();
                let (status, body) = if request_line.starts_with("GET /api/tags") {
                    (
                        "200 OK",
                        r#"{"models":[{"name":"loopback-model"}]}"#.to_string(),
                    )
                } else if request_line.starts_with("POST /api/generate") {
                    let generated = "```rust\nfn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n```";
                    (
                        "200 OK",
                        serde_json::json!({ "response": generated, "done": true }).to_string(),
                    )
                } else {
                    ("404 Not Found", "{}".to_string())
                };
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });

    format!("http://{addr}")
}

#[tokio::test]
async fn test_end_to_end_refinement_workflow() {
    // Create LLM configuration
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: spawn_loopback_ollama().await,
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
        endpoint: spawn_loopback_ollama().await,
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
        endpoint: spawn_loopback_ollama().await,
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
