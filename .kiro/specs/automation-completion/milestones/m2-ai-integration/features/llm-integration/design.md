# M2-2: LLM Integration — Design Document

## Overview

This design document outlines the technical architecture for the LLM Integration feature, which enables local LLM-based code refinement with automatic fallback to static generation. The feature integrates with the broader AI-Automation communication protocol to provide optional code quality improvements while maintaining privacy and system reliability.

**Traceability**: Implements REQ-M2-2 (LLM Integration) from milestone-level requirements

**Parent Design**: See `../../design.md` for overall AI Integration architecture

## Architecture

### LLM Integration Component Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Code Generation Flow                      │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐                                        │
│  │ Static Generation│ (Always executed first)                │
│  └────────┬─────────┘                                        │
│           │                                                   │
│           ▼                                                   │
│  ┌──────────────────┐                                        │
│  │ Code Validation  │ (Verify syntax/structure)              │
│  └────────┬─────────┘                                        │
│           │                                                   │
│           ▼                                                   │
│  ┌──────────────────────────────────────┐                   │
│  │ LLM Refinement Enabled?              │                   │
│  └────────┬──────────────────┬──────────┘                   │
│           │ No               │ Yes                           │
│           │                  ▼                               │
│           │         ┌──────────────────┐                    │
│           │         │ LLM Health Check │                    │
│           │         └────────┬─────────┘                    │
│           │                  │                               │
│           │         ┌────────┴────────┐                     │
│           │         │ Available?      │                     │
│           │         └────┬────────┬───┘                     │
│           │              │ No     │ Yes                     │
│           │              │        ▼                         │
│           │              │   ┌──────────────────┐           │
│           │              │   │ LLM Refinement   │           │
│           │              │   │ (Local Execution)│           │
│           │              │   └────────┬─────────┘           │
│           │              │            │                     │
│           │              │    ┌───────┴────────┐            │
│           │              │    │ Success?       │            │
│           │              │    └────┬────────┬──┘            │
│           │              │         │ No     │ Yes           │
│           │              │         │        ▼               │
│           │              │         │   ┌──────────────────┐ │
│           │              │         │   │ Output Validation│ │
│           │              │         │   └────────┬─────────┘ │
│           │              │         │            │           │
│           │              │         │    ┌───────┴────────┐  │
│           │              │         │    │ Valid?         │  │
│           │              │         │    └────┬────────┬──┘  │
│           │              │         │         │ No     │ Yes │
│           │              │         │         │        ▼     │
│           │              │         │         │   ┌────────┐ │
│           │              │         │         │   │ Refined│ │
│           │              │         │         │   │ Code   │ │
│           │              │         │         │   └────────┘ │
│           │              │         │         │               │
│           │              └─────────┴─────────┴──────┐        │
│           │                                         │        │
│           └─────────────────────────────────────────┤        │
│                                                     ▼        │
│                                          ┌──────────────────┐│
│                                          │ Final Code       ││
│                                          │ (Static or       ││
│                                          │  Refined)        ││
│                                          └──────────────────┘│
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Execution Flow

```
1. Code Generation Phase
   ├─ Generate code using templates and rules (static)
   ├─ Validate generated code syntax
   └─ Store as baseline

2. LLM Refinement Decision
   ├─ Check if LLM refinement is enabled
   ├─ If disabled → Use static code
   └─ If enabled → Continue to step 3

3. LLM Health Check
   ├─ Check LLM component availability
   ├─ If unavailable → Fall back to static code
   └─ If available → Continue to step 4

4. LLM Refinement Execution
   ├─ Prepare refinement context (language, constraints, rules)
   ├─ Send code to local LLM (no external calls)
   ├─ LLM analyzes and refines code
   ├─ Receive refined code with suggestions
   └─ Continue to step 5

5. Output Validation
   ├─ Validate refined code syntax
   ├─ Verify against original requirements
   ├─ Check for breaking changes
   ├─ If valid → Use refined code
   └─ If invalid → Fall back to static code

6. Final Code Delivery
   ├─ Return final code (static or refined)
   ├─ Include metadata (used_llm, confidence, suggestions)
   └─ Log refinement results
```

## Components and Interfaces

### 1. LLM Executor

**Purpose**: Orchestrate LLM refinement with fallback strategy

**Interface**:

```rust
pub trait LLMExecutor: Send + Sync {
    /// Execute refinement with automatic fallback
    async fn execute_with_fallback(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;
    
    /// Execute refinement without fallback (for testing)
    async fn execute_refinement(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;
    
    /// Check if LLM is available
    async fn is_available(&self) -> bool;
}

pub struct RefinementResult {
    pub refined_code: String,
    pub used_llm: bool,
    pub fallback_reason: Option<String>,
    pub confidence: f32,
    pub suggestions: Vec<String>,
    pub changes_made: Vec<String>,
}

pub struct LLMContext {
    pub project_name: String,
    pub file_type: String,
    pub language: String,
    pub constraints: Vec<String>,
    pub workspace_rules: Vec<String>,
}
```

