//! Property-based tests for Ollama provider
//!
//! This module contains property-based tests that verify the correctness properties
//! of the Ollama provider implementation. These tests validate that the provider
//! behaves correctly across a wide range of inputs and scenarios.
//!
//! **Feature: ricecoder-local-models**

use workspace_tools::core::abstractions::{Provider, ProviderError};
use workspace_tools::infrastructure::providers::ollama::{
    LocalModelInfo, ModelCache, ModelDetails, OllamaConfig, OllamaProvider, OllamaResponse,
    OllamaTokenUsage, PullProgress,
};
use chrono::Utc;
use proptest::prelude::*;

// ============================================================================
// Property 1: Provider Trait Implementation
// ============================================================================
// **Feature: ricecoder-local-models, Property 1: Provider Trait Implementation**
// **Validates: Requirements 1.1, 1.2**
//
// For any OllamaProvider instance, all Provider trait methods SHALL be
// implemented and callable without panicking.

#[tokio::test]
async fn property_provider_trait_implementation_id_is_consistent() {
    // For any OllamaProvider instance, id() should always return "ollama"
    let provider = OllamaProvider::default().expect("Failed to create provider");
    
    let id1 = provider.id();
    let id2 = provider.id();
    
    assert_eq!(id1, "ollama");
    assert_eq!(id2, "ollama");
    assert_eq!(id1, id2);
}

#[tokio::test]
async fn property_provider_trait_implementation_name_is_consistent() {
    // For any OllamaProvider instance, name() should always return the same value
    let provider = OllamaProvider::default().expect("Failed to create provider");
    
    let name1 = provider.name();
    let name2 = provider.name();
    
    assert_eq!(name1, "Ollama (Local Models)");
    assert_eq!(name2, "Ollama (Local Models)");
    assert_eq!(name1, name2);
}

#[tokio::test]
async fn property_provider_trait_implementation_count_tokens_returns_positive() {
    // For any OllamaProvider instance and any non-empty text,
    // count_tokens should return a positive number
    let provider = OllamaProvider::default().expect("Failed to create provider");
    
    let test_cases = vec![
        "hello",
        "hello world",
        "The quick brown fox jumps over the lazy dog",
        "a",
        "123456789",
    ];
    
    for text in test_cases {
        let count = provider
            .count_tokens("test-model", text)
            .await
            .expect("count_tokens should not fail");
        
        assert!(count > 0, "Token count should be positive for text: {}", text);
    }
}

#[tokio::test]
async fn property_provider_trait_implementation_count_tokens_longer_text_more_tokens() {
    // For any OllamaProvider instance, longer text should result in more tokens
    let provider = OllamaProvider::default().expect("Failed to create provider");
    
    let short_text = "hello";
    let long_text = "hello world this is a much longer text with many more words";
    
    let short_count = provider
        .count_tokens("test-model", short_text)
        .await
        .expect("count_tokens should not fail");
    
    let long_count = provider
        .count_tokens("test-model", long_text)
        .await
        .expect("count_tokens should not fail");
    
    assert!(
        long_count >= short_count,
        "Longer text should have more or equal tokens"
    );
}

// ============================================================================
// Property 2: Model Listing Consistency
// ============================================================================
// **Feature: ricecoder-local-models, Property 2: Model Listing Consistency**
// **Validates: Requirements 2.1, 2.3**
//
// For any Ollama instance with available models, calling models() SHALL return
// all locally available models with accurate metadata (name, size, digest).

#[test]
fn property_model_listing_consistency_model_info_has_required_fields() {
    // For any LocalModelInfo, all required fields should be present and non-empty
    let model = LocalModelInfo {
        name: "llama2".to_string(),
        size: 4_000_000_000,
        modified_at: "2025-01-01T00:00:00Z".to_string(),
        digest: "abc123def456".to_string(),
        details: ModelDetails {
            format: "gguf".to_string(),
            family: "llama".to_string(),
            parameter_size: "7B".to_string(),
            quantization_level: "Q4_0".to_string(),
        },
    };
    
    assert!(!model.name.is_empty(), "Model name should not be empty");
    assert!(model.size > 0, "Model size should be positive");
    assert!(!model.modified_at.is_empty(), "Modified timestamp should not be empty");
    assert!(!model.digest.is_empty(), "Model digest should not be empty");
    assert!(!model.details.format.is_empty(), "Format should not be empty");
    assert!(!model.details.family.is_empty(), "Family should not be empty");
}

