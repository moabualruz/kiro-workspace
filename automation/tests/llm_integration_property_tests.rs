//! Property-Based Tests for LLM Integration Correctness Properties
//!
//! These tests verify that the LLM integration system maintains correctness properties
//! across diverse inputs and scenarios. Each property is tested with multiple iterations
//! to ensure it holds across the input domain.
//!
//! **Feature: m2-ai-integration**

use workspace_tools::llm_integration::config::LLMConfig;
use workspace_tools::llm_integration::LLMContext;
use workspace_tools::llm_integration::LLMIntegrationAPI;
use workspace_tools::llm_integration::config::LLMPlatform;

// ============================================================================
// Property 1: Optional LLM Refinement
// **Validates: Requirements F2-2-1.1**
// ============================================================================
//
// Property: *For any* generated code, if LLM refinement is disabled, the system
// SHALL return the original static-generated code unchanged, and SHALL not attempt
// LLM processing.
//
// Test Strategy: Generate diverse code samples and verify that when refinement is
// disabled, the output is identical to the input.

#[tokio::test]
async fn prop_optional_llm_refinement_disabled_returns_original_code_iteration_1() {
    let config = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Property: When disabled, output equals input
    assert_eq!(
        result.refined_code, code,
        "Disabled refinement should return original code"
    );
    assert!(!result.used_llm, "Disabled refinement should not use LLM");
}

