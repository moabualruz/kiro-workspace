# LLM Integration Best Practices Guide

This guide provides best practices for using the LLM Integration feature effectively and reliably.

## Table of Contents

1. [When to Use LLM Refinement](#when-to-use-llm-refinement)
2. [Configuration Best Practices](#configuration-best-practices)
3. [Handling Edge Cases](#handling-edge-cases)
4. [Extending with Custom Implementations](#extending-with-custom-implementations)
5. [Performance Best Practices](#performance-best-practices)
6. [Security Best Practices](#security-best-practices)
7. [Testing Best Practices](#testing-best-practices)

## When to Use LLM Refinement

### Ideal Use Cases

**1. Code Quality Improvement**

- Refactoring existing code for readability
- Improving code style and formatting
- Adding documentation and comments
- Optimizing performance-critical sections

```rust
// Good use case: Improve code quality
let code = r#"
fn calc(x: i32, y: i32) -> i32 {
    let mut r = 0;
    for i in 0..x {
        r = r + y;
    }
    r
}
"#;

let context = LLMContext::new(
    "project".to_string(),
    "math.rs".to_string(),
    "Rust".to_string(),
);

let result = api.refine_code(code, &context).await?;
// LLM might suggest: Use iterator instead of loop, add documentation
```

**2. Code Generation Enhancement**

- Improving generated code quality
- Adding error handling to generated code
- Optimizing generated algorithms
- Adding tests to generated code

```rust
// Good use case: Enhance generated code
let generated_code = generate_crud_operations(&model);
let context = LLMContext::new(
    "project".to_string(),
    "generated.rs".to_string(),
    "Rust".to_string(),
);

let result = api.refine_code(&generated_code, &context).await?;
// LLM might add error handling, validation, logging
```

**3. Code Review Assistance**

- Identifying potential issues
- Suggesting improvements
- Checking for best practices
- Validating against standards

```rust
// Good use case: Code review assistance
let code_to_review = read_file("src/main.rs")?;
let context = LLMContext::new(
    "project".to_string(),
    "main.rs".to_string(),
    "Rust".to_string(),
);

let result = api.refine_code(&code_to_review, &context).await?;
// LLM might identify issues and suggest improvements
```

### When NOT to Use LLM Refinement

**1. Critical Security Code**

- Authentication and authorization logic
- Cryptographic implementations
- Security-sensitive operations

```rust
// Bad use case: Security-critical code
let security_code = r#"
fn verify_password(input: &str, hash: &str) -> bool {
    // Never use LLM for security-critical code
    input == hash  // This is obviously wrong, but LLM might not catch it
}
"#;

// Instead, use well-tested libraries and manual review
```

**2. Performance-Critical Code**

- Hot loops and tight algorithms
- Real-time processing
- Low-latency operations

```rust
// Bad use case: Performance-critical code
let perf_code = r#"
fn process_million_items(items: Vec<Item>) -> Vec<Result> {
    // LLM might suggest readable but slower code
    items.iter().map(|item| process(item)).collect()
}
"#;

// Instead, benchmark and optimize manually
```

**3. Untested Generated Code**

- Code without test coverage
- Code without validation
- Code without review

```rust
// Bad use case: Untested code
let untested_code = generate_complex_algorithm();
let result = api.refine_code(&untested_code, &context).await?;
// Refined code might have bugs without tests

// Instead, write tests first, then refine
```

## Configuration Best Practices

### Best Practice 1: Use Environment-Based Configuration

**Recommendation:**

- Use environment variables for deployment
- Use configuration files for development
- Use programmatic configuration for testing

```rust
// Development: Load from file
let config = LLMIntegrationAPI::load_config_from_file("llm-config.toml")?;

// Production: Load from environment
let config = LLMIntegrationAPI::load_config_from_env();

// Testing: Create programmatically
let config = LLMConfig {
    enabled: true,
    platform: LLMPlatform::Ollama,
    endpoint: "http://localhost:11434".to_string(),
    timeout_ms: 30000,
    confidence_threshold: 0.6,
    max_retries: 3,
};
```

### Best Practice 2: Validate Configuration on Startup

**Recommendation:**

- Validate configuration immediately after loading
- Fail fast if configuration is invalid
- Log configuration for debugging

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LLMIntegrationAPI::load_config_from_env();
    
    // Validate configuration
    if config.timeout_ms == 0 {
        return Err("Timeout must be greater than 0".into());
    }
    
    if config.confidence_threshold < 0.0 || config.confidence_threshold > 1.0 {
        return Err("Confidence threshold must be 0.0-1.0".into());
    }
    
    // Log configuration
    println!("LLM Configuration:");
    println!("  Enabled: {}", config.enabled);
    println!("  Platform: {:?}", config.platform);
    println!("  Endpoint: {}", config.endpoint);
    
    let api = LLMIntegrationAPI::new(config).await?;
    
    Ok(())
}
```

### Best Practice 3: Use Appropriate Timeout Values

**Recommendation:**

- Small code (< 1KB): 10-15 seconds
- Medium code (1-10KB): 20-30 seconds
- Large code (> 10KB): 30-60 seconds
- Adjust based on LLM platform performance

```rust
fn calculate_timeout(code_size: usize) -> u64 {
    match code_size {
        0..=1000 => 10000,
        1001..=10000 => 20000,
        10001..=50000 => 30000,
        _ => 60000,
    }
}

let timeout_ms = calculate_timeout(code.len());
let config = LLMConfig {
    timeout_ms,
    ..Default::default()
};
```

### Best Practice 4: Set Appropriate Confidence Threshold

**Recommendation:**

- Conservative (0.8-1.0): Only accept high-confidence results
- Balanced (0.6-0.8): Accept most results
- Permissive (0.4-0.6): Accept lower-confidence results

```rust
// Conservative: Only accept high-confidence results
let config = LLMConfig {
    confidence_threshold: 0.85,
    ..Default::default()
};

// Balanced: Accept most results
let config = LLMConfig {
    confidence_threshold: 0.65,
    ..Default::default()
};

// Permissive: Accept lower-confidence results
let config = LLMConfig {
    confidence_threshold: 0.50,
    ..Default::default()
};
```

## Handling Edge Cases

### Edge Case 1: Very Large Code

**Problem:**

- Code exceeds LLM token limits
- Refinement times out
- Memory usage increases

**Solution:**

```rust
const MAX_CODE_SIZE: usize = 50000;

async fn refine_code_safe(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    if code.len() > MAX_CODE_SIZE {
        // Split into smaller chunks
        let chunks: Vec<&str> = code.split("\n\n").collect();
        let mut refined_chunks = Vec::new();
        
        for chunk in chunks {
            if chunk.len() > MAX_CODE_SIZE {
                // Skip very large chunks
                refined_chunks.push(chunk.to_string());
            } else {
                let result = api.refine_code(chunk, context).await?;
                refined_chunks.push(result.refined_code);
            }
        }
        
        Ok(refined_chunks.join("\n\n"))
    } else {
        let result = api.refine_code(code, context).await?;
        Ok(result.refined_code)
    }
}
```

### Edge Case 2: Empty or Minimal Code

**Problem:**

- Code is too small to refine meaningfully
- LLM might not provide useful suggestions
- Refinement might be slower than static generation

**Solution:**

```rust
const MIN_CODE_SIZE: usize = 50;

async fn refine_code_safe(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    if code.len() < MIN_CODE_SIZE {
        // Code is too small, skip refinement
        return Ok(code.to_string());
    }
    
    let result = api.refine_code(code, context).await?;
    Ok(result.refined_code)
}
```

### Edge Case 3: Unsupported Languages

**Problem:**

- LLM doesn't support the language
- Refinement produces invalid code
- Validation fails

**Solution:**

```rust
const SUPPORTED_LANGUAGES: &[&str] = &["Rust", "Python", "TypeScript", "Go"];

async fn refine_code_safe(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    if !SUPPORTED_LANGUAGES.contains(&context.language.as_str()) {
        // Language not supported, skip refinement
        println!("Language {} not supported, skipping refinement", context.language);
        return Ok(code.to_string());
    }
    
    let result = api.refine_code(code, context).await?;
    Ok(result.refined_code)
}
```

### Edge Case 4: LLM Unavailability

**Problem:**

- LLM platform is down
- Network is unavailable
- Refinement fails

**Solution:**

```rust
async fn refine_code_with_fallback(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    // Check availability first
    if !api.is_available().await {
        println!("LLM is unavailable, using original code");
        return Ok(code.to_string());
    }
    
    match api.refine_code(code, context).await {
        Ok(result) => {
            if result.used_llm {
                Ok(result.refined_code)
            } else {
                println!("Fallback: {}", result.fallback_reason.unwrap_or_default());
                Ok(code.to_string())
            }
        }
        Err(e) => {
            println!("Refinement error: {}, using original code", e);
            Ok(code.to_string())
        }
    }
}
```

## Extending with Custom Implementations

### Custom LLM Client

**When to Implement:**

- Using a proprietary LLM platform
- Integrating with a custom LLM service
- Adding platform-specific features

```rust
use automation::llm_integration::{LLMClient, LLMResponse, HealthStatus, LLMCapabilities, LLMContext, LLMError, Result};
use async_trait::async_trait;

pub struct MyCustomLLMClient {
    endpoint: String,
    model: String,
}

#[async_trait]
impl LLMClient for MyCustomLLMClient {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse> {
        // Implement custom refinement logic
        Ok(LLMResponse {
            refined_code: code.to_string(),
            suggestions: vec![],
            confidence: 0.9,
            changes_made: vec![],
            execution_time_ms: 100,
        })
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        // Implement custom health check
        Ok(HealthStatus::Healthy)
    }

    fn get_capabilities(&self) -> LLMCapabilities {
        // Return custom capabilities
        LLMCapabilities {
            supported_languages: vec!["Rust".to_string()],
            max_code_length: 50000,
            refinement_types: vec!["formatting".to_string()],
        }
    }
}
```

### Custom Output Validator

**When to Implement:**

- Need domain-specific validation
- Enforcing custom rules
- Checking for specific patterns

```rust
use automation::llm_integration::{OutputValidator, ValidationResult, ValidationIssue, IssueSeverity, LLMError, Result};
use async_trait::async_trait;

pub struct MyCustomValidator;

#[async_trait]
impl OutputValidator for MyCustomValidator {
    async fn validate(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<ValidationResult> {
        // Implement custom validation logic
        Ok(ValidationResult {
            is_valid: true,
            issues: vec![],
            breaking_changes: vec![],
            confidence: 0.95,
        })
    }

    fn validate_syntax(&self, code: &str) -> Result<()> {
        // Implement custom syntax validation
        Ok(())
    }

    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>> {
        // Implement custom breaking change detection
        Ok(vec![])
    }
}
```

### Custom Progress Feedback

**When to Implement:**

- Need custom progress reporting
- Integrating with external systems
- Custom UI updates

```rust
use automation::llm_integration::{ProgressFeedback, RefinementStage, RefinementResult};

pub struct MyCustomFeedback;

impl ProgressFeedback for MyCustomFeedback {
    fn report_progress(&self, stage: RefinementStage, message: &str) {
        // Implement custom progress reporting
        println!("[{:?}] {}", stage, message);
    }

    fn report_completion(&self, result: &RefinementResult) {
        // Implement custom completion reporting
        println!("Refinement complete: {:?}", result);
    }

    fn report_error(&self, error: &str) {
        // Implement custom error reporting
        eprintln!("Error: {}", error);
    }
}
```

## Performance Best Practices

### Best Practice 1: Batch Processing

**Recommendation:**

- Process multiple files in parallel
- Limit concurrent tasks to avoid overload
- Monitor resource usage

```rust
use tokio::task;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = Arc::new(api);
    let mut handles = vec![];
    
    const MAX_CONCURRENT: usize = 4;
    let semaphore = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT));

    for (file_name, code) in code_samples {
        let api = api.clone();
        let semaphore = semaphore.clone();
        
        let handle = task::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            
            let context = LLMContext::new(
                "project".to_string(),
                file_name.to_string(),
                "Rust".to_string(),
            );
            
            api.refine_code(code, &context).await
        });
        
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await??;
        println!("Result: {:?}", result);
    }

    Ok(())
}
```

### Best Practice 2: Caching Results

**Recommendation:**

- Cache refinement results for identical code
- Use hash of code as cache key
- Implement TTL for cache entries

```rust
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

struct RefinementCache {
    cache: Arc<Mutex<HashMap<String, (String, u64)>>>,
    ttl_seconds: u64,
}

impl RefinementCache {
    fn new(ttl_seconds: u64) -> Self {
        Self {
            cache: Arc::new(Mutex::new(HashMap::new())),
            ttl_seconds,
        }
    }

    async fn get_or_refine(
        &self,
        code: &str,
        api: &LLMIntegrationAPI,
        context: &LLMContext,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let hash = format!("{:x}", md5::compute(code.as_bytes()));
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs();
        
        // Check cache
        let cache = self.cache.lock().await;
        if let Some((cached, timestamp)) = cache.get(&hash) {
            if now - timestamp < self.ttl_seconds {
                return Ok(cached.clone());
            }
        }
        drop(cache);

        // Refine code
        let result = api.refine_code(code, context).await?;
        
        // Update cache
        let mut cache = self.cache.lock().await;
        cache.insert(hash, (result.refined_code.clone(), now));
        
        Ok(result.refined_code)
    }
}
```

### Best Practice 3: Monitor Performance

**Recommendation:**

- Track refinement times
- Monitor success rates
- Log performance metrics

```rust
use std::time::Instant;

struct PerformanceMetrics {
    total_refinements: u64,
    successful_refinements: u64,
    total_time_ms: u64,
    min_time_ms: u64,
    max_time_ms: u64,
}

impl PerformanceMetrics {
    fn new() -> Self {
        Self {
            total_refinements: 0,
            successful_refinements: 0,
            total_time_ms: 0,
            min_time_ms: u64::MAX,
            max_time_ms: 0,
        }
    }

    fn record(&mut self, duration_ms: u64, success: bool) {
        self.total_refinements += 1;
        if success {
            self.successful_refinements += 1;
        }
        self.total_time_ms += duration_ms;
        self.min_time_ms = self.min_time_ms.min(duration_ms);
        self.max_time_ms = self.max_time_ms.max(duration_ms);
    }

    fn report(&self) {
        let avg_time = self.total_time_ms / self.total_refinements.max(1);
        let success_rate = (self.successful_refinements as f64 / self.total_refinements as f64) * 100.0;
        
        println!("Performance Metrics:");
        println!("  Total refinements: {}", self.total_refinements);
        println!("  Success rate: {:.1}%", success_rate);
        println!("  Average time: {}ms", avg_time);
        println!("  Min time: {}ms", self.min_time_ms);
        println!("  Max time: {}ms", self.max_time_ms);
    }
}
```

## Security Best Practices

### Best Practice 1: Never Refine Security-Critical Code

**Recommendation:**

- Don't use LLM for authentication/authorization
- Don't use LLM for cryptographic code
- Don't use LLM for security-sensitive operations

```rust
// Bad: Security-critical code
let security_code = read_file("src/auth.rs")?;
let result = api.refine_code(&security_code, &context).await?;

// Good: Manual review only
let security_code = read_file("src/auth.rs")?;
// Manual code review by security expert
```

### Best Practice 2: Validate All Refined Code

**Recommendation:**

- Always validate refined code
- Run tests on refined code
- Review changes before deployment

```rust
async fn refine_and_validate(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    let result = api.refine_code(code, context).await?;
    
    if result.used_llm {
        // Validate refined code
        validate_syntax(&result.refined_code)?;
        run_tests(&result.refined_code)?;
        
        // Review changes
        println!("Changes made: {:?}", result.changes_made);
        println!("Suggestions: {:?}", result.suggestions);
        
        Ok(result.refined_code)
    } else {
        Ok(code.to_string())
    }
}
```

### Best Practice 3: Protect Sensitive Information

**Recommendation:**

- Don't send sensitive data to LLM
- Mask API keys and credentials
- Remove PII before refinement

```rust
fn sanitize_code(code: &str) -> String {
    let mut sanitized = code.to_string();
    
    // Remove API keys
    sanitized = sanitized.replace("api_key=", "api_key=***");
    sanitized = sanitized.replace("password=", "password=***");
    
    // Remove PII
    sanitized = sanitized.replace("user@example.com", "user@***");
    
    sanitized
}

async fn refine_code_safely(
    api: &LLMIntegrationAPI,
    code: &str,
    context: &LLMContext,
) -> Result<String, Box<dyn std::error::Error>> {
    let sanitized = sanitize_code(code);
    let result = api.refine_code(&sanitized, context).await?;
    Ok(result.refined_code)
}
```

## Testing Best Practices

### Best Practice 1: Test with Real Code

**Recommendation:**

- Test with actual code from your project
- Test with various code styles
- Test with different languages

```rust
#[tokio::test]
async fn test_refine_real_code() {
    let api = LLMIntegrationAPI::new(config).await.unwrap();
    
    let code = r#"
fn calculate_sum(numbers: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum = sum + n;
    }
    sum
}
"#;
    
    let context = LLMContext::new(
        "test".to_string(),
        "math.rs".to_string(),
        "Rust".to_string(),
    );
    
    let result = api.refine_code(code, &context).await.unwrap();
    assert!(!result.refined_code.is_empty());
}
```

### Best Practice 2: Test Error Handling

**Recommendation:**

- Test with invalid code
- Test with unavailable LLM
- Test with timeout scenarios

```rust
#[tokio::test]
async fn test_invalid_code_handling() {
    let api = LLMIntegrationAPI::new(config).await.unwrap();
    
    let invalid_code = "fn main() { this is not valid rust }";
    let context = LLMContext::new(
        "test".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );
    
    let result = api.refine_code(invalid_code, &context).await.unwrap();
    
    // Should fall back to original code
    assert_eq!(result.refined_code, invalid_code);
    assert!(!result.used_llm);
}
```

### Best Practice 3: Test Performance

**Recommendation:**

- Measure refinement times
- Test with various code sizes
- Monitor resource usage

```rust
#[tokio::test]
async fn test_refinement_performance() {
    let api = LLMIntegrationAPI::new(config).await.unwrap();
    
    let code = "fn main() {}";
    let context = LLMContext::new(
        "test".to_string(),
        "main.rs".to_string(),
        "Rust".to_string(),
    );
    
    let start = std::time::Instant::now();
    let result = api.refine_code(code, &context).await.unwrap();
    let duration = start.elapsed();
    
    println!("Refinement took: {:?}", duration);
    assert!(duration.as_secs() < 60);
}
```

## Summary

Key takeaways:

1. **Use LLM refinement for code quality improvement**, not security-critical code
2. **Configure appropriately** based on your use case and environment
3. **Handle edge cases** gracefully with fallback mechanisms
4. **Extend with custom implementations** when needed
5. **Monitor performance** and optimize based on metrics
6. **Protect sensitive information** and validate all refined code
7. **Test thoroughly** with real code and error scenarios

For more information, see:

- [API Documentation](./llm-integration-api.md)
- [Usage Examples](./llm-integration-examples.md)
- [Troubleshooting Guide](./llm-integration-troubleshooting.md)