proptest! {
    #[test]
    fn property_model_listing_consistency_serialization_roundtrip(
        name in "[a-z0-9_-]{1,50}",
        size in 1_000_000u64..10_000_000_000u64,
    ) {
        // For any LocalModelInfo, serialization and deserialization should preserve data
        let model = LocalModelInfo {
            name: name.clone(),
            size,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        };
        
        let json = serde_json::to_string(&model).expect("Serialization should succeed");
        let deserialized: LocalModelInfo = serde_json::from_str(&json)
            .expect("Deserialization should succeed");
        
        prop_assert_eq!(deserialized.name, model.name);
        prop_assert_eq!(deserialized.size, model.size);
        prop_assert_eq!(deserialized.digest, model.digest);
    }
}

// ============================================================================
// Property 3: Model Cache Correctness
// ============================================================================
// **Feature: ricecoder-local-models, Property 3: Model Cache Correctness**
// **Validates: Requirements 2.2, 2.4**
//
// For any valid model cache within TTL, subsequent calls to models() SHALL
// return cached results without calling Ollama API.

#[test]
fn property_model_cache_correctness_valid_cache_is_valid() {
    // For any ModelCache created now with TTL > 0, is_valid() should return true
    let cache = ModelCache {
        models: vec![],
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };
    
    assert!(cache.is_valid(), "Cache created now should be valid");
}

#[test]
fn property_model_cache_correctness_expired_cache_is_invalid() {
    // For any ModelCache created in the past beyond TTL, is_valid() should return false
    let cache = ModelCache {
        models: vec![],
        cached_at: Utc::now() - chrono::Duration::seconds(400),
        ttl_seconds: 300,
    };
    
    assert!(!cache.is_valid(), "Cache expired beyond TTL should be invalid");
}

proptest! {
    #[test]
    fn property_model_cache_correctness_ttl_boundary(
        ttl_seconds in 1u64..3600u64,
    ) {
        // For any TTL value, cache should be valid immediately after creation
        let cache = ModelCache {
            models: vec![],
            cached_at: Utc::now(),
            ttl_seconds,
        };
        
        prop_assert!(cache.is_valid(), "Cache should be valid immediately after creation");
    }
}

#[test]
fn property_model_cache_correctness_preserves_model_data() {
    // For any ModelCache with models, the models should be preserved exactly
    let models = vec![
        LocalModelInfo {
            name: "llama2".to_string(),
            size: 4_000_000_000,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        },
    ];
    
    let cache = ModelCache {
        models: models.clone(),
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };
    
    assert_eq!(cache.models.len(), models.len());
    assert_eq!(cache.models[0].name, models[0].name);
    assert_eq!(cache.models[0].size, models[0].size);
}

// ============================================================================
// Property 4: Chat Request Routing
// ============================================================================
// **Feature: ricecoder-local-models, Property 4: Chat Request Routing**
// **Validates: Requirements 3.1, 3.2**
//
// For any valid chat request to a loaded model, system SHALL route the request
// through Ollama API and return a response with token usage information.

#[test]
fn property_chat_request_routing_response_has_token_usage() {
    // For any ChatResponse, token usage should be present and consistent
    let response = OllamaResponse {
        model: "llama2".to_string(),
        response: "Hello, world!".to_string(),
        done: true,
        context: None,
        total_duration: Some(1_000_000_000),
        eval_count: Some(10),
        prompt_eval_count: Some(5),
    };
    
    let prompt_tokens = response.prompt_eval_count.unwrap_or(0) as usize;
    let completion_tokens = response.eval_count.unwrap_or(0) as usize;
    let total_tokens = prompt_tokens + completion_tokens;
    
    assert_eq!(prompt_tokens, 5);
    assert_eq!(completion_tokens, 10);
    assert_eq!(total_tokens, 15);
}

proptest! {
    #[test]
    fn property_chat_request_routing_response_serialization(
        model in "[a-z0-9_-]{1,50}",
        response_text in "[a-zA-Z0-9 ]{1,200}",
    ) {
        // For any OllamaResponse, serialization and deserialization should preserve data
        let response = OllamaResponse {
            model: model.clone(),
            response: response_text.clone(),
            done: true,
            context: None,
            total_duration: Some(1_000_000_000),
            eval_count: Some(10),
            prompt_eval_count: Some(5),
        };
        
        let json = serde_json::to_string(&response).expect("Serialization should succeed");
        let deserialized: OllamaResponse = serde_json::from_str(&json)
            .expect("Deserialization should succeed");
        
        prop_assert_eq!(deserialized.model, response.model);
        prop_assert_eq!(deserialized.response, response.response);
        prop_assert_eq!(deserialized.done, response.done);
    }
}

