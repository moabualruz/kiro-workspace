# M2: AI Integration — Design Document

## Overview

This design document outlines the technical architecture for M2: AI Integration, which enables structured communication between AI and Automation components and integrates local LLM capabilities for code refinement. The milestone implements two core features: (1) a structured AI-Automation communication protocol with JSON schema validation and confidence scoring, and (2) local LLM integration with fallback to static generation for reliability.

**Traceability**: Implements REQ-P-5 (AI-Augmented Generation) from project-level requirements

## Architecture

### High-Level System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Automation System                         │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐         ┌──────────────────┐          │
│  │  Workflow Engine │◄────────┤  Protocol Layer  │          │
│  └──────────────────┘         └──────────────────┘          │
│           │                            ▲                     │
│           │                            │                     │
│           ▼                            │                     │
│  ┌──────────────────┐         ┌──────────────────┐          │
│  │ Code Generation  │         │ Message Validation
│  └──────────────────┘         └──────────────────┘          │
│           │                            ▲                     │
│           │                            │                     │
│           ▼                            │                     │
│  ┌──────────────────┐         ┌──────────────────┐          │
│  │ LLM Integration  │◄────────┤ AI Component     │          │
│  └──────────────────┘         └──────────────────┘          │
│           │                                                   │
│           ▼                                                   │
│  ┌──────────────────┐                                        │
│  │ Output Validation│                                        │
│  └──────────────────┘                                        │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Communication Flow

```
1. Automation sends AnalysisRequest (phase-specific message)
   ↓
2. Protocol Layer validates message against JSON schema
   ↓
3. AI Component processes request
   ↓
4. AI sends AnalysisResponse with confidence score (0.0-1.0)
   ↓
5. Protocol Layer validates response
   ↓
6. If confidence >= threshold:
   - Proceed to code generation
   Else:
   - Send ClarificationRequest
   - Receive ClarificationResponse
   - Refine analysis
   ↓
7. Code Generation phase
   ↓
8. If LLM enabled:
   - Send code to LLM for refinement
   - LLM processes locally (no external calls)
   - Receive refined code with suggestions
   Else:
   - Use static generation
   ↓
9. If LLM fails:
   - Fall back to static generation
   - Continue with generated code
   ↓
10. Output Validation phase
    ↓
11. Final code approved
```

## Components and Interfaces

### 1. Protocol Layer

**Purpose**: Manage structured communication between AI and Automation components

**Message Types**:

```rust
pub struct AIMessage {
    pub message_id: String,
    pub phase: WorkflowPhase,
    pub message_type: AIMessageType,
    pub payload: serde_json::Value,
    pub confidence: f32,  // 0.0 to 1.0
    pub timestamp: DateTime<Utc>,
}

pub enum AIMessageType {
    AnalysisResponse,
    ClarificationResponse,
    RefinementResponse,
    ValidationResponse,
    DisagreementNotification,
}

pub struct AutomationMessage {
    pub message_id: String,
    pub phase: WorkflowPhase,
    pub message_type: AutomationMessageType,
    pub payload: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

pub enum AutomationMessageType {
    AnalysisRequest,
    ClarificationRequest,
    RefinementRequest,
    ValidationRequest,
    ApprovalRequest,
}

pub enum WorkflowPhase {
    Analysis,
    Generation,
    Refinement,
    Validation,
}
```

**JSON Schema Validation**:

Each message type has a corresponding JSON schema that defines:

- Required fields
- Field types and constraints
- Nested object structures
- Confidence score range (0.0-1.0)
- Timestamp format (ISO 8601)

**Interfaces**:

```rust
pub trait ProtocolValidator: Send + Sync {
    fn validate_ai_message(&self, message: &AIMessage) -> Result<()>;
    fn validate_automation_message(&self, message: &AutomationMessage) -> Result<()>;
    fn get_schema(&self, message_type: &str) -> Result<JsonSchema>;
}

pub trait ProtocolHandler: Send + Sync {
    async fn handle_ai_message(&self, message: AIMessage) -> Result<()>;
    async fn handle_automation_message(&self, message: AutomationMessage) -> Result<()>;
    fn register_handler(&mut self, phase: WorkflowPhase, handler: Box<dyn MessageHandler>);
}

pub trait MessageHandler: Send + Sync {
    async fn handle(&self, message: &serde_json::Value) -> Result<serde_json::Value>;
}
```

