# LLM Integration Usage Examples

This document provides practical examples for using the LLM Integration API in various scenarios.

## Table of Contents

1. [Basic LLM Refinement](#basic-llm-refinement)
2. [Custom LLM Client Implementation](#custom-llm-client-implementation)
3. [Custom Output Validator](#custom-output-validator)
4. [Custom Progress Feedback](#custom-progress-feedback)
5. [Configuration and Setup](#configuration-and-setup)
6. [Error Handling](#error-handling)
7. [Advanced Scenarios](#advanced-scenarios)

## Basic LLM Refinement

### Simple Refinement with Default Configuration

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create configuration
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Initialize API
    let api = LLMIntegrationAPI::new(config).await?;

    // Code to refine
    let code = r#"
fn calculate_sum(numbers: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum = sum + n;
    }
    sum
}
"#;

    // Create refinement context
    let context = LLMContext::new(
        "my-project".to_string(),
        "math.rs".to_string(),
        "Rust".to_string(),
    );

    // Refine code
    let result = api.refine_code(code, &context).await?;

    // Handle result
    if result.used_llm {
        println!("Refined code:\n{}", result.refined_code);
        println!("Confidence: {}", result.confidence);
        println!("Changes: {:?}", result.changes_made);
    } else {
        println!("Fallback reason: {:?}", result.fallback_reason);
        println!("Using original code");
    }

    Ok(())
}
```

### Refinement with CLI Feedback

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Create API with CLI feedback
    let api = LLMIntegrationAPI::new_with_cli_feedback(config).await?;

    let code = "fn main() { println!(\"Hello\"); }";
    let context = LLMContext::new(
        "my-project".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );

    // Refine code with progress feedback
    let result = api.refine_code(code, &context).await?;

    println!("Result: {:?}", result);

    Ok(())
}
```

### Conditional Refinement Based on Availability

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config).await?;

    let code = "fn main() {}";
    let context = LLMContext::new(
        "my-project".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );

    // Check availability before refinement
    if api.is_available().await {
        println!("LLM is available, attempting refinement...");
        let result = api.refine_code(code, &context).await?;
        println!("Refined code: {}", result.refined_code);
    } else {
        println!("LLM is unavailable, using original code");
    }

    Ok(())
}
```

## Custom LLM Client Implementation

### Implementing a Custom LLM Client

```rust
use automation::llm_integration::{
    LLMClient, LLMResponse, HealthStatus, LLMCapabilities, LLMContext, LLMError, Result,
};
use async_trait::async_trait;

/// Custom LLM client for a proprietary LLM platform
pub struct CustomLLMClient {
    endpoint: String,
    api_key: String,
}

impl CustomLLMClient {
    pub fn new(endpoint: String, api_key: String) -> Self {
        Self { endpoint, api_key }
    }
}

#[async_trait]
impl LLMClient for CustomLLMClient {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse> {
        // Make HTTP request to custom LLM platform
        let client = reqwest::Client::new();
        let response = client
            .post(&format!("{}/refine", self.endpoint))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&serde_json::json!({
                "code": code,
                "language": context.language,
                "project": context.project_name,
            }))
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(e.to_string()))?;

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| LLMError::ParseError(e.to_string()))?;

        Ok(LLMResponse {
            refined_code: data["refined_code"]
                .as_str()
                .unwrap_or(code)
                .to_string(),
            suggestions: data["suggestions"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            confidence: data["confidence"].as_f64().unwrap_or(0.5) as f32,
            changes_made: data["changes"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            execution_time_ms: data["execution_time_ms"].as_u64().unwrap_or(0),
        })
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        let client = reqwest::Client::new();
        match client
            .get(&format!("{}/health", self.endpoint))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => Ok(HealthStatus::Healthy),
            Ok(_) => Ok(HealthStatus::Degraded),
            Err(_) => Ok(HealthStatus::Unavailable),
        }
    }

    fn get_capabilities(&self) -> LLMCapabilities {
        LLMCapabilities {
            supported_languages: vec![
                "Rust".to_string(),
                "Python".to_string(),
                "TypeScript".to_string(),
                "Go".to_string(),
            ],
            max_code_length: 50000,
            refinement_types: vec![
                "formatting".to_string(),
                "optimization".to_string(),
                "documentation".to_string(),
            ],
        }
    }
}

// Usage
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let custom_client = CustomLLMClient::new(
        "https://api.custom-llm.com".to_string(),
        "your-api-key".to_string(),
    );

    // Use custom client with executor
    // ...

    Ok(())
}
```

## Custom Output Validator

### Implementing a Custom Output Validator

```rust
use automation::llm_integration::{
    OutputValidator, ValidationResult, ValidationIssue, IssueSeverity, LLMError, Result,
};
use async_trait::async_trait;

/// Custom validator that checks for specific code patterns
pub struct PatternBasedValidator {
    forbidden_patterns: Vec<String>,
    required_patterns: Vec<String>,
}

impl PatternBasedValidator {
    pub fn new(forbidden: Vec<String>, required: Vec<String>) -> Self {
        Self {
            forbidden_patterns: forbidden,
            required_patterns: required,
        }
    }
}