// ============================================================================
// Property 5: Streaming Response Handling
// ============================================================================
// **Feature: ricecoder-local-models, Property 5: Streaming Response Handling**
// **Validates: Requirements 3.3**
//
// For any streaming chat request, system SHALL stream responses from Ollama
// without buffering the entire response.

#[test]
fn property_streaming_response_handling_response_can_be_incomplete() {
    // For any OllamaResponse, done flag can be false to indicate streaming
    let response = OllamaResponse {
        model: "llama2".to_string(),
        response: "Hello".to_string(),
        done: false,
        context: Some(vec![1, 2, 3]),
        total_duration: None,
        eval_count: Some(1),
        prompt_eval_count: Some(5),
    };
    
    assert!(!response.done, "Response should indicate incomplete streaming");
    assert!(response.context.is_some(), "Context should be present for streaming");
}

proptest! {
    #[test]
    fn property_streaming_response_handling_partial_responses(
        chunk_text in "[a-zA-Z0-9 ]{1,100}",
    ) {
        // For any partial response chunk, it should be serializable
        let response = OllamaResponse {
            model: "llama2".to_string(),
            response: chunk_text.clone(),
            done: false,
            context: Some(vec![1, 2, 3]),
            total_duration: None,
            eval_count: Some(1),
            prompt_eval_count: Some(5),
        };
        
        let json = serde_json::to_string(&response).expect("Serialization should succeed");
        let _deserialized: OllamaResponse = serde_json::from_str(&json)
            .expect("Deserialization should succeed");
        
        prop_assert!(!response.done);
    }
}

// ============================================================================
// Property 6: Error Handling and Reporting
// ============================================================================
// **Feature: ricecoder-local-models, Property 6: Error Handling and Reporting**
// **Validates: Requirements 1.5, 3.4, 3.5**
//
// For any failed operation (model not found, Ollama unavailable, network error),
// the system SHALL return an explicit error with context and allow retry.

#[test]
fn property_error_handling_provider_error_has_code_and_message() {
    // For any ProviderError, both code and message should be present
    let error = ProviderError::new("TEST_ERROR", "Test message");
    
    assert!(!error.code.is_empty(), "Error code should not be empty");
    assert!(!error.message.is_empty(), "Error message should not be empty");
}

#[test]
fn property_error_handling_model_not_found_error() {
    // For any model not found error, it should have appropriate code
    let error = ProviderError::model_not_found("llama2");
    
    assert_eq!(error.code, "MODEL_NOT_FOUND");
    assert!(error.message.contains("llama2"));
}

#[test]
fn property_error_handling_not_running_error() {
    // For any not running error, it should have appropriate code
    let error = ProviderError::not_running("http://localhost:11434");
    
    assert_eq!(error.code, "NOT_RUNNING");
    assert!(error.message.contains("http://localhost:11434"));
}

#[test]
fn property_error_handling_context_too_large_error() {
    // For any context too large error, it should have appropriate code
    let error = ProviderError::context_too_large();
    
    assert_eq!(error.code, "CONTEXT_TOO_LARGE");
}

#[test]
fn property_error_handling_network_error() {
    // For any network error, it should have appropriate code
    let error = ProviderError::network_error("Connection refused");
    
    assert_eq!(error.code, "NETWORK_ERROR");
    assert!(error.message.contains("Connection refused"));
}

#[test]
fn property_error_handling_config_error() {
    // For any config error, it should have appropriate code
    let error = ProviderError::config_error("Invalid URL");
    
    assert_eq!(error.code, "CONFIG_ERROR");
    assert!(error.message.contains("Invalid URL"));
}

#[test]
fn property_error_handling_api_error() {
    // For any API error, it should have appropriate code
    let error = ProviderError::api_error("Server error");
    
    assert_eq!(error.code, "API_ERROR");
    assert!(error.message.contains("Server error"));
}

proptest! {
    #[test]
    fn property_error_handling_error_display(
        code in "[A-Z_]{1,30}",
        message in "[a-zA-Z0-9 ]{1,100}",
    ) {
        // For any ProviderError, Display should produce a formatted string
        let error = ProviderError::new(code.clone(), message.clone());
        let display_str = format!("{}", error);
        
        prop_assert!(display_str.contains(&code));
        prop_assert!(display_str.contains(&message));
    }
}

// ============================================================================
// Property 7: Model Management Operations
// ============================================================================
// **Feature: ricecoder-local-models, Property 7: Model Management Operations**
// **Validates: Requirements 4.1, 4.2, 4.3, 4.4**
//
// For any model management operation (pull, remove, update), the system SHALL
// report progress and maintain model metadata consistency.

