use chrono::Utc;
use workspace_tools::core::abstractions::Provider;
use workspace_tools::infrastructure::providers::ollama::*;

#[test]
fn test_ollama_config_default() {
    let config = OllamaConfig::default();
    assert_eq!(config.base_url, "http://localhost:11434");
    assert_eq!(config.timeout_secs, 30);
    assert_eq!(config.cache_ttl_secs, 300);
}

#[test]
fn test_model_cache_validity() {
    let cache = ModelCache {
        models: vec![],
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };
    assert!(cache.is_valid());
}

#[test]
fn test_model_cache_expiration() {
    let cache = ModelCache {
        models: vec![],
        cached_at: Utc::now() - chrono::Duration::seconds(400),
        ttl_seconds: 300,
    };
    assert!(!cache.is_valid());
}

#[test]
fn test_ollama_provider_creation() {
    let provider = OllamaProvider::default();
    assert!(provider.is_ok());
    let provider = provider.unwrap();
    assert_eq!(provider.id(), "ollama");
    assert_eq!(provider.name(), "Ollama (Local Models)");
}

#[tokio::test]
async fn test_count_tokens() {
    let provider = OllamaProvider::default().unwrap();
    let count = provider.count_tokens("test", "hello world").await.unwrap();
    assert!(count > 0);
}

// Model management operation tests
// Requirements: 4.1, 4.2, 4.3, 4.4

#[test]
fn test_pull_progress_struct() {
    let progress = PullProgress {
        model: "llama2".to_string(),
        status: "downloading".to_string(),
        digest: "abc123".to_string(),
        total: 1000,
        completed: 500,
    };
    assert_eq!(progress.model, "llama2");
    assert_eq!(progress.completed, 500);
    assert_eq!(progress.total, 1000);
}

#[test]
fn test_pull_progress_serialization() {
    let progress = PullProgress {
        model: "llama2".to_string(),
        status: "downloading".to_string(),
        digest: "abc123".to_string(),
        total: 1000,
        completed: 500,
    };
    let json = serde_json::to_string(&progress).unwrap();
    let deserialized: PullProgress = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.model, progress.model);
    assert_eq!(deserialized.completed, progress.completed);
}

#[test]
fn test_local_model_info_serialization() {
    let model = LocalModelInfo {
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
    };
    let json = serde_json::to_string(&model).unwrap();
    let deserialized: LocalModelInfo = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.name, model.name);
    assert_eq!(deserialized.size, model.size);
}

#[test]
fn test_model_details_structure() {
    let details = ModelDetails {
        format: "gguf".to_string(),
        family: "llama".to_string(),
        parameter_size: "7B".to_string(),
        quantization_level: "Q4_0".to_string(),
    };
    assert_eq!(details.format, "gguf");
    assert_eq!(details.family, "llama");
    assert_eq!(details.parameter_size, "7B");
    assert_eq!(details.quantization_level, "Q4_0");
}

#[test]
fn test_ollama_error_conversion_to_provider_error() {
    let error = OllamaError::ModelNotFound("llama2".to_string());
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "MODEL_NOT_FOUND");
}

#[test]
fn test_ollama_error_not_running_conversion() {
    let error = OllamaError::NotRunning("http://localhost:11434".to_string());
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "NOT_RUNNING");
}

#[test]
fn test_ollama_error_load_failed_conversion() {
    let error = OllamaError::LoadFailed("model corrupted".to_string());
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "LOAD_FAILED");
}

#[test]
fn test_ollama_error_context_too_large_conversion() {
    let error = OllamaError::ContextTooLarge;
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "CONTEXT_TOO_LARGE");
}

#[test]
fn test_ollama_error_config_error_conversion() {
    let error = OllamaError::ConfigError("invalid url".to_string());
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "CONFIG_ERROR");
}

#[test]
fn test_ollama_error_api_error_conversion() {
    let error = OllamaError::ApiError("server error".to_string());
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "API_ERROR");
}

#[test]
fn test_ollama_error_timeout_conversion() {
    let error = OllamaError::Timeout;
    let provider_error = error.to_provider_error();
    assert_eq!(provider_error.code, "TIMEOUT");
}

#[test]
fn test_model_cache_with_models() {
    let models = vec![LocalModelInfo {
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
    }];

    let cache = ModelCache {
        models,
        cached_at: Utc::now(),
        ttl_seconds: 300,
    };

    assert!(cache.is_valid());
    assert_eq!(cache.models.len(), 1);
    assert_eq!(cache.models[0].name, "llama2");
}

#[test]
fn test_ollama_config_custom() {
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

#[test]
fn test_ollama_response_structure() {
    let response = OllamaResponse {
        model: "llama2".to_string(),
        response: "Hello, world!".to_string(),
        done: true,
        context: Some(vec![1, 2, 3]),
        total_duration: Some(1000000000),
        eval_count: Some(10),
        prompt_eval_count: Some(5),
    };

    assert_eq!(response.model, "llama2");
    assert_eq!(response.response, "Hello, world!");
    assert!(response.done);
    assert_eq!(response.eval_count, Some(10));
}

#[test]
fn test_ollama_response_serialization() {
    let response = OllamaResponse {
        model: "llama2".to_string(),
        response: "Hello, world!".to_string(),
        done: true,
        context: Some(vec![1, 2, 3]),
        total_duration: Some(1000000000),
        eval_count: Some(10),
        prompt_eval_count: Some(5),
    };

    let json = serde_json::to_string(&response).unwrap();
    let deserialized: OllamaResponse = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.model, response.model);
    assert_eq!(deserialized.response, response.response);
    assert_eq!(deserialized.done, response.done);
}

#[test]
fn test_ollama_token_usage_structure() {
    let usage = OllamaTokenUsage {
        prompt_tokens: 10,
        completion_tokens: 20,
        total_tokens: 30,
    };

    assert_eq!(usage.prompt_tokens, 10);
    assert_eq!(usage.completion_tokens, 20);
    assert_eq!(usage.total_tokens, 30);
}

#[test]
fn test_ollama_token_usage_serialization() {
    let usage = OllamaTokenUsage {
        prompt_tokens: 10,
        completion_tokens: 20,
        total_tokens: 30,
    };

    let json = serde_json::to_string(&usage).unwrap();
    let deserialized: OllamaTokenUsage = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.prompt_tokens, usage.prompt_tokens);
    assert_eq!(deserialized.completion_tokens, usage.completion_tokens);
    assert_eq!(deserialized.total_tokens, usage.total_tokens);
}