**Responsibilities**:

- Manage refinement execution flow
- Handle fallback to static generation
- Track refinement metadata
- Log refinement results
- Provide progress feedback

### 2. LLM Client

**Purpose**: Interface with local LLM execution platforms (Ollama, LM Studio)

**Interface**:

```rust
pub trait LLMClient: Send + Sync {
    /// Refine code using local LLM
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse>;
    
    /// Check LLM health status
    async fn health_check(&self) -> Result<HealthStatus>;
    
    /// Get LLM capabilities
    fn get_capabilities(&self) -> LLMCapabilities;
}

pub struct LLMResponse {
    pub refined_code: String,
    pub suggestions: Vec<String>,
    pub confidence: f32,
    pub changes_made: Vec<String>,
    pub execution_time_ms: u64,
}

pub enum HealthStatus {
    Healthy,
    Degraded,
    Unavailable,
}

pub struct LLMCapabilities {
    pub supported_languages: Vec<String>,
    pub max_code_length: usize,
    pub refinement_types: Vec<String>,
}
```

**Implementations**:

- `OllamaClient`: Interface with Ollama local LLM platform
- `LMStudioClient`: Interface with LM Studio local LLM platform
- `MockLLMClient`: For testing and development

### 3. Output Validator

**Purpose**: Validate LLM-refined code against requirements

**Interface**:

```rust
pub trait OutputValidator: Send + Sync {
    /// Validate refined code
    async fn validate(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<ValidationResult>;
    
    /// Check syntax validity
    fn validate_syntax(&self, code: &str) -> Result<()>;
    
    /// Check for breaking changes
    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>>;
}

pub struct ValidationResult {
    pub is_valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub breaking_changes: Vec<String>,
    pub confidence: f32,
}

pub struct ValidationIssue {
    pub severity: IssueSeverity,
    pub description: String,
    pub location: Option<String>,
    pub suggestion: Option<String>,
}

pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}
```

**Responsibilities**:

- Validate syntax of refined code
- Check against original requirements
- Detect breaking changes
- Provide detailed validation feedback

### 4. Progress Feedback Manager

**Purpose**: Provide real-time progress feedback during LLM processing

**Interface**:

```rust
pub trait ProgressFeedback: Send + Sync {
    /// Report progress update
    fn report_progress(&self, stage: RefinementStage, message: &str);
    
    /// Report completion
    fn report_completion(&self, result: &RefinementResult);
    
    /// Report error
    fn report_error(&self, error: &str);
}

pub enum RefinementStage {
    Initializing,
    PreparingContext,
    SendingToLLM,
    ProcessingByLLM,
    ValidatingOutput,
    Complete,
}
```

**Implementations**:

- `CLIProgressFeedback`: Console output for CLI
- `LogProgressFeedback`: Structured logging
- `CallbackProgressFeedback`: Custom callback handlers

## Data Models

### LLM Refinement Request

```rust
pub struct RefinementRequest {
    pub code: String,
    pub context: LLMContext,
    pub requirements: Vec<String>,
    pub focus_areas: Vec<String>,
    pub enabled: bool,
}
```

### LLM Refinement Response

```rust
pub struct RefinementResponse {
    pub refined_code: String,
    pub used_llm: bool,
    pub fallback_reason: Option<String>,
    pub suggestions: Vec<String>,
    pub changes_made: Vec<String>,
    pub confidence: f32,
    pub validation_result: ValidationResult,
    pub execution_time_ms: u64,
}
```

### Configuration