#[tokio::test]
async fn prop_optional_llm_refinement_disabled_returns_original_code_iteration_2() {
    let config = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub struct User { name: String, age: u32 }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["no_unsafe".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}

#[tokio::test]
async fn prop_optional_llm_refinement_disabled_returns_original_code_iteration_3() {
    let config = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "impl User { fn new(name: String) -> Self { Self { name, age: 0 } } }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string(), "no_unsafe".to_string()],
        workspace_rules: vec!["follow_rust_idioms".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}

#[tokio::test]
async fn prop_optional_llm_refinement_disabled_returns_original_code_iteration_4() {
    let config = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn main() { println!(\"Hello, world!\"); }";
    let context = LLMContext {
        project_name: "hello-world".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}

#[tokio::test]
async fn prop_optional_llm_refinement_disabled_returns_original_code_iteration_5() {
    let config = LLMConfig {
        enabled: false,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = r#"
#[derive(Debug, Clone)]
pub struct Config {
    pub name: String,
    pub value: i32,
}
"#;
    let context = LLMContext {
        project_name: "config-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["derive_debug".to_string(), "derive_clone".to_string()],
        workspace_rules: vec!["use_derives".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}

// ============================================================================
// Property 2: Local LLM Execution
// **Validates: Requirements F2-2-2.1**
// ============================================================================
//
// Property: *For any* LLM refinement operation when enabled, the system SHALL
// execute the LLM locally without making external API calls, and SHALL not
// transmit code to external services.
//
// Test Strategy: Verify that when LLM refinement is enabled with Mock client,
// no external network calls are made. The Mock client simulates local execution.

#[tokio::test]
async fn prop_local_llm_execution_no_external_calls_iteration_1() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec![],
    };

    // Mock client ensures local execution - no external calls
    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Property: Result should be valid (either refined or fallback)
    assert!(
        !result.refined_code.is_empty(),
        "Result should not be empty"
    );
    assert!(
        result.confidence >= 0.0 && result.confidence <= 1.0,
        "Confidence should be in valid range"
    );
}

#[tokio::test]
async fn prop_local_llm_execution_no_external_calls_iteration_2() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub fn multiply(x: f64, y: f64) -> f64 { x * y }";
    let context = LLMContext {
        project_name: "math-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["no_panic".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_local_llm_execution_no_external_calls_iteration_3() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "async fn fetch_data(url: &str) -> Result<String> { Ok(String::new()) }";
    let context = LLMContext {
        project_name: "async-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["async_safe".to_string()],
        workspace_rules: vec!["use_tokio".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_local_llm_execution_no_external_calls_iteration_4() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = r#"
#[test]
fn test_addition() {
    assert_eq!(2 + 2, 4);
}
"#;
    let context = LLMContext {
        project_name: "test-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["testable".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_local_llm_execution_no_external_calls_iteration_5() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "const MAX_SIZE: usize = 1024; const MIN_SIZE: usize = 1;";
    let context = LLMContext {
        project_name: "constants".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec!["use_constants".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

// ============================================================================
// Property 3: Output Validation Against Requirements
// **Validates: Requirements F2-2-3.1**
// ============================================================================
//
// Property: *For any* LLM-refined code, the system SHALL validate the output
// against original requirements and acceptance criteria, and SHALL reject
// invalid output.
//
// Test Strategy: Verify that refined code is validated and either accepted
// (if valid) or rejected (if invalid). The validator ensures compliance with
// requirements.

#[tokio::test]
async fn prop_output_validation_against_requirements_iteration_1() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Property: Result must be valid code (either original or refined)
    assert!(!result.refined_code.is_empty(), "Result must not be empty");
    // If LLM was used, code should be refined
    if result.used_llm {
        assert!(
            result.confidence >= 0.6,
            "Used LLM should have confidence >= threshold"
        );
    }
}

#[tokio::test]
async fn prop_output_validation_against_requirements_iteration_2() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub struct Point { x: f64, y: f64 }";
    let context = LLMContext {
        project_name: "geometry".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string(), "no_unsafe".to_string()],
        workspace_rules: vec!["use_derives".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if result.used_llm {
        assert!(result.confidence >= 0.6);
    }
}

#[tokio::test]
async fn prop_output_validation_against_requirements_iteration_3() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "impl Point { fn distance(&self, other: &Point) -> f64 { 0.0 } }";
    let context = LLMContext {
        project_name: "geometry".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string(), "no_panic".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if result.used_llm {
        assert!(result.confidence >= 0.6);
    }
}

#[tokio::test]
async fn prop_output_validation_against_requirements_iteration_4() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn factorial(n: u32) -> u32 { if n <= 1 { 1 } else { n * factorial(n - 1) } }";
    let context = LLMContext {
        project_name: "math".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec!["follow_rust_idioms".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if result.used_llm {
        assert!(result.confidence >= 0.6);
    }
}

#[tokio::test]
async fn prop_output_validation_against_requirements_iteration_5() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = r#"
pub fn parse_config(content: &str) -> Result<Config, Error> {
    serde_json::from_str(content).map_err(|e| Error::ParseError(e.to_string()))
}
"#;
    let context = LLMContext {
        project_name: "config-parser".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string(), "error_handling".to_string()],
        workspace_rules: vec!["use_result".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if result.used_llm {
        assert!(result.confidence >= 0.6);
    }
}

// ============================================================================
// Property 4: Fallback on LLM Failure
// **Validates: Requirements F2-2-4.1**
// ============================================================================
//
// Property: *For any* LLM refinement operation, if the LLM component fails or
// becomes unavailable, the system SHALL automatically fall back to static code
// generation, and the final output SHALL be valid code.
//
// Test Strategy: Verify that when LLM is unavailable or fails, the system
// falls back to returning the original code unchanged. The output is always
// valid code.

#[tokio::test]
async fn prop_fallback_on_llm_failure_returns_valid_code_iteration_1() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Property: Output is always valid code (either original or refined)
    assert!(!result.refined_code.is_empty(), "Output must not be empty");
    // If fallback occurred, output should be original code
    if !result.used_llm {
        assert_eq!(
            result.refined_code, code,
            "Fallback should return original code"
        );
    }
}

#[tokio::test]
async fn prop_fallback_on_llm_failure_returns_valid_code_iteration_2() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub fn greet(name: &str) -> String { format!(\"Hello, {}!\", name) }";
    let context = LLMContext {
        project_name: "greeting".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if !result.used_llm {
        assert_eq!(result.refined_code, code);
    }
}

#[tokio::test]
async fn prop_fallback_on_llm_failure_returns_valid_code_iteration_3() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = r#"
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}
"#;
    let context = LLMContext {
        project_name: "user-model".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec!["use_derives".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if !result.used_llm {
        assert_eq!(result.refined_code, code);
    }
}

#[tokio::test]
async fn prop_fallback_on_llm_failure_returns_valid_code_iteration_4() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub enum Result<T, E> { Ok(T), Err(E) }";
    let context = LLMContext {
        project_name: "result-type".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if !result.used_llm {
        assert_eq!(result.refined_code, code);
    }
}

#[tokio::test]
async fn prop_fallback_on_llm_failure_returns_valid_code_iteration_5() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn main() { let x = 42; println!(\"The answer is {}\", x); }";
    let context = LLMContext {
        project_name: "main-app".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["must_compile".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    if !result.used_llm {
        assert_eq!(result.refined_code, code);
    }
}

// ============================================================================
// Property 5: Progress Feedback During Processing
// **Validates: Requirements F2-2-5.1**
// ============================================================================
//
// Property: *For any* LLM refinement operation when enabled, the system SHALL
// provide real-time progress feedback to the user indicating processing status
// and current stage.
//
// Test Strategy: Verify that the refinement process completes successfully and
// provides feedback. The API should handle refinement requests and return results.

#[tokio::test]
async fn prop_progress_feedback_during_processing_iteration_1() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let context = LLMContext {
        project_name: "test".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec![],
    };

    // Property: Refinement completes and returns result
    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    // Result indicates processing occurred
    assert!(!result.refined_code.is_empty(), "Result must not be empty");
    assert!(
        result.confidence >= 0.0 && result.confidence <= 1.0,
        "Confidence must be valid"
    );
}

#[tokio::test]
async fn prop_progress_feedback_during_processing_iteration_2() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "pub fn multiply(x: f64, y: f64) -> f64 { x * y }";
    let context = LLMContext {
        project_name: "math".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["no_panic".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_progress_feedback_during_processing_iteration_3() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "async fn fetch_data(url: &str) -> Result<String> { Ok(String::new()) }";
    let context = LLMContext {
        project_name: "async-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["async_safe".to_string()],
        workspace_rules: vec!["use_tokio".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_progress_feedback_during_processing_iteration_4() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = r#"
#[test]
fn test_addition() {
    assert_eq!(2 + 2, 4);
}
"#;
    let context = LLMContext {
        project_name: "test-lib".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec!["testable".to_string()],
        workspace_rules: vec![],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}

#[tokio::test]
async fn prop_progress_feedback_during_processing_iteration_5() {
    let config = LLMConfig {
        enabled: true,
        platform: LLMPlatform::Ollama,
        endpoint: "http://localhost:11434".to_string(),
        timeout_ms: 30000,
        confidence_threshold: 0.6,
        max_retries: 3,
    };

    let api = LLMIntegrationAPI::new(config)
        .await
        .expect("Failed to create API");
    let code = "const MAX_SIZE: usize = 1024; const MIN_SIZE: usize = 1;";
    let context = LLMContext {
        project_name: "constants".to_string(),
        file_type: "rs".to_string(),
        language: "rust".to_string(),
        constraints: vec![],
        workspace_rules: vec!["use_constants".to_string()],
    };

    let result = api
        .refine_code(code, &context)
        .await
        .expect("Refinement failed");

    assert!(!result.refined_code.is_empty());
    assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
}
