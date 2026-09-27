//! Integration tests for provider system integration
//!
//! Tests the integration of Ollama provider with the ProviderRegistry,
//! configuration system, and overall provider system.
//!
//! Requirements: 1.1, 1.2, 2.1, 3.1

use std::process::Command;
use std::sync::Arc;
use workspace_tools::core::abstractions::{ChatMessage, ChatRequest, MessageRole, Provider};
use workspace_tools::infrastructure::providers::{
    create_default_registry, OllamaConfig, OllamaProvider,
};

fn offline_sandbox_config() -> OllamaConfig {
    assert_eq!(
        std::env::var("WORKSPACE_TOOLS_TEST_SANDBOX").as_deref(),
        Ok("offline-provider-loopback-v1"),
        "provider tests require the explicit offline sandbox sentinel"
    );

    OllamaConfig {
        base_url: "http://127.0.0.1:0".to_string(),
        timeout_secs: 1,
        cache_ttl_secs: 1,
        default_model: Some("test-model".to_string()),
    }
}

fn provider_test_refuses_sandbox_value(value: Option<&str>) {
    let mut command = Command::new(std::env::current_exe().expect("test executable path"));
    command
        .arg("--exact")
        .arg("test_model_listing_through_provider_interface");
    match value {
        Some(value) => {
            command.env("WORKSPACE_TOOLS_TEST_SANDBOX", value);
        },
        None => {
            command.env_remove("WORKSPACE_TOOLS_TEST_SANDBOX");
        },
    }

    let output = command.output().expect("run the isolated provider test");
    assert!(
        !output.status.success(),
        "provider test must reject sandbox value {value:?}"
    );
    let output_text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output_text.contains("provider tests require the explicit offline sandbox sentinel"),
        "provider test must fail at the sentinel guard, got: {output_text}"
    );
}

#[test]
fn test_provider_call_refuses_missing_sandbox_sentinel() {
    provider_test_refuses_sandbox_value(None);
}

#[test]
fn test_provider_call_refuses_mismatched_sandbox_sentinel() {
    provider_test_refuses_sandbox_value(Some("unexpected-sandbox"));
}

#[test]
fn test_ollama_provider_registration_with_registry() {
    // Test Ollama provider registration with registry
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    // Verify Ollama provider is registered
    assert!(
        registry.has_provider("ollama"),
        "Ollama provider should be registered"
    );

    // Verify we can retrieve the Ollama provider
    let provider = registry
        .get("ollama")
        .expect("Failed to get ollama provider");
    assert_eq!(provider.id(), "ollama");
    assert_eq!(provider.name(), "Ollama (Local Models)");
}

#[test]
fn test_ollama_provider_is_default() {
    // Test that Ollama is set as default provider
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    // Verify default provider is set
    let default = registry
        .get_default()
        .expect("Failed to get default provider");
    assert_eq!(default.id(), "ollama");
}

#[test]
fn test_provider_discovery_by_id() {
    // Test provider discovery by ID
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    // Discover provider by ID
    let provider = registry.get("ollama").expect("Failed to discover provider");
    assert_eq!(provider.id(), "ollama");

    // Verify provider is the same instance
    let provider2 = registry
        .get("ollama")
        .expect("Failed to discover provider again");
    assert_eq!(provider2.id(), provider.id());
}

#[tokio::test]
async fn test_model_listing_through_provider_interface() {
    // Test model listing through provider interface
    // Requirements: 2.1, 3.1

    let config = offline_sandbox_config();
    let provider = OllamaProvider::new(config).expect("Failed to create provider");

    let error = provider
        .models()
        .await
        .expect_err("port zero must fail closed without an Ollama server");
    assert!(
        error.code == "NOT_RUNNING" || error.code == "TIMEOUT" || error.code == "NETWORK_ERROR",
        "Expected offline error, got {}",
        error.code
    );
}

#[tokio::test]
async fn test_chat_completion_through_provider_interface() {
    // Test chat completion through provider interface
    // Requirements: 3.1, 3.2

    let config = offline_sandbox_config();
    let provider = OllamaProvider::new(config).expect("Failed to create provider");

    let request = ChatRequest {
        model: "llama2".to_string(),
        messages: vec![ChatMessage {
            role: MessageRole::User,
            content: "Hello".to_string(),
        }],
        temperature: Some(0.7),
        max_tokens: Some(100),
        stream: false,
    };

    let error = provider
        .chat(request)
        .await
        .expect_err("port zero must fail closed without an Ollama server");
    assert!(
        error.code == "NOT_RUNNING" || error.code == "TIMEOUT" || error.code == "NETWORK_ERROR",
        "Expected offline error, got {}",
        error.code
    );
}

#[tokio::test]
async fn test_health_check_through_provider_interface() {
    // Test health check through provider interface
    // Requirements: 1.1, 1.2

    let config = offline_sandbox_config();
    let provider = OllamaProvider::new(config).expect("Failed to create provider");

    let error = provider
        .health_check()
        .await
        .expect_err("port zero must fail closed without an Ollama server");
    assert!(
        error.code == "NOT_RUNNING" || error.code == "TIMEOUT" || error.code == "NETWORK_ERROR",
        "Expected offline error, got {}",
        error.code
    );
}

#[test]
fn test_configuration_loading_from_environment() {
    // Test configuration loading from environment variables
    // Requirements: 1.1, 1.2

    // Set environment variables
    std::env::set_var("OLLAMA_BASE_URL", "http://custom:8000");
    std::env::set_var("OLLAMA_TIMEOUT_SECS", "60");
    std::env::set_var("OLLAMA_CACHE_TTL_SECS", "600");
    std::env::set_var("OLLAMA_DEFAULT_MODEL", "custom-model");

    // Load configuration from environment
    let provider = OllamaProvider::from_config().expect("Failed to load config");

    // Verify configuration was loaded
    assert_eq!(provider.base_url(), "http://custom:8000");

    // Clean up environment variables
    std::env::remove_var("OLLAMA_BASE_URL");
    std::env::remove_var("OLLAMA_TIMEOUT_SECS");
    std::env::remove_var("OLLAMA_CACHE_TTL_SECS");
    std::env::remove_var("OLLAMA_DEFAULT_MODEL");
}