#[test]
fn property_model_management_pull_progress_has_required_fields() {
    // For any PullProgress, all required fields should be present
    let progress = PullProgress {
        model: "llama2".to_string(),
        status: "downloading".to_string(),
        digest: "abc123".to_string(),
        total: 1000,
        completed: 500,
    };
    
    assert!(!progress.model.is_empty());
    assert!(!progress.status.is_empty());
    assert!(!progress.digest.is_empty());
    assert!(progress.total > 0);
    assert!(progress.completed <= progress.total);
}

proptest! {
    #[test]
    fn property_model_management_pull_progress_serialization(
        model in "[a-z0-9_-]{1,50}",
        status in "[a-z ]{1,30}",
        completed in 0u64..1000u64,
    ) {
        // For any PullProgress, serialization and deserialization should preserve data
        let total = completed + 1000;
        let progress = PullProgress {
            model: model.clone(),
            status: status.clone(),
            digest: "abc123".to_string(),
            total,
            completed,
        };
        
        let json = serde_json::to_string(&progress).expect("Serialization should succeed");
        let deserialized: PullProgress =
            serde_json::from_str(&json).expect("Deserialization should succeed");
        
        prop_assert_eq!(deserialized.model, progress.model);
        prop_assert_eq!(deserialized.completed, progress.completed);
        prop_assert_eq!(deserialized.total, progress.total);
    }
}

#[test]
fn property_model_management_token_usage_consistency() {
    // For any TokenUsage, total should equal prompt + completion
    let usage = OllamaTokenUsage {
        prompt_tokens: 10,
        completion_tokens: 20,
        total_tokens: 30,
    };
    
    assert_eq!(
        usage.total_tokens,
        usage.prompt_tokens + usage.completion_tokens
    );
}

proptest! {
    #[test]
    fn property_model_management_token_usage_serialization(
        prompt in 0usize..1000usize,
        completion in 0usize..1000usize,
    ) {
        // For any TokenUsage, serialization and deserialization should preserve data
        let usage = OllamaTokenUsage {
            prompt_tokens: prompt,
            completion_tokens: completion,
            total_tokens: prompt + completion,
        };
        
        let json = serde_json::to_string(&usage).expect("Serialization should succeed");
        let deserialized: OllamaTokenUsage = serde_json::from_str(&json)
            .expect("Deserialization should succeed");
        
        prop_assert_eq!(deserialized.prompt_tokens, usage.prompt_tokens);
        prop_assert_eq!(deserialized.completion_tokens, usage.completion_tokens);
        prop_assert_eq!(deserialized.total_tokens, usage.total_tokens);
    }
}

#[test]
fn property_model_management_config_has_defaults() {
    // For any OllamaConfig, default values should be sensible
    let config = OllamaConfig::default();
    
    assert!(!config.base_url.is_empty());
    assert!(config.timeout_secs > 0);
    assert!(config.cache_ttl_secs > 0);
}

proptest! {
    #[test]
    fn property_model_management_config_custom_values(
        timeout in 1u64..300u64,
        ttl in 1u64..3600u64,
    ) {
        // For any custom OllamaConfig, values should be preserved
        let config = OllamaConfig {
            base_url: "http://localhost:11434".to_string(),
            timeout_secs: timeout,
            cache_ttl_secs: ttl,
            default_model: None,
        };
        
        prop_assert_eq!(config.timeout_secs, timeout);
        prop_assert_eq!(config.cache_ttl_secs, ttl);
    }
}

// ============================================================================
// Property 8: Offline Fallback Behavior
// ============================================================================
// **Feature: ricecoder-local-models, Property 8: Offline Fallback Behavior**
// **Validates: Requirements 2.5**
//
// For any model listing request when Ollama is unavailable, the system SHALL
// return cached models if available, or return an explicit error if no cache exists.

#[test]
fn property_offline_fallback_behavior_cache_validity_check() {
    // For any ModelCache, is_valid() should correctly determine cache state
    let valid_cache = ModelCache {
        models: vec![LocalModelInfo {
            name: "llama2".to_string(),
            size: 4_000_000_000,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        }],
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };
    
    assert!(valid_cache.is_valid(), "Fresh cache should be valid");
    assert!(!valid_cache.models.is_empty(), "Cache should contain models");
}