#[async_trait]
impl OutputValidator for PatternBasedValidator {
    async fn validate(
        &self,
        _original: &str,
        refined: &str,
        _requirements: &[String],
    ) -> Result<ValidationResult> {
        let mut issues = Vec::new();

        // Check for forbidden patterns
        for pattern in &self.forbidden_patterns {
            if refined.contains(pattern) {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Error,
                    description: format!("Forbidden pattern found: {}", pattern),
                    location: None,
                    suggestion: Some(format!("Remove usage of {}", pattern)),
                });
            }
        }

        // Check for required patterns
        for pattern in &self.required_patterns {
            if !refined.contains(pattern) {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Warning,
                    description: format!("Required pattern missing: {}", pattern),
                    location: None,
                    suggestion: Some(format!("Add usage of {}", pattern)),
                });
            }
        }

        Ok(ValidationResult {
            is_valid: issues.iter().all(|i| i.severity != IssueSeverity::Error),
            issues,
            breaking_changes: vec![],
            confidence: 0.95,
        })
    }

    fn validate_syntax(&self, code: &str) -> Result<()> {
        // Simple syntax check: ensure code is not empty and has balanced braces
        if code.trim().is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();

        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                "Unbalanced braces in code".to_string(),
            ));
        }

        Ok(())
    }

    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>> {
        let mut changes = Vec::new();

        // Check if function signatures changed
        let original_funcs: Vec<&str> = original
            .lines()
            .filter(|l| l.contains("fn "))
            .collect();
        let refined_funcs: Vec<&str> = refined
            .lines()
            .filter(|l| l.contains("fn "))
            .collect();

        if original_funcs.len() != refined_funcs.len() {
            changes.push("Number of functions changed".to_string());
        }

        Ok(changes)
    }
}

// Usage
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let validator = PatternBasedValidator::new(
        vec!["unsafe".to_string(), "unwrap".to_string()],
        vec!["#[test]".to_string()],
    );

    let original = "fn main() {}";
    let refined = "fn main() { println!(\"Hello\"); }";

    let result = validator.validate(original, refined, &[]).await?;

    println!("Valid: {}", result.is_valid);
    for issue in result.issues {
        println!("Issue: {}", issue.description);
    }

    Ok(())
}
```

## Custom Progress Feedback

### Implementing Custom Progress Feedback

```rust
use automation::llm_integration::{ProgressFeedback, RefinementStage, RefinementResult};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Custom feedback handler that logs to a file
pub struct FileProgressFeedback {
    file_path: String,
    log: Arc<Mutex<Vec<String>>>,
}

impl FileProgressFeedback {
    pub fn new(file_path: String) -> Self {
        Self {
            file_path,
            log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    async fn write_log(&self, message: String) {
        let mut log = self.log.lock().await;
        log.push(message);
    }

    pub async fn flush(&self) -> std::io::Result<()> {
        let log = self.log.lock().await;
        let content = log.join("\n");
        std::fs::write(&self.file_path, content)?;
        Ok(())
    }
}

impl ProgressFeedback for FileProgressFeedback {
    fn report_progress(&self, stage: RefinementStage, message: &str) {
        let stage_name = match stage {
            RefinementStage::Initializing => "INIT",
            RefinementStage::PreparingContext => "PREP",
            RefinementStage::SendingToLLM => "SEND",
            RefinementStage::ProcessingByLLM => "PROC",
            RefinementStage::ValidatingOutput => "VALD",
            RefinementStage::Complete => "DONE",
        };

        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let log_message = format!("[{}] {} - {}", timestamp, stage_name, message);

        // Use tokio::spawn to avoid blocking
        let log = self.log.clone();
        tokio::spawn(async move {
            let mut l = log.lock().await;
            l.push(log_message);
        });
    }

    fn report_completion(&self, result: &RefinementResult) {
        let message = format!(
            "Refinement complete - Used LLM: {}, Confidence: {:.2}",
            result.used_llm, result.confidence
        );
        let log = self.log.clone();
        tokio::spawn(async move {
            let mut l = log.lock().await;
            l.push(message);
        });
    }

    fn report_error(&self, error: &str) {
        let message = format!("ERROR: {}", error);
        let log = self.log.clone();
        tokio::spawn(async move {
            let mut l = log.lock().await;
            l.push(message);
        });
    }
}

// Usage
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let feedback = Arc::new(FileProgressFeedback::new("refinement.log".to_string()));

    // Use with API
    let config = LLMConfig::ollama("http://localhost:11434".to_string());
    let api = LLMIntegrationAPI::new_with_feedback(config, feedback.clone()).await?;

    // ... perform refinement ...

    // Flush logs to file
    feedback.flush().await?;

    Ok(())
}
```

## Configuration and Setup

### Loading Configuration from Environment

```rust
use automation::llm_integration::LLMIntegrationAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set environment variables
    std::env::set_var("LLM_ENABLED", "true");
    std::env::set_var("LLM_PLATFORM", "ollama");
    std::env::set_var("LLM_ENDPOINT", "http://localhost:11434");
    std::env::set_var("LLM_TIMEOUT_MS", "30000");
    std::env::set_var("LLM_CONFIDENCE_THRESHOLD", "0.6");
    std::env::set_var("LLM_MAX_RETRIES", "3");

