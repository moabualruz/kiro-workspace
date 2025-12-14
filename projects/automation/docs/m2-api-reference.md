# M2: AI Integration — API Reference

This document provides comprehensive API documentation for the M2 AI Integration milestone, including all interfaces, types, and usage patterns.

## Table of Contents

1. [Protocol Layer](#protocol-layer)
2. [LLM Integration Layer](#llm-integration-layer)
3. [Message Types](#message-types)
4. [Error Handling](#error-handling)

---

## Protocol Layer

### ProtocolValidator Trait

**Purpose**: Validates messages against JSON schemas and protocol rules

**When to Use**: Use this trait when you need to ensure messages conform to the protocol specification before processing them.

**Location**: `automation/src/protocol/validator.rs`

#### Methods

##### `validate(&self, message: &Message) -> ProtocolResult<()>`

Validates a message against the appropriate JSON schema.

**Arguments**:

- `message` - The message to validate

**Returns**:

- `Ok(())` if the message is valid
- `Err(ProtocolError)` if the message is invalid

**Errors**:

- `UnknownMessageType` - The message type is not recognized
- `InvalidMessageFormat` - The message structure is invalid (e.g., empty request_id)
- `ValidationError` - The message content doesn't match the schema

**Example**:

```rust
use automation::protocol::validator::JsonSchemaValidator;
use automation::protocol::types::{Message, MessageMetadata, WorkflowPhase};

let validator = JsonSchemaValidator::new();
let metadata = MessageMetadata::new(
    "project-1".to_string(),
    "user-1".to_string(),
    "correlation-1".to_string(),
);

let message = Message::new(
    "AnalysisRequest".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "requirements": {
            "description": "Analyze this feature",
            "context": "Backend API",
            "constraints": ["Must be fast", "Must be secure"]
        }
    }),
    metadata,
);

match validator.validate(&message) {
    Ok(()) => println!("Message is valid"),
    Err(e) => eprintln!("Validation error: {}", e),
}
```

##### `validate_phase_type_combination(&self, phase: &str, message_type: &str) -> ProtocolResult<()>`

Validates that a message type is valid for a given workflow phase.

**Arguments**:

- `phase` - The workflow phase (e.g., "Analysis", "Generation", "Refinement", "Validation")
- `message_type` - The message type (e.g., "AnalysisRequest", "AnalysisResponse")

**Returns**:

- `Ok(())` if the combination is valid
- `Err(ProtocolError)` if the combination is invalid

**Errors**:

- `ValidationError` - The phase/type combination is not valid
- `ValidationError` - The phase is not recognized

**Example**:

```rust
let validator = JsonSchemaValidator::new();

// Valid combination
match validator.validate_phase_type_combination("Analysis", "AnalysisResponse") {
    Ok(()) => println!("Valid combination"),
    Err(e) => eprintln!("Invalid combination: {}", e),
}

// Invalid combination
match validator.validate_phase_type_combination("Analysis", "RefinementResponse") {
    Ok(()) => println!("Valid combination"),
    Err(e) => eprintln!("Invalid combination: {}", e),
}
```

##### `validate_confidence_score(&self, confidence: f64) -> ProtocolResult<()>`

Validates that a confidence score is in the valid range [0.0, 1.0].

**Arguments**:

- `confidence` - The confidence score to validate

**Returns**:

- `Ok(())` if the score is valid
- `Err(ProtocolError)` if the score is outside the valid range

**Errors**:

- `ValidationError` - The confidence score is outside [0.0, 1.0]

**Example**:

```rust
let validator = JsonSchemaValidator::new();

// Valid scores
assert!(validator.validate_confidence_score(0.0).is_ok());
assert!(validator.validate_confidence_score(0.5).is_ok());
assert!(validator.validate_confidence_score(1.0).is_ok());

// Invalid scores
assert!(validator.validate_confidence_score(-0.1).is_err());
assert!(validator.validate_confidence_score(1.5).is_err());
```

---

### Message Types

#### WorkflowPhase Enum

Represents the different phases in the AI-Automation workflow.

**Variants**:

- `Analysis` - AI analyzes requirements
- `Generation` - Code generation phase
- `Refinement` - AI refines generated code
- `Validation` - AI validates artifacts

**Methods**:

##### `from_str(s: &str) -> Option<Self>`

Parses a string into a WorkflowPhase (case-insensitive).

**Example**:

```rust
use automation::protocol::types::WorkflowPhase;

assert_eq!(WorkflowPhase::from_str("Analysis"), Some(WorkflowPhase::Analysis));
assert_eq!(WorkflowPhase::from_str("analysis"), Some(WorkflowPhase::Analysis));
assert_eq!(WorkflowPhase::from_str("Invalid"), None);
```

#### AIMessageType Enum

Represents message types sent by the AI component.

**Variants**:

- `AnalysisResponse` - Response to analysis request
- `ClarificationResponse` - Response to clarification request
- `RefinementResponse` - Response to refinement request
- `ValidationResponse` - Response to validation request
- `DisagreementNotification` - Notification of disagreement

**Methods**:

##### `valid_for_phase(phase: WorkflowPhase) -> &'static [AIMessageType]`

Returns valid message types for a given phase.

**Example**:

```rust
use automation::protocol::types::{AIMessageType, WorkflowPhase};

let analysis_types = AIMessageType::valid_for_phase(WorkflowPhase::Analysis);
assert!(analysis_types.contains(&AIMessageType::AnalysisResponse));

let refinement_types = AIMessageType::valid_for_phase(WorkflowPhase::Refinement);
assert!(refinement_types.contains(&AIMessageType::RefinementResponse));
```

#### AutomationMessageType Enum

Represents message types sent by the Automation component.

**Variants**:

- `AnalysisRequest` - Request for analysis
- `ClarificationRequest` - Request for clarification
- `RefinementRequest` - Request for refinement
- `ValidationRequest` - Request for validation
- `ApprovalRequest` - Request for approval

**Methods**:

##### `valid_for_phase(phase: WorkflowPhase) -> &'static [AutomationMessageType]`

Returns valid message types for a given phase.

**Example**:

```rust
use automation::protocol::types::{AutomationMessageType, WorkflowPhase};

let analysis_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Analysis);
assert!(analysis_types.contains(&AutomationMessageType::AnalysisRequest));

let generation_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Generation);
assert!(generation_types.contains(&AutomationMessageType::ApprovalRequest));
```

#### Message Struct

Represents a message exchanged between AI and Automation components.

**Fields**:

- `message_type: String` - Type of message (e.g., "AnalysisRequest")
- `phase: String` - Workflow phase (e.g., "analysis")
- `request_id: String` - Unique identifier for request tracking
- `timestamp: DateTime<Utc>` - ISO8601 timestamp
- `content: serde_json::Value` - Phase-specific content
- `metadata: MessageMetadata` - Common metadata

**Methods**:

##### `new(message_type, phase, request_id, content, metadata) -> Self`

Creates a new message.

**Example**:

```rust
use automation::protocol::types::{Message, MessageMetadata};

let metadata = MessageMetadata::new(
    "project-1".to_string(),
    "user-1".to_string(),
    "correlation-1".to_string(),
);

let message = Message::new(
    "AnalysisRequest".to_string(),
    "analysis".to_string(),
    "req-1".to_string(),
    serde_json::json!({
        "requirements": {
            "description": "Analyze this feature",
            "context": "Backend API",
            "constraints": []
        }
    }),
    metadata,
);
```

#### MessageMetadata Struct

Metadata common to all messages.

**Fields**:

- `project_id: String` - Project identifier
- `user_id: String` - User identifier
- `correlation_id: String` - Correlation ID for tracing
- `processing_time: Option<u64>` - Processing time in milliseconds
- `model: Option<String>` - AI model name
- `version: Option<String>` - Protocol version

**Methods**:

##### `new(project_id, user_id, correlation_id) -> Self`

Creates new metadata.

##### `with_processing_time(self, time_ms: u64) -> Self`

Sets processing time (builder pattern).

##### `with_model(self, model: String) -> Self`

Sets model name (builder pattern).

##### `with_version(self, version: String) -> Self`

Sets version (builder pattern).

**Example**:

```rust
use automation::protocol::types::MessageMetadata;

let metadata = MessageMetadata::new(
    "project-1".to_string(),
    "user-1".to_string(),
    "correlation-1".to_string(),
.with_processing_time(100)
.with_model("gpt-4".to_string())
.with_version("1.0".to_string());
```

#### ConfidenceScore Struct

Confidence score with reasoning and contributing factors.

**Fields**:

- `score: f64` - Score from 0.0 to 1.0
- `reasoning: String` - Reasoning for the confidence level
- `factors: Vec<ConfidenceFactor>` - Contributing factors

**Methods**:

##### `new(score: f64, reasoning: String) -> Self`

Creates a new confidence score.

##### `add_factor(self, name: String, weight: f64, value: f64) -> Self`

Adds a contributing factor (builder pattern).

##### `calculate_from_factors(&mut self)`

Calculates weighted average of factors.

**Example**:

```rust
use automation::protocol::types::ConfidenceScore;

let mut score = ConfidenceScore::new(0.0, "Based on factors".to_string())
    .add_factor("code_quality".to_string(), 0.5, 0.8)
    .add_factor("test_coverage".to_string(), 0.5, 0.9);

score.calculate_from_factors();
println!("Confidence: {}", score.score); // 0.85
```

---

## LLM Integration Layer

### LLMClient Trait

**Purpose**: Interface for communicating with local LLM execution platforms

**When to Use**: Implement this trait to integrate with different LLM platforms (Ollama, LM Studio, etc.)

**Location**: `automation/src/llm_integration/client.rs`

#### Methods

##### `async fn refine_code(&self, code: &str, context: &LLMContext) -> Result<LLMResponse>`

Refine code using the local LLM.

**Arguments**:

- `code` - The code to refine
- `context` - The refinement context (language, constraints, etc.)

**Returns**:

- `Ok(LLMResponse)` containing the refined code and metadata
- `Err(LLMError)` if the refinement fails

**Errors**:

- `Timeout` - The refinement operation timed out
- `ConnectionError` - Failed to connect to the LLM
- `InvalidResponse` - The LLM returned an invalid response

**Example**:

```rust
use automation::llm_integration::client::LLMClient;
use automation::llm_integration::models::LLMContext;

let client = create_llm_client(); // Implementation-specific
let code = "fn main() {}";
let context = LLMContext::new(
    "my-project".to_string(),
    "rust".to_string(),
    "Rust".to_string(),
);

match client.refine_code(code, &context).await {
    Ok(response) => {
        println!("Refined code: {}", response.refined_code);
        println!("Confidence: {}", response.confidence);
        println!("Suggestions: {:?}", response.suggestions);
    }
    Err(e) => eprintln!("Refinement failed: {}", e),
}
```

##### `async fn health_check(&self) -> Result<HealthStatus>`

Check the health status of the LLM component.

**Returns**:

- `Ok(HealthStatus)` indicating the health status
- `Err(LLMError)` if the health check fails

**Errors**:

- `ConnectionError` - Failed to connect to the LLM

**Example**:

```rust
use automation::llm_integration::client::{LLMClient, HealthStatus};

let client = create_llm_client();

match client.health_check().await {
    Ok(HealthStatus::Healthy) => println!("LLM is ready"),
    Ok(HealthStatus::Degraded) => println!("LLM is degraded"),
    Ok(HealthStatus::Unavailable) => println!("LLM is unavailable"),
    Err(e) => eprintln!("Health check failed: {}", e),
}
```

##### `fn get_capabilities(&self) -> LLMCapabilities`

Get the capabilities of the LLM component.

**Returns**:

- `LLMCapabilities` containing supported languages, max code length, and refinement types

**Example**:

```rust
use automation::llm_integration::client::LLMClient;

let client = create_llm_client();
let capabilities = client.get_capabilities();

println!("Supported languages: {:?}", capabilities.supported_languages);
println!("Max code length: {}", capabilities.max_code_length);
println!("Refinement types: {:?}", capabilities.refinement_types);
```

### LLMExecutor Trait

**Purpose**: Orchestrate LLM-based code refinement with automatic fallback

**When to Use**: Use this trait to execute code refinement with automatic fallback to static generation on failure.

**Location**: `automation/src/llm_integration/executor.rs`

#### Methods

##### `async fn execute_with_fallback(&self, code: &str, context: &LLMContext) -> Result<RefinementResult>`

Execute refinement with automatic fallback to static generation.

**Arguments**:

- `code` - The code to refine
- `context` - The refinement context

**Returns**:

- `Ok(RefinementResult)` containing either refined code or original code with fallback info
- `Err(LLMError)` only if a critical error occurs

**Behavior**:

- If LLM is disabled, returns original code
- If LLM is unavailable, returns original code with fallback reason
- If LLM fails, returns original code with fallback reason
- If output is invalid, returns original code with fallback reason
- If confidence is below threshold, returns original code with fallback reason
- Otherwise, returns refined code

**Example**:

```rust
use automation::llm_integration::executor::LLMExecutor;
use automation::llm_integration::models::LLMContext;

let executor = create_llm_executor(); // Implementation-specific
let code = "fn main() {}";
let context = LLMContext::new(
    "my-project".to_string(),
    "rust".to_string(),
    "Rust".to_string(),
);

let result = executor.execute_with_fallback(code, &context).await?;

if result.used_llm {
    println!("Refined code: {}", result.refined_code);
    println!("Confidence: {}", result.confidence);
} else {
    println!("Fallback reason: {:?}", result.fallback_reason);
    println!("Using original code");
}
```

##### `async fn execute_refinement(&self, code: &str, context: &LLMContext) -> Result<RefinementResult>`

Execute refinement without fallback (for testing).

**Arguments**:

- `code` - The code to refine
- `context` - The refinement context

**Returns**:

- `Ok(RefinementResult)` if successful
- `Err(LLMError)` if the LLM fails

**Errors**:

- `ConfigError` - LLM refinement is disabled
- `Unavailable` - LLM component is unavailable
- `Timeout` - The refinement operation timed out
- `InvalidOutput` - The refined code failed validation

**Example**:

```rust
use automation::llm_integration::executor::LLMExecutor;
use automation::llm_integration::models::LLMContext;

let executor = create_llm_executor();
let code = "fn main() {}";
let context = LLMContext::new(
    "my-project".to_string(),
    "rust".to_string(),
    "Rust".to_string(),
);

match executor.execute_refinement(code, &context).await {
    Ok(result) => {
        println!("Refined code: {}", result.refined_code);
        println!("Confidence: {}", result.confidence);
    }
    Err(e) => eprintln!("Refinement failed: {}", e),
}
```

##### `async fn is_available(&self) -> bool`

Check if the LLM component is available.

**Returns**:

- `true` if the LLM is available
- `false` otherwise

**Example**:

```rust
use automation::llm_integration::executor::LLMExecutor;

let executor = create_llm_executor();

if executor.is_available().await {
    println!("LLM is available for refinement");
} else {
    println!("LLM is not available");
}
```

### RefinementResult Struct

Result of a refinement operation.

**Fields**:

- `refined_code: String` - The refined code (or original if fallback occurred)
- `used_llm: bool` - Whether the LLM was actually used
- `fallback_reason: Option<String>` - Reason for fallback if it occurred
- `confidence: f32` - Confidence score of the refinement (0.0 to 1.0)
- `suggestions: Vec<String>` - Suggestions from the LLM
- `changes_made: Vec<String>` - Changes made by the LLM

**Example**:

```rust
use automation::llm_integration::executor::RefinementResult;

let result = RefinementResult {
    refined_code: "fn main() { println!(\"Hello\"); }".to_string(),
    used_llm: true,
    fallback_reason: None,
    confidence: 0.95,
    suggestions: vec!["Add error handling".to_string()],
    changes_made: vec!["Added println".to_string()],
};

println!("Refined code: {}", result.refined_code);
println!("Confidence: {}", result.confidence);
println!("Suggestions: {:?}", result.suggestions);
```

### LLMResponse Struct

Response from an LLM refinement operation.

**Fields**:

- `refined_code: String` - The refined code
- `suggestions: Vec<String>` - Suggestions from the LLM
- `confidence: f32` - Confidence score (0.0 to 1.0)
- `changes_made: Vec<String>` - Changes made by the LLM
- `execution_time_ms: u64` - Execution time in milliseconds

### HealthStatus Enum

Health status of the LLM component.

**Variants**:

- `Healthy` - LLM is healthy and ready for use
- `Degraded` - LLM is degraded but may still work
- `Unavailable` - LLM is unavailable

---

## Error Handling

### Common Error Scenarios

#### Validation Error

**Scenario**: Invalid message received

**Handling**:

```rust
use automation::protocol::validator::JsonSchemaValidator;
use automation::protocol::error::ProtocolError;

let validator = JsonSchemaValidator::new();
let message = create_invalid_message();

match validator.validate(&message) {
    Ok(()) => println!("Message is valid"),
    Err(ProtocolError::ValidationError(msg)) => {
        eprintln!("Validation error: {}", msg);
        // Log the error and notify the sender
    }
    Err(ProtocolError::UnknownMessageType(msg)) => {
        eprintln!("Unknown message type: {}", msg);
    }
    Err(e) => eprintln!("Other error: {}", e),
}
```

#### LLM Unavailability

**Scenario**: LLM component is unavailable

**Handling**:

```rust
use automation::llm_integration::executor::LLMExecutor;

let executor = create_llm_executor();
let code = "fn main() {}";
let context = create_context();

let result = executor.execute_with_fallback(code, &context).await?;

if !result.used_llm {
    if let Some(reason) = result.fallback_reason {
        eprintln!("LLM unavailable: {}", reason);
        eprintln!("Using original code");
    }
}
```

#### Low Confidence Response

**Scenario**: AI component returns low confidence response

**Handling**:

```rust
const CONFIDENCE_THRESHOLD: f32 = 0.6;

let response = receive_analysis_response().await?;

if response.confidence < CONFIDENCE_THRESHOLD {
    eprintln!("Low confidence response: {}", response.confidence);
    // Request clarification from AI component
    let clarification = request_clarification(&response).await?;
    // Process clarification and refine analysis
}
```

---

## Related Documentation

- **Design Document**: `.kiro/specs/automation-completion/milestones/m2-ai-integration/design.md`
- **Requirements**: `.kiro/specs/automation-completion/milestones/m2-ai-integration/requirements.md`
- **Usage Examples**: `automation/docs/m2-usage-examples.md`
- **Troubleshooting Guide**: `automation/docs/m2-troubleshooting.md`

---

**Last Updated**: November 19, 2025
**Status**: API Reference Complete