### 2. LLM Integration Layer

**Purpose**: Manage local LLM execution with fallback to static generation

**LLM Client Interface**:

```rust
pub trait LLMClient: Send + Sync {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse>;
    
    async fn validate_output(
        &self,
        original: &str,
        refined: &str,
    ) -> Result<ValidationResult>;
    
    async fn is_available(&self) -> bool;
    async fn health_check(&self) -> Result<HealthStatus>;
}

pub struct LLMContext {
    pub project_name: String,
    pub file_type: String,
    pub language: String,
    pub constraints: Vec<String>,
    pub workspace_rules: Vec<String>,
}

pub struct LLMResponse {
    pub refined_code: String,
    pub suggestions: Vec<String>,
    pub confidence: f32,
    pub changes_made: Vec<String>,
}

pub struct ValidationResult {
    pub is_valid: bool,
    pub issues: Vec<String>,
    pub suggestions: Vec<String>,
}

pub enum HealthStatus {
    Healthy,
    Degraded,
    Unavailable,
}
```

**Execution Order**:

1. Static code generation (always)
2. Validation of generated code
3. Developer approval (if required)
4. LLM mode check (if enabled)
5. LLM refinement (if available)
6. LLM output validation
7. Final code approval

**Fallback Strategy**:

- If LLM is unavailable: Use static generation
- If LLM fails during refinement: Use original generated code
- If LLM output is invalid: Use original generated code
- If LLM confidence is low: Request developer review

**Interfaces**:

```rust
pub trait LLMExecutor: Send + Sync {
    async fn execute_refinement(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;
    
    async fn execute_with_fallback(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<String>;
}

pub struct RefinementResult {
    pub refined_code: String,
    pub used_llm: bool,
    pub fallback_reason: Option<String>,
    pub confidence: f32,
}
```

### 3. Message Validation Layer

**Purpose**: Validate all messages against JSON schemas before processing

**Validation Rules**:

- All messages must have valid `message_id` (UUID format)
- All messages must have valid `timestamp` (ISO 8601 format)
- AI messages must have `confidence` between 0.0 and 1.0
- All messages must have valid `phase` (one of: Analysis, Generation, Refinement, Validation)
- Payload must be valid JSON and match phase-specific schema
- Message type must be valid for the phase

**Interfaces**:

```rust
pub trait SchemaValidator: Send + Sync {
    fn validate(&self, message: &serde_json::Value, schema: &JsonSchema) -> Result<()>;
    fn get_schema_for_phase(&self, phase: WorkflowPhase, message_type: &str) -> Result<JsonSchema>;
}

pub struct ValidationError {
    pub message_id: String,
    pub errors: Vec<String>,
    pub timestamp: DateTime<Utc>,
}
```

## Data Models

### Message Structure

**AI Message Schema**:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "required": ["message_id", "phase", "message_type", "payload", "confidence", "timestamp"],
  "properties": {
    "message_id": {
      "type": "string",
      "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
    },
    "phase": {
      "type": "string",
      "enum": ["Analysis", "Generation", "Refinement", "Validation"]
    },
    "message_type": {
      "type": "string",
      "enum": ["AnalysisResponse", "ClarificationResponse", "RefinementResponse", "ValidationResponse", "DisagreementNotification"]
    },
    "payload": {
      "type": "object"
    },
    "confidence": {
      "type": "number",
      "minimum": 0.0,
      "maximum": 1.0
    },
    "timestamp": {
      "type": "string",
      "format": "date-time"
    }
  }
}
```

**Automation Message Schema**:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "required": ["message_id", "phase", "message_type", "payload", "timestamp"],
  "properties": {
    "message_id": {
      "type": "string",
      "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
    },
    "phase": {
      "type": "string",
      "enum": ["Analysis", "Generation", "Refinement", "Validation"]
    },
    "message_type": {
      "type": "string",
      "enum": ["AnalysisRequest", "ClarificationRequest", "RefinementRequest", "ValidationRequest", "ApprovalRequest"]
    },
    "payload": {
      "type": "object"
    },
    "timestamp": {
      "type": "string",
      "format": "date-time"
    }
  }
}
```