```rust
pub struct LLMConfig {
    pub enabled: bool,
    pub platform: LLMPlatform,
    pub endpoint: String,
    pub timeout_ms: u64,
    pub confidence_threshold: f32,
    pub max_retries: u32,
}

pub enum LLMPlatform {
    Ollama,
    LMStudio,
    Custom(String),
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Optional LLM Refinement

*For any* generated code, if LLM refinement is disabled, the system SHALL return the original static-generated code unchanged, and SHALL not attempt LLM processing.

**Validates: Requirements F2-2-1.1**

**Rationale**: This property ensures that LLM refinement is truly optional and doesn't interfere with normal workflows when disabled.

### Property 2: Local LLM Execution

*For any* LLM refinement operation when enabled, the system SHALL execute the LLM locally without making external API calls, and SHALL not transmit code to external services.

**Validates: Requirements F2-2-2.1**

**Rationale**: This property ensures privacy and security by guaranteeing that proprietary code never leaves the user's system.

### Property 3: Output Validation Against Requirements

*For any* LLM-refined code, the system SHALL validate the output against original requirements and acceptance criteria, and SHALL reject invalid output.

**Validates: Requirements F2-2-3.1**

**Rationale**: This property ensures that refined code maintains compliance with original specifications and quality standards.

### Property 4: Fallback on LLM Failure

*For any* LLM refinement operation, if the LLM component fails or becomes unavailable, the system SHALL automatically fall back to static code generation, and the final output SHALL be valid code.

**Validates: Requirements F2-2-4.1**

**Rationale**: This property ensures system reliability and prevents generation failures when LLM is unavailable.

### Property 5: Progress Feedback During Processing

*For any* LLM refinement operation when enabled, the system SHALL provide real-time progress feedback to the user indicating processing status and current stage.

**Validates: Requirements F2-2-5.1**

**Rationale**: This property improves user experience by providing visibility into LLM processing status.

## Error Handling

### LLM Unavailability

**Scenario**: LLM component is unavailable or unreachable

**Handling**:

1. Health check fails
2. Log warning with timestamp
3. Fall back to static generation
4. Return result with `used_llm: false` and fallback reason
5. Notify user that LLM refinement was skipped

**Example**:

```rust
RefinementResult {
    refined_code: static_generated_code,
    used_llm: false,
    fallback_reason: Some("LLM component unavailable".to_string()),
    confidence: 0.8,
    suggestions: vec![],
    changes_made: vec![],
}
```

### LLM Processing Timeout

**Scenario**: LLM processing exceeds timeout threshold

**Handling**:

1. Monitor execution time
2. If timeout exceeded, cancel LLM operation
3. Log timeout error
4. Fall back to static generation
5. Return result with timeout reason

**Example**:

```rust
RefinementResult {
    refined_code: static_generated_code,
    used_llm: false,
    fallback_reason: Some("LLM processing timeout after 30s".to_string()),
    confidence: 0.8,
    suggestions: vec![],
    changes_made: vec![],
}
```

### LLM Output Validation Failure

**Scenario**: LLM produces invalid or non-compliant code

**Handling**:

1. Validate LLM output syntax
2. Check against requirements
3. If invalid, log validation error
4. Fall back to original generated code
5. Return result with validation failure reason

**Example**:

```rust
RefinementResult {
    refined_code: original_generated_code,
    used_llm: false,
    fallback_reason: Some("LLM output validation failed: syntax error at line 42".to_string()),
    confidence: 0.8,
    suggestions: vec![],
    changes_made: vec![],
}
```

### Low Confidence Output

**Scenario**: LLM returns output with low confidence score

**Handling**:

1. Check confidence score
2. If below threshold (e.g., 0.6), log warning
3. Include confidence in result
4. Let caller decide whether to use refined code
5. Provide suggestions for improvement

**Example**:

```rust
RefinementResult {
    refined_code: llm_generated_code,
    used_llm: true,
    fallback_reason: None,
    confidence: 0.45,  // Below threshold
    suggestions: vec!["Consider reviewing changes manually"],
    changes_made: vec!["Refactored function signature"],
}
```

## Testing Strategy

### Unit Testing

**Test Coverage Areas**:

1. **LLM Executor**
   - Refinement is skipped when disabled
   - Refinement executes when enabled
   - Fallback occurs on LLM failure
   - Fallback occurs on invalid output
   - Original code is returned on fallback
   - Metadata is correctly populated

2. **LLM Client**
   - Health check succeeds when LLM available
   - Health check fails when LLM unavailable
   - Code refinement returns valid response
   - Timeout is respected
   - Error handling is correct

3. **Output Validator**
   - Valid code passes validation
   - Invalid code fails validation
   - Breaking changes are detected
   - Requirements are checked
   - Detailed error messages provided

4. **Progress Feedback**
   - Progress updates are reported
   - Completion is reported
   - Errors are reported
   - Callbacks are invoked correctly

**Example Unit Tests**:

```rust
#[test]
fn test_refinement_disabled_returns_original_code() {
    let executor = LLMExecutor::new(config_disabled);
    let result = executor.execute_with_fallback(&code, &context).await.unwrap();
    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}

#[test]
fn test_llm_unavailable_falls_back_to_static() {
    let executor = LLMExecutor::new(config_with_unavailable_llm);
    let result = executor.execute_with_fallback(&code, &context).await.unwrap();
    assert!(!result.used_llm);
    assert!(result.fallback_reason.is_some());
}