#[test]
fn test_configuration_validation() {
    // Test configuration validation
    // Requirements: 1.1, 1.2

    let config = OllamaConfig {
        base_url: "http://localhost:11434".to_string(),
        timeout_secs: 30,
        cache_ttl_secs: 300,
        default_model: Some("llama2".to_string()),
    };

    // Create provider with custom config
    let provider = OllamaProvider::new(config).expect("Failed to create provider");

    // Verify configuration is valid
    assert_eq!(provider.base_url(), "http://localhost:11434");
}

#[test]
fn test_provider_registry_list_providers() {
    // Test listing all registered providers
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    let providers = registry.list_providers();
    assert!(!providers.is_empty(), "Should have at least one provider");
    assert!(
        providers.contains(&"ollama".to_string()),
        "Should contain ollama provider"
    );
}

#[test]
fn test_provider_registry_has_provider() {
    // Test checking if provider is registered
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    assert!(
        registry.has_provider("ollama"),
        "Should have ollama provider"
    );
    assert!(
        !registry.has_provider("nonexistent"),
        "Should not have nonexistent provider"
    );
}

#[test]
fn test_configuration_persistence() {
    // Test configuration persistence across provider instances
    // Requirements: 1.1, 1.2

    let config = OllamaConfig {
        base_url: "http://localhost:11434".to_string(),
        timeout_secs: 30,
        cache_ttl_secs: 300,
        default_model: Some("llama2".to_string()),
    };

    let provider1 = OllamaProvider::new(config.clone()).expect("Failed to create provider 1");
    let provider2 = OllamaProvider::new(config).expect("Failed to create provider 2");

    // Verify both providers have the same configuration
    assert_eq!(provider1.base_url(), provider2.base_url());
}

#[test]
fn test_provider_trait_implementation() {
    // Test that OllamaProvider correctly implements Provider trait
    // Requirements: 1.1, 1.2

    let provider = OllamaProvider::default().expect("Failed to create provider");

    // Verify all required methods are implemented
    assert!(
        !provider.id().is_empty(),
        "id() should return non-empty string"
    );
    assert!(
        !provider.name().is_empty(),
        "name() should return non-empty string"
    );
    assert_eq!(provider.id(), "ollama");
    assert_eq!(provider.name(), "Ollama (Local Models)");
}

#[test]
fn test_provider_as_trait_object() {
    // Test that OllamaProvider can be used as a trait object
    // Requirements: 1.1, 1.2

    let provider: Arc<dyn Provider> =
        Arc::new(OllamaProvider::default().expect("Failed to create provider"));

    // Verify trait object methods work
    assert_eq!(provider.id(), "ollama");
    assert_eq!(provider.name(), "Ollama (Local Models)");
}

#[test]
fn test_registry_with_multiple_providers() {
    // Test registry can manage multiple providers
    // Requirements: 1.1, 1.2

    let registry = create_default_registry().expect("Failed to create registry");

    // Verify registry has at least one provider
    let providers = registry.list_providers();
    assert!(!providers.is_empty(), "Registry should have providers");

    // Verify we can get each provider
    for provider_id in providers {
        let provider = registry.get(&provider_id).expect("Failed to get provider");
        assert_eq!(provider.id(), provider_id);
    }
}

#[tokio::test]
async fn test_provider_error_handling() {
    // Test error handling through provider interface
    // Requirements: 1.1, 1.2, 3.4, 3.5

    let config = offline_sandbox_config();

    let provider = OllamaProvider::new(config).expect("Failed to create provider");

    // Try to get models from invalid host
    let result = provider.models().await;

    // Should get an error
    assert!(result.is_err(), "Should get error for invalid host");

    let error = result.unwrap_err();
    assert!(
        error.code == "NOT_RUNNING" || error.code == "TIMEOUT" || error.code == "NETWORK_ERROR",
        "Should get appropriate error code: {}",
        error.code
    );
}

#[test]
fn test_default_configuration() {
    // Test default configuration values
    // Requirements: 1.1, 1.2

    let config = OllamaConfig::default();

    assert_eq!(config.base_url, "http://localhost:11434");
    assert_eq!(config.timeout_secs, 30);
    assert_eq!(config.cache_ttl_secs, 300);
    assert_eq!(config.default_model, None);
}

#[test]
fn test_custom_configuration() {
    // Test custom configuration values
    // Requirements: 1.1, 1.2

    let config = OllamaConfig {
        base_url: "http://custom:8000".to_string(),
        timeout_secs: 60,
        cache_ttl_secs: 600,
        default_model: Some("custom-model".to_string()),
    };

    assert_eq!(config.base_url, "http://custom:8000");
    assert_eq!(config.timeout_secs, 60);
    assert_eq!(config.cache_ttl_secs, 600);
    assert_eq!(config.default_model, Some("custom-model".to_string()));
}

#[tokio::test]
async fn test_token_counting_through_provider_interface() {
    // Test token counting through provider interface
    // Requirements: 1.1, 1.2

    let provider = OllamaProvider::default().expect("Failed to create provider");

    let count = provider
        .count_tokens("llama2", "Hello, world!")
        .await
        .expect("Failed to count tokens");

    // Should return a positive number
    assert!(count > 0, "Token count should be positive");
}