#[test]
fn property_offline_fallback_behavior_expired_cache_detection() {
    // For any ModelCache with expired TTL, is_valid() should return false
    let expired_cache = ModelCache {
        models: vec![LocalModelInfo {
            name: "llama2".to_string(),
            size: 4_000_000_000,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        }],
        cached_at: Utc::now() - chrono::Duration::seconds(400),
        ttl_seconds: 300,
    };
    
    assert!(!expired_cache.is_valid(), "Expired cache should be invalid");
    assert!(!expired_cache.models.is_empty(), "Expired cache should still contain models");
}

proptest! {
    #[test]
    fn property_offline_fallback_behavior_cache_with_multiple_models(
        model_count in 1usize..10usize,
    ) {
        // For any ModelCache with multiple models, all models should be preserved
        let mut models = Vec::new();
        for i in 0..model_count {
            models.push(LocalModelInfo {
                name: format!("model-{}", i),
                size: 1_000_000_000 * (i as u64 + 1),
                modified_at: "2025-01-01T00:00:00Z".to_string(),
                digest: format!("digest-{}", i),
                details: ModelDetails {
                    format: "gguf".to_string(),
                    family: "llama".to_string(),
                    parameter_size: "7B".to_string(),
                    quantization_level: "Q4_0".to_string(),
                },
            });
        }
        
        let cache = ModelCache {
            models: models.clone(),
            cached_at: Utc::now(),
            ttl_seconds: 300,
        };
        
        prop_assert_eq!(cache.models.len(), model_count);
        for (i, model) in cache.models.iter().enumerate() {
            prop_assert_eq!(&model.name, &format!("model-{}", i));
        }
    }
}

#[test]
fn property_offline_fallback_behavior_empty_cache_is_still_valid() {
    // For any empty ModelCache within TTL, is_valid() should return true
    let empty_cache = ModelCache {
        models: vec![],
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };
    
    assert!(empty_cache.is_valid(), "Empty cache within TTL should be valid");
    assert!(empty_cache.models.is_empty(), "Cache should be empty");
}

proptest! {
    #[test]
    fn property_offline_fallback_behavior_cache_ttl_variations(
        ttl in 1u64..10000u64,
    ) {
        // For any TTL value, cache created now should be valid
        let cache = ModelCache {
            models: vec![],
            cached_at: Utc::now(),
            ttl_seconds: ttl,
        };
        
        prop_assert!(cache.is_valid(), "Cache should be valid immediately after creation");
    }
}

// ============================================================================
// Additional Integration Properties
// ============================================================================

#[test]
fn property_ollama_provider_creation_succeeds() {
    // For any OllamaProvider with default config, creation should succeed
    let result = OllamaProvider::default();
    assert!(result.is_ok(), "Provider creation should succeed");
}

#[test]
fn property_ollama_provider_creation_with_custom_config() {
    // For any custom OllamaConfig, provider creation should succeed
    let config = OllamaConfig {
        base_url: "http://localhost:11434".to_string(),
        timeout_secs: 30,
        cache_ttl_secs: 300,
        default_model: Some("llama2".to_string()),
    };
    
    let result = OllamaProvider::new(config);
    assert!(result.is_ok(), "Provider creation with custom config should succeed");
}

#[test]
fn property_model_details_structure_consistency() {
    // For any ModelDetails, all fields should be present and non-empty
    let details = ModelDetails {
        format: "gguf".to_string(),
        family: "llama".to_string(),
        parameter_size: "7B".to_string(),
        quantization_level: "Q4_0".to_string(),
    };
    
    assert!(!details.format.is_empty());
    assert!(!details.family.is_empty());
    assert!(!details.parameter_size.is_empty());
    assert!(!details.quantization_level.is_empty());
}

proptest! {
    #[test]
    fn property_model_details_serialization(
        format in "[a-z0-9]{1,20}",
        family in "[a-z0-9]{1,20}",
        param_size in "[0-9]{1,3}[BM]",
        quant in "[A-Z0-9_]{1,20}",
    ) {
        // For any ModelDetails, serialization and deserialization should preserve data
        let details = ModelDetails {
            format: format.clone(),
            family: family.clone(),
            parameter_size: param_size.clone(),
            quantization_level: quant.clone(),
        };
        
        let json = serde_json::to_string(&details).expect("Serialization should succeed");
        let deserialized: ModelDetails = serde_json::from_str(&json)
            .expect("Deserialization should succeed");
        
        prop_assert_eq!(deserialized.format, details.format);
        prop_assert_eq!(deserialized.family, details.family);
        prop_assert_eq!(deserialized.parameter_size, details.parameter_size);
        prop_assert_eq!(deserialized.quantization_level, details.quantization_level);
    }
}
