# LLM Integration API Documentation

## Overview

The LLM Integration API provides a high-level interface for local LLM-based code refinement with automatic fallback to static generation. This documentation covers all public interfaces, configuration options, and usage patterns.

## Table of Contents

1. [Core Interfaces](#core-interfaces)
2. [LLMExecutor Interface](#llmexecutor-interface)
3. [LLMClient Interface](#llmclient-interface)
4. [OutputValidator Interface](#outputvalidator-interface)
5. [ProgressFeedback Interface](#progressfeedback-interface)
6. [Configuration Options](#configuration-options)
7. [Data Models](#data-models)
8. [Error Handling](#error-handling)

## Core Interfaces

### LLMIntegrationAPI

The main entry point for LLM integration functionality.

```rust
pub struct LLMIntegrationAPI {
    executor: Arc<dyn LLMExecutor>,
    config: LLMConfig,
}
```

#### Methods

##### `new(config: LLMConfig) -> Result<Self>`

Create a new LLM Integration API with default configuration and logging feedback.

**Arguments:**

- `config`: LLM configuration

**Returns:**

- `Ok(LLMIntegrationAPI)` on success
- `Err(LLMError)` if initialization fails

**Example:**

```rust
let config = LLMConfig {
    enabled: true,
    platform: LLMPlatform::Ollama,
    endpoint: "http://localhost:11434".to_string(),
    timeout_ms: 30000,
    confidence_threshold: 0.6,
    max_retries: 3,
};

let api = LLMIntegrationAPI::new(config).await?;
```

##### `new_with_cli_feedback(config: LLMConfig) -> Result<Self>`

Create a new LLM Integration API with CLI progress feedback.

**Arguments:**

- `config`: LLM configuration

**Returns:**

- `Ok(LLMIntegrationAPI)` on success
- `Err(LLMError)` if initialization fails

**Example:**

```rust
let api = LLMIntegrationAPI::new_with_cli_feedback(config).await?;
```

##### `new_with_feedback(config: LLMConfig, feedback: Arc<dyn ProgressFeedback>) -> Result<Self>`

Create a new LLM Integration API with custom progress feedback handler.

**Arguments:**

- `config`: LLM configuration
- `feedback`: Custom progress feedback handler

**Returns:**

- `Ok(LLMIntegrationAPI)` on success
- `Err(LLMError)` if initialization fails

**Example:**

```rust
let custom_feedback = Arc::new(MyCustomFeedback::new());
let api = LLMIntegrationAPI::new_with_feedback(config, custom_feedback).await?;
```

##### `load_config_from_env() -> LLMConfig`

Load configuration from environment variables.

**Supported Environment Variables:**

- `LLM_ENABLED`: Whether LLM refinement is enabled (true/false)
- `LLM_PLATFORM`: LLM platform (ollama, lm_studio)
- `LLM_ENDPOINT`: LLM endpoint URL
- `LLM_TIMEOUT_MS`: Timeout in milliseconds
- `LLM_CONFIDENCE_THRESHOLD`: Confidence threshold (0.0-1.0)
- `LLM_MAX_RETRIES`: Maximum number of retries

**Returns:**

- `LLMConfig` with values from environment or defaults

**Example:**

```rust
// Set environment variables
std::env::set_var("LLM_ENABLED", "true");
std::env::set_var("LLM_PLATFORM", "ollama");
std::env::set_var("LLM_ENDPOINT", "http://localhost:11434");

let config = LLMIntegrationAPI::load_config_from_env();
```

##### `load_config_from_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig>`

Load configuration from a TOML file.

**Arguments:**

- `path`: Path to the TOML configuration file

**Returns:**

- `Ok(LLMConfig)` on success
- `Err(LLMError)` if file cannot be read or parsed

**Example:**

```rust
let config = LLMIntegrationAPI::load_config_from_file("llm-config.toml")?;
```

**Configuration File Format:**

```toml
[llm]
enabled = true
platform = "ollama"
endpoint = "http://localhost:11434"
timeout_ms = 30000
confidence_threshold = 0.6
max_retries = 3
```

##### `validate_config(&self) -> Result<()>`

Validate the current configuration.

**Returns:**

- `Ok(())` if configuration is valid
- `Err(LLMError)` if validation fails

**Validation Rules:**

- Timeout must be greater than 0
- Confidence threshold must be between 0.0 and 1.0

**Example:**

```rust
api.validate_config()?;
```

##### `refine_code(&self, code: &str, context: &LLMContext) -> Result<RefinementResult>`

Refine code using the LLM with automatic fallback.

**Arguments:**

- `code`: The code to refine
- `context`: The refinement context (language, constraints, etc.)

**Returns:**

- `Ok(RefinementResult)` with refined code or fallback information
- `Err(LLMError)` if an unexpected error occurs

**Example:**

```rust
let code = "fn main() {}";
let context = LLMContext::new(
    "my-project".to_string(),
    "main.rs".to_string(),
    "Rust".to_string(),
);

let result = api.refine_code(code, &context).await?;

if result.used_llm {
    println!("Refined code: {}", result.refined_code);
} else {
    println!("Fallback reason: {:?}", result.fallback_reason);
}
```

##### `is_available(&self) -> bool`

Check if the LLM is available.

**Returns:**

- `true` if the LLM is available
- `false` otherwise

**Example:**

```rust
if api.is_available().await {
    println!("LLM is available");
} else {
    println!("LLM is unavailable");
}
```

##### `config(&self) -> &LLMConfig`

Get the current configuration.

**Returns:**

- Reference to the current LLM configuration

**Example:**

```rust
let config = api.config();
println!("LLM endpoint: {}", config.endpoint);
```

## LLMExecutor Interface

The LLMExecutor orchestrates the code refinement process with automatic fallback.

```rust
#[async_trait]
pub trait LLMExecutor: Send + Sync {
    async fn execute_with_fallback(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;

    async fn execute_refinement(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;

    async fn is_available(&self) -> bool;
}
```

### Methods

#### `execute_with_fallback(code: &str, context: &LLMContext) -> Result<RefinementResult>`

Execute refinement with automatic fallback to static generation.

**Behavior:**

1. Check if LLM refinement is enabled
2. If disabled, return original code
3. Perform health check on LLM component
4. If unavailable, return original code
5. Execute refinement with timeout
6. Validate output against requirements
7. If invalid, return original code
8. Return refined code or fallback information

**Arguments:**

- `code`: The code to refine
- `context`: The refinement context

**Returns:**

- `Ok(RefinementResult)` with refined code or fallback information
- `Err(LLMError)` if an unexpected error occurs

**Example:**

```rust
let result = executor.execute_with_fallback(code, &context).await?;

match result.used_llm {
    true => println!("Used LLM: {}", result.refined_code),
    false => println!("Fallback: {:?}", result.fallback_reason),
}
```

#### `execute_refinement(code: &str, context: &LLMContext) -> Result<RefinementResult>`

Execute refinement without fallback (for testing).

**Behavior:**

1. Check if LLM refinement is enabled
2. If disabled, return error
3. Perform health check on LLM component
4. If unavailable, return error
5. Execute refinement with timeout
6. Validate output against requirements
7. If invalid, return error
8. Return refined code

**Arguments:**

- `code`: The code to refine
- `context`: The refinement context

**Returns:**

- `Ok(RefinementResult)` with refined code
- `Err(LLMError)` if refinement fails

**Example:**

```rust
let result = executor.execute_refinement(code, &context).await?;
println!("Refined code: {}", result.refined_code);
```

#### `is_available() -> bool`

Check if the LLM component is available.

**Returns:**

- `true` if the LLM is available
- `false` otherwise

**Example:**

```rust
if executor.is_available().await {
    println!("LLM is available");
}
```

## LLMClient Interface

The LLMClient interfaces with local LLM execution platforms.

```rust
#[async_trait]
pub trait LLMClient: Send + Sync {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse>;

    async fn health_check(&self) -> Result<HealthStatus>;

    fn get_capabilities(&self) -> LLMCapabilities;
}
```

### Methods

#### `refine_code(code: &str, context: &LLMContext) -> Result<LLMResponse>`

Refine code using the local LLM.

**Arguments:**

- `code`: The code to refine
- `context`: The refinement context

**Returns:**

- `Ok(LLMResponse)` with refined code and metadata
- `Err(LLMError)` if refinement fails

**Example:**

```rust
let response = client.refine_code(code, &context).await?;
println!("Refined code: {}", response.refined_code);
println!("Confidence: {}", response.confidence);
```

#### `health_check() -> Result<HealthStatus>`

Check the health status of the LLM component.

**Returns:**

- `Ok(HealthStatus)` indicating the health status
- `Err(LLMError)` if health check fails

**Health Status Values:**

- `Healthy`: LLM is available and responsive
- `Degraded`: LLM is available but slow or partially functional
- `Unavailable`: LLM is not available

**Example:**

```rust
match client.health_check().await? {
    HealthStatus::Healthy => println!("LLM is healthy"),
    HealthStatus::Degraded => println!("LLM is degraded"),
    HealthStatus::Unavailable => println!("LLM is unavailable"),
}
```

#### `get_capabilities() -> LLMCapabilities`

Get the capabilities of the LLM component.

**Returns:**

- `LLMCapabilities` with supported languages, max code length, and refinement types

**Example:**

```rust
let capabilities = client.get_capabilities();
println!("Supported languages: {:?}", capabilities.supported_languages);
println!("Max code length: {}", capabilities.max_code_length);
```

## OutputValidator Interface

The OutputValidator validates LLM-refined code against requirements.

```rust
#[async_trait]
pub trait OutputValidator: Send + Sync {
    async fn validate(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<ValidationResult>;

    fn validate_syntax(&self, code: &str) -> Result<()>;

    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>>;
}
```

### Methods

#### `validate(original: &str, refined: &str, requirements: &[String]) -> Result<ValidationResult>`

Validate refined code against requirements.

**Arguments:**

- `original`: The original code
- `refined`: The refined code
- `requirements`: List of requirements to validate against

**Returns:**

- `Ok(ValidationResult)` with validation details
- `Err(LLMError)` if validation fails

**Example:**

```rust
let requirements = vec![
    "Must compile without errors".to_string(),
    "Must not break existing tests".to_string(),
];

let result = validator.validate(original, refined, &requirements).await?;

if result.is_valid {
    println!("Validation passed");
} else {
    for issue in result.issues {
        println!("Issue: {}", issue.description);
    }
}
```

#### `validate_syntax(code: &str) -> Result<()>`

Validate the syntax of code.

**Arguments:**

- `code`: The code to validate

**Returns:**

- `Ok(())` if syntax is valid
- `Err(LLMError)` if syntax is invalid

**Example:**

```rust
validator.validate_syntax(code)?;
println!("Syntax is valid");
```

#### `check_breaking_changes(original: &str, refined: &str) -> Result<Vec<String>>`

Check for breaking changes between original and refined code.

**Arguments:**

- `original`: The original code
- `refined`: The refined code

**Returns:**

- `Ok(Vec<String>)` with list of breaking changes
- `Err(LLMError)` if check fails

**Example:**

```rust
let breaking_changes = validator.check_breaking_changes(original, refined)?;

if breaking_changes.is_empty() {
    println!("No breaking changes detected");
} else {
    for change in breaking_changes {
        println!("Breaking change: {}", change);
    }
}
```

## ProgressFeedback Interface

The ProgressFeedback interface provides real-time progress updates during LLM processing.

```rust
pub trait ProgressFeedback: Send + Sync {
    fn report_progress(&self, stage: RefinementStage, message: &str);
    fn report_completion(&self, result: &RefinementResult);
    fn report_error(&self, error: &str);
}
```

### Methods

#### `report_progress(stage: RefinementStage, message: &str)`

Report progress during refinement.

**Arguments:**

- `stage`: The current refinement stage
- `message`: Progress message

**Refinement Stages:**

- `Initializing`: Starting the refinement process
- `PreparingContext`: Preparing the refinement context
- `SendingToLLM`: Sending code to the LLM
- `ProcessingByLLM`: LLM is processing the code
- `ValidatingOutput`: Validating the refined code
- `Complete`: Refinement is complete

**Example:**

```rust
feedback.report_progress(
    RefinementStage::ProcessingByLLM,
    "LLM is analyzing the code..."
);
```

#### `report_completion(result: &RefinementResult)`

Report completion of refinement.

**Arguments:**

- `result`: The refinement result

**Example:**

```rust
feedback.report_completion(&result);
```

#### `report_error(error: &str)`

Report an error during refinement.

**Arguments:**

- `error`: Error message

**Example:**

```rust
feedback.report_error("LLM component unavailable");
```

## Configuration Options

### LLMConfig

Configuration for LLM operations.

```rust
pub struct LLMConfig {
    pub enabled: bool,
    pub platform: LLMPlatform,
    pub endpoint: String,
    pub timeout_ms: u64,
    pub confidence_threshold: f32,
    pub max_retries: u32,
}
```

#### Fields

- **enabled**: Whether LLM refinement is enabled (default: false)
- **platform**: LLM platform to use (Ollama or LM Studio)
- **endpoint**: URL of the LLM endpoint (default: <http://localhost:11434>)
- **timeout_ms**: Timeout for LLM operations in milliseconds (default: 30000)
- **confidence_threshold**: Minimum confidence score for accepting refined code (default: 0.6)
- **max_retries**: Maximum number of retries on failure (default: 3)

#### Helper Methods

```rust
// Create a disabled configuration
let config = LLMConfig::disabled();

// Create an Ollama configuration
let config = LLMConfig::ollama("http://localhost:11434".to_string());

// Create an LM Studio configuration
let config = LLMConfig::lm_studio("http://localhost:8000".to_string());
```

### LLMPlatform

Enum for supported LLM platforms.

```rust
pub enum LLMPlatform {
    Ollama,
    LMStudio,
}
```

## Data Models

### RefinementRequest

Request for code refinement.

```rust
pub struct RefinementRequest {
    pub code: String,
    pub context: LLMContext,
    pub requirements: Vec<String>,
    pub focus_areas: Vec<String>,
    pub enabled: bool,
}
```

### RefinementResult

Result of a refinement operation.

```rust
pub struct RefinementResult {
    pub refined_code: String,
    pub used_llm: bool,
    pub fallback_reason: Option<String>,
    pub confidence: f32,
    pub suggestions: Vec<String>,
    pub changes_made: Vec<String>,
}
```

#### Fields

- **refined_code**: The refined code (or original if fallback occurred)
- **used_llm**: Whether the LLM was actually used for refinement
- **fallback_reason**: Reason for fallback if it occurred
- **confidence**: Confidence score of the refinement (0.0 to 1.0)
- **suggestions**: Suggestions from the LLM
- **changes_made**: List of changes made by the LLM

### LLMContext

Context for code refinement.

```rust
pub struct LLMContext {
    pub project_name: String,
    pub file_type: String,
    pub language: String,
    pub constraints: Vec<String>,
    pub workspace_rules: Vec<String>,
}
```

#### Fields

- **project_name**: Name of the project
- **file_type**: Type of file being refined (e.g., "main.rs")
- **language**: Programming language (e.g., "Rust")
- **constraints**: List of constraints for refinement
- **workspace_rules**: List of workspace rules to follow

### LLMResponse

Response from the LLM client.

```rust
pub struct LLMResponse {
    pub refined_code: String,
    pub suggestions: Vec<String>,
    pub confidence: f32,
    pub changes_made: Vec<String>,
    pub execution_time_ms: u64,
}
```

### ValidationResult

Result of output validation.

```rust
pub struct ValidationResult {
    pub is_valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub breaking_changes: Vec<String>,
    pub confidence: f32,
}
```

### ValidationIssue

A validation issue found during output validation.

```rust
pub struct ValidationIssue {
    pub severity: IssueSeverity,
    pub description: String,
    pub location: Option<String>,
    pub suggestion: Option<String>,
}
```

#### IssueSeverity

```rust
pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}
```

## Error Handling

### LLMError

Error types for LLM operations.

```rust
pub enum LLMError {
    ConfigError(String),
    Unavailable(String),
    Timeout(String),
    InvalidOutput(String),
    ValidationError(String),
    NetworkError(String),
    ParseError(String),
}
```

#### Error Variants

- **ConfigError**: Configuration error
- **Unavailable**: LLM component is unavailable
- **Timeout**: Operation timed out
- **InvalidOutput**: LLM produced invalid output
- **ValidationError**: Output validation failed
- **NetworkError**: Network communication error
- **ParseError**: Failed to parse response

#### Error Handling Example

```rust
match api.refine_code(code, &context).await {
    Ok(result) => {
        if result.used_llm {
            println!("Refined code: {}", result.refined_code);
        } else {
            println!("Fallback: {:?}", result.fallback_reason);
        }
    }
    Err(LLMError::Timeout(_)) => println!("LLM operation timed out"),
    Err(LLMError::Unavailable(_)) => println!("LLM is unavailable"),
    Err(e) => println!("Error: {}", e),
}
```

## Summary

The LLM Integration API provides a comprehensive interface for local LLM-based code refinement with:

- **Flexible Configuration**: Support for multiple LLM platforms and configuration sources
- **Automatic Fallback**: Graceful degradation when LLM is unavailable
- **Output Validation**: Comprehensive validation of refined code
- **Progress Feedback**: Real-time progress updates during processing
- **Error Handling**: Detailed error information for troubleshooting

For more information, see the [Usage Examples](./llm-integration-examples.md) and [Troubleshooting Guide](./llm-integration-troubleshooting.md).