#[test]
fn test_invalid_output_falls_back_to_original() {
    let executor = LLMExecutor::new(config_with_invalid_output);
    let result = executor.execute_with_fallback(&code, &context).await.unwrap();
    assert_eq!(result.refined_code, code);
    assert!(!result.used_llm);
}
```

### Property-Based Testing

**Testing Framework**: `proptest` (Rust)

**Minimum Iterations**: 100 per property

**Property 1: Optional LLM Refinement**

```rust
// **Feature: m2-ai-integration, Property 1: Optional LLM Refinement**
// **Validates: Requirements F2-2-1.1**
#[test]
fn prop_optional_llm_refinement() {
    proptest!(|(code in arb_code_string())| {
        let executor_disabled = LLMExecutor::new(config_disabled);
        let result = executor_disabled.execute_with_fallback(&code, &context).await.unwrap();
        prop_assert_eq!(result.refined_code, code);
        prop_assert!(!result.used_llm);
    });
}
```

**Property 2: Local LLM Execution**

```rust
// **Feature: m2-ai-integration, Property 2: Local LLM Execution**
// **Validates: Requirements F2-2-2.1**
#[test]
fn prop_local_llm_execution() {
    proptest!(|(code in arb_code_string())| {
        let network_spy = NetworkSpy::new();
        let executor = LLMExecutor::new(config_enabled);
        let result = executor.execute_with_fallback(&code, &context).await.unwrap();
        // No external API calls should be made
        prop_assert_eq!(network_spy.external_calls(), 0);
    });
}
```

**Property 3: Output Validation Against Requirements**

```rust
// **Feature: m2-ai-integration, Property 3: Output Validation Against Requirements**
// **Validates: Requirements F2-2-3.1**
#[test]
fn prop_output_validation() {
    proptest!(|(code in arb_code_string(), requirements in arb_requirements())| {
        let executor = LLMExecutor::new(config_enabled);
        let result = executor.execute_with_fallback(&code, &context).await.unwrap();
        // If LLM was used, output must be valid
        if result.used_llm {
            prop_assert!(is_valid_code(&result.refined_code));
            prop_assert!(meets_requirements(&result.refined_code, &requirements));
        }
    });
}
```

**Property 4: Fallback on LLM Failure**

```rust
// **Feature: m2-ai-integration, Property 4: Fallback on LLM Failure**
// **Validates: Requirements F2-2-4.1**
#[test]
fn prop_fallback_on_llm_failure() {
    proptest!(|(code in arb_code_string())| {
        let executor = LLMExecutor::new(config_with_failing_llm);
        let result = executor.execute_with_fallback(&code, &context).await.unwrap();
        // Should fall back to static generation
        prop_assert!(!result.used_llm);
        // Output should be valid code
        prop_assert!(is_valid_code(&result.refined_code));
    });
}
```

**Property 5: Progress Feedback During Processing**

```rust
// **Feature: m2-ai-integration, Property 5: Progress Feedback During Processing**
// **Validates: Requirements F2-2-5.1**
#[test]
fn prop_progress_feedback() {
    proptest!(|(code in arb_code_string())| {
        let feedback_spy = ProgressFeedbackSpy::new();
        let executor = LLMExecutor::new_with_feedback(config_enabled, feedback_spy.clone());
        let result = executor.execute_with_fallback(&code, &context).await.unwrap();
        // Progress updates should be reported
        prop_assert!(feedback_spy.updates_count() > 0);
        // Completion should be reported
        prop_assert!(feedback_spy.completion_reported());
    });
}
```

## Implementation Considerations

### Performance

- Static code generation is always fast (< 100ms)
- LLM refinement is async and non-blocking
- Fallback to static generation is immediate (< 1ms)
- No performance overhead when LLM is disabled
- Timeout prevents indefinite waiting

### Security

- Code is never sent to external services
- LLM context includes only necessary information
- Error messages don't leak sensitive information
- Validation prevents malicious code injection
- Local execution ensures data privacy

### Extensibility

- LLM client interface allows different implementations
- Output validator can be customized
- Progress feedback can be extended
- Configuration is flexible and extensible
- Fallback strategy can be customized

### Reliability

- Automatic fallback ensures system always works
- Health checks prevent cascading failures
- Timeout prevents indefinite waiting
- Validation prevents invalid code propagation
- Comprehensive error handling and logging

## Related Documentation

- **Milestone Requirements**: `../../requirements.md`
- **Milestone Design**: `../../design.md`
- **Feature Requirements**: `requirements.md`
- **Workspace Rules**: `.kiro/steering/specification-driven-development.md`
- **Testing Strategies**: `.kiro/steering/testing-strategies.md`

---

**Last Updated**: November 19, 2025
**Status**: Design Complete - Ready for Implementation Planning