### Phase-Specific Message Payloads

**Analysis Phase**:

```rust
pub struct AnalysisRequest {
    pub project_name: String,
    pub context: String,
    pub requirements: Vec<String>,
}

pub struct AnalysisResponse {
    pub analysis: String,
    pub identified_patterns: Vec<String>,
    pub recommendations: Vec<String>,
    pub confidence: f32,
}
```

**Generation Phase**:

```rust
pub struct GenerationRequest {
    pub analysis_id: String,
    pub template: String,
    pub parameters: serde_json::Value,
}

pub struct GenerationResponse {
    pub generated_code: String,
    pub quality_metrics: QualityMetrics,
    pub confidence: f32,
}

pub struct QualityMetrics {
    pub complexity_score: f32,
    pub maintainability_score: f32,
    pub test_coverage_estimate: f32,
}
```

**Refinement Phase**:

```rust
pub struct RefinementRequest {
    pub code: String,
    pub context: LLMContext,
    pub focus_areas: Vec<String>,
}

pub struct RefinementResponse {
    pub refined_code: String,
    pub improvements: Vec<String>,
    pub confidence: f32,
}
```

**Validation Phase**:

```rust
pub struct ValidationRequest {
    pub code: String,
    pub requirements: Vec<String>,
}

pub struct ValidationResponse {
    pub is_valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub confidence: f32,
}

pub struct ValidationIssue {
    pub severity: IssueSeverity,
    pub description: String,
    pub location: String,
    pub suggestion: Option<String>,
}

pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Message Schema Validation

*For any* AI or Automation message, the system SHALL validate it against the appropriate JSON schema before processing, and reject invalid messages with a clear error.

**Validates: Requirements M2-1.1**

**Rationale**: This property ensures that all inter-component communication is reliable and well-formed. By validating every message, we prevent malformed data from causing cascading failures.

### Property 2: Phase-Specific Message Types

*For any* workflow phase (Analysis, Generation, Refinement, Validation), the system SHALL support distinct message types appropriate to that phase, and reject messages with incorrect phase/type combinations.

**Validates: Requirements M2-1.2**

**Rationale**: This property ensures that the protocol supports phase-specific collaboration. Each phase has different information needs, and enforcing distinct message types prevents confusion and enables precise communication.

### Property 3: Confidence Score Presence and Range

*For any* AI response message, the system SHALL include a confidence score field with a value between 0.0 and 1.0 (inclusive), and reject responses without valid confidence scores.

**Validates: Requirements M2-1.3**

**Rationale**: This property ensures transparency about AI component certainty. The Automation system can use confidence scores to make informed decisions about response quality and whether to request clarification.

### Property 4: LLM Refinement Availability

*For any* generated code, the system SHALL provide an optional refinement step that can be enabled or disabled, and the refinement step SHALL only execute when explicitly enabled.

**Validates: Requirements M2-2.1**

**Rationale**: This property ensures that LLM refinement is truly optional and doesn't interfere with normal code generation workflows. Developers can choose whether to use LLM refinement based on their needs.

### Property 5: Local LLM Execution

*For any* LLM refinement operation when enabled, the system SHALL execute the LLM locally without making external API calls, and SHALL not transmit code to external services.

**Validates: Requirements M2-2.2**

**Rationale**: This property ensures privacy and security. By executing LLM locally, we guarantee that proprietary code never leaves the user's system, addressing privacy concerns about cloud-based competitors.

### Property 6: LLM Fallback on Failure

*For any* LLM refinement operation, if the LLM component fails or becomes unavailable, the system SHALL automatically fall back to static code generation using predefined templates and rules, and the final output SHALL be valid code.

**Validates: Requirements M2-2.3**

**Rationale**: This property ensures system reliability. Even if LLM is unavailable, the system continues to function and produces valid code. This makes the system more robust than competitors that depend entirely on LLM availability.

## Error Handling

### Message Validation Errors

**Scenario**: Invalid message received

**Handling**:

1. Log validation error with message ID and specific validation failures
2. Return `ValidationError` with detailed error messages
3. Do not process invalid message
4. Notify sender of validation failure
5. Provide guidance on correct message format

**Example**:

```rust
ValidationError {
    message_id: "abc-123",
    errors: vec![
        "confidence must be between 0.0 and 1.0, got 1.5",
        "timestamp must be ISO 8601 format, got '2024-01-01'"
    ],
    timestamp: now()
}
```

### LLM Unavailability

**Scenario**: LLM component is unavailable

**Handling**:

1. Check LLM health status
2. If unavailable, log warning
3. Fall back to static generation
4. Continue with generated code
5. Notify user that LLM refinement was skipped

**Example**:

```rust
RefinementResult {
    refined_code: static_generated_code,
    used_llm: false,
    fallback_reason: Some("LLM component unavailable".to_string()),
    confidence: 0.8,
}
```

### LLM Output Validation Failure

**Scenario**: LLM produces invalid code

**Handling**:

1. Validate LLM output against syntax rules
2. If invalid, log error
3. Fall back to original generated code
4. Notify user of LLM failure
5. Continue with original code

**Example**:

```rust
RefinementResult {
    refined_code: original_generated_code,
    used_llm: false,
    fallback_reason: Some("LLM output validation failed: syntax error at line 42".to_string()),
    confidence: 0.8,
}
```

### Low Confidence Responses

**Scenario**: AI component returns low confidence response

**Handling**:

1. Check confidence score
2. If below threshold (e.g., 0.6), request clarification
3. Send `ClarificationRequest` to AI component
4. Receive `ClarificationResponse`
5. Refine analysis based on clarification
6. Proceed with refined analysis

**Example**:

```rust
if response.confidence < CONFIDENCE_THRESHOLD {
    let clarification = send_clarification_request(&response).await?;
    let refined_response = process_clarification(&clarification).await?;
    proceed_with_analysis(&refined_response).await?;
}
```

## Testing Strategy

### Unit Testing

**Test Coverage Areas**:

1. **Message Validation**
   - Valid messages pass validation
   - Invalid messages are rejected
   - Confidence scores outside range are rejected
   - Missing required fields are rejected
   - Invalid phase/type combinations are rejected

2. **Protocol Handler**
   - Messages are routed to correct handlers
   - Handlers receive correct message data
   - Response messages are created correctly
   - Message IDs are preserved through communication

3. **LLM Executor**
   - Refinement is skipped when disabled
   - Refinement executes when enabled
   - Fallback occurs on LLM failure
   - Fallback occurs on invalid output
   - Original code is returned on fallback

4. **Schema Validation**
   - Schemas are loaded correctly
   - Validation rules are applied correctly
   - Error messages are descriptive
   - All phase-specific schemas are available

**Example Unit Tests**:

```rust
#[test]
fn test_confidence_score_validation() {
    let valid_message = create_ai_message_with_confidence(0.75);
    assert!(validator.validate_ai_message(&valid_message).is_ok());
    
    let invalid_message = create_ai_message_with_confidence(1.5);
    assert!(validator.validate_ai_message(&invalid_message).is_err());
}