    // Load configuration from environment
    let config = LLMIntegrationAPI::load_config_from_env();

    // Create API
    let api = LLMIntegrationAPI::new(config).await?;

    // Validate configuration
    api.validate_config()?;

    println!("Configuration loaded successfully");

    Ok(())
}
```

### Loading Configuration from File

```rust
use automation::llm_integration::LLMIntegrationAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration from TOML file
    let config = LLMIntegrationAPI::load_config_from_file("llm-config.toml")?;

    // Create API
    let api = LLMIntegrationAPI::new(config).await?;

    // Validate configuration
    api.validate_config()?;

    println!("Configuration loaded from file");

    Ok(())
}
```

**Configuration File (llm-config.toml):**

```toml
[llm]
enabled = true
platform = "ollama"
endpoint = "http://localhost:11434"
timeout_ms = 30000
confidence_threshold = 0.6
max_retries = 3
```

### Programmatic Configuration

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create configuration programmatically
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    // Create API
    let api = LLMIntegrationAPI::new(config).await?;

    println!("API initialized with custom configuration");

    Ok(())
}
```

## Error Handling

### Comprehensive Error Handling

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext, LLMError};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = match LLMIntegrationAPI::new(config).await {
        Ok(api) => api,
        Err(LLMError::ConfigError(msg)) => {
            eprintln!("Configuration error: {}", msg);
            return Err("Failed to initialize API".into());
        }
        Err(e) => {
            eprintln!("Initialization error: {}", e);
            return Err("Failed to initialize API".into());
        }
    };

    let code = "fn main() {}";
    let context = LLMContext::new(
        "my-project".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );

    match api.refine_code(code, &context).await {
        Ok(result) => {
            if result.used_llm {
                println!("Refined code:\n{}", result.refined_code);
            } else {
                println!("Fallback reason: {:?}", result.fallback_reason);
            }
        }
        Err(LLMError::Timeout(_)) => {
            eprintln!("LLM operation timed out");
        }
        Err(LLMError::Unavailable(msg)) => {
            eprintln!("LLM is unavailable: {}", msg);
        }
        Err(LLMError::InvalidOutput(msg)) => {
            eprintln!("LLM produced invalid output: {}", msg);
        }
        Err(LLMError::NetworkError(msg)) => {
            eprintln!("Network error: {}", msg);
        }
        Err(e) => {
            eprintln!("Unexpected error: {}", e);
        }
    }

    Ok(())
}
```

## Advanced Scenarios

### Batch Code Refinement

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config).await?;

    let code_samples = vec![
        ("main.rs", "fn main() {}"),
        ("lib.rs", "pub fn add(a: i32, b: i32) -> i32 { a + b }"),
        ("utils.rs", "fn format_string(s: &str) -> String { s.to_string() }"),
    ];

    for (file_name, code) in code_samples {
        let context = LLMContext::new(
            "my-project".to_string(),
            file_name.to_string(),
            "Rust".to_string(),
        );

        match api.refine_code(code, &context).await {
            Ok(result) => {
                println!("File: {}", file_name);
                println!("Used LLM: {}", result.used_llm);
                println!("Confidence: {}", result.confidence);
                println!("---");
            }
            Err(e) => {
                eprintln!("Error refining {}: {}", file_name, e);
            }
        }
    }

    Ok(())
}
```

### Refinement with Retry Logic

```rust
use automation::llm_integration::{LLMIntegrationAPI, LLMConfig, LLMPlatform, LLMContext};

async fn refine_with_retry(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
    max_retries: u32,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut retries = 0;

    loop {
        match api.refine_code(code, context).await {
            Ok(result) => {
                if result.used_llm {
                    return Ok(result.refined_code);
                } else if retries < max_retries {
                    retries += 1;
                    println!("Retry {} of {}", retries, max_retries);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                } else {
                    return Ok(code.to_string());
                }
            }
            Err(e) => {
                if retries < max_retries {
                    retries += 1;
                    println!("Error (retry {} of {}): {}", retries, max_retries, e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                } else {
                    return Err(Box::new(e));
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config).await?;

    let code = "fn main() {}";
    let context = LLMContext::new(
        "my-project".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );

    let refined_code = refine_with_retry(&api, code, &context, 3).await?;
    println!("Final code:\n{}", refined_code);

    Ok(())
}
```

## Summary

These examples demonstrate:

- **Basic Refinement**: Simple code refinement with default configuration
- **Custom Clients**: Implementing custom LLM clients for proprietary platforms
- **Custom Validators**: Creating custom validators for specific requirements
- **Custom Feedback**: Implementing custom progress feedback handlers
- **Configuration**: Loading configuration from environment, files, or programmatically
- **Error Handling**: Comprehensive error handling for various failure scenarios
- **Advanced Scenarios**: Batch processing and retry logic

For more information, see the [API Documentation](./llm-integration-api.md) and [Troubleshooting Guide](./llm-integration-troubleshooting.md).