#[test]
fn test_phase_specific_message_types() {
    let analysis_msg = create_message(WorkflowPhase::Analysis, AIMessageType::AnalysisResponse);
    assert!(validator.validate_ai_message(&analysis_msg).is_ok());
    
    let invalid_msg = create_message(WorkflowPhase::Analysis, AIMessageType::RefinementResponse);
    assert!(validator.validate_ai_message(&invalid_msg).is_err());
}
```

### Property-Based Testing

**Testing Framework**: `proptest` (Rust)

**Minimum Iterations**: 100 per property

**Property 1: Message Schema Validation**

```rust
// **Feature: m2-ai-integration, Property 1: Message Schema Validation**
// **Validates: Requirements M2-1.1**
#[test]
fn prop_message_schema_validation() {
    proptest!(|(message in arb_ai_message())| {
        let result = validator.validate_ai_message(&message);
        // Valid messages should pass
        if is_valid_message(&message) {
            prop_assert!(result.is_ok());
        }
        // Invalid messages should fail
        if !is_valid_message(&message) {
            prop_assert!(result.is_err());
        }
    });
}
```

**Property 2: Phase-Specific Message Types**

```rust
// **Feature: m2-ai-integration, Property 2: Phase-Specific Message Types**
// **Validates: Requirements M2-1.2**
#[test]
fn prop_phase_specific_message_types() {
    proptest!(|(phase in arb_workflow_phase(), msg_type in arb_ai_message_type())| {
        let message = create_message(phase, msg_type);
        let result = validator.validate_ai_message(&message);
        // Valid phase/type combinations should pass
        if is_valid_combination(phase, msg_type) {
            prop_assert!(result.is_ok());
        }
        // Invalid combinations should fail
        if !is_valid_combination(phase, msg_type) {
            prop_assert!(result.is_err());
        }
    });
}
```

**Property 3: Confidence Score Presence and Range**

```rust
// **Feature: m2-ai-integration, Property 3: Confidence Score Presence and Range**
// **Validates: Requirements M2-1.3**
#[test]
fn prop_confidence_score_validation() {
    proptest!(|(confidence in 0.0f32..=1.0f32)| {
        let message = create_ai_message_with_confidence(confidence);
        let result = validator.validate_ai_message(&message);
        prop_assert!(result.is_ok());
        prop_assert!(message.confidence >= 0.0 && message.confidence <= 1.0);
    });
}
```

**Property 4: LLM Refinement Availability**

```rust
// **Feature: m2-ai-integration, Property 4: LLM Refinement Availability**
// **Validates: Requirements M2-2.1**
#[test]
fn prop_llm_refinement_availability() {
    proptest!(|(code in arb_code_string(), enabled in any::<bool>())| {
        let result = executor.execute_with_fallback(&code, enabled).await;
        prop_assert!(result.is_ok());
        // Refinement should only execute when enabled
        if enabled {
            prop_assert!(result.unwrap().used_llm || result.unwrap().fallback_reason.is_some());
        }
    });
}
```

**Property 5: Local LLM Execution**

```rust
// **Feature: m2-ai-integration, Property 5: Local LLM Execution**
// **Validates: Requirements M2-2.2**
#[test]
fn prop_local_llm_execution() {
    proptest!(|(code in arb_code_string())| {
        let network_spy = NetworkSpy::new();
        let result = executor.execute_refinement(&code, &context).await;
        prop_assert!(result.is_ok());
        // No external API calls should be made
        prop_assert!(network_spy.external_calls() == 0);
    });
}
```

**Property 6: LLM Fallback on Failure**

```rust
// **Feature: m2-ai-integration, Property 6: LLM Fallback on Failure**
// **Validates: Requirements M2-2.3**
#[test]
fn prop_llm_fallback_on_failure() {
    proptest!(|(code in arb_code_string())| {
        let llm_client = FailingLLMClient::new();
        let result = executor.execute_with_fallback(&code, true).await;
        prop_assert!(result.is_ok());
        // Should fall back to static generation
        prop_assert!(!result.unwrap().used_llm);
        // Output should be valid code
        prop_assert!(is_valid_code(&result.unwrap().refined_code));
    });
}
```

## Implementation Considerations

### Performance

- Message validation should be fast (< 1ms per message)
- LLM execution is async and non-blocking
- Fallback to static generation is immediate
- No performance overhead when LLM is disabled

### Security

- All messages are validated before processing
- No code is sent to external services
- LLM context includes only necessary information
- Error messages don't leak sensitive information

### Extensibility

- Protocol can be extended with new message types
- New workflow phases can be added
- LLM client interface allows different implementations
- Schema validation is pluggable

## Related Documentation

- **Project Requirements**: `.kiro/specs/automation-completion/requirements.md`
- **Project Design**: `.kiro/specs/automation-completion/design.md`
- **Workspace Rules**: `.kiro/steering/specification-driven-development.md`
- **Testing Strategies**: `.kiro/steering/testing-strategies.md`

---

**Last Updated**: November 19, 2025
**Status**: Design Complete - Ready for Implementation Planning
