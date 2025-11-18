# AI-Automation Protocol - Public API Documentation

## Overview

The AI-Automation Protocol provides a structured communication framework for reliable collaboration between AI and Automation components. This document describes the complete public API.

## Core Types

### Message

The fundamental unit of communication between AI and Automation components.

```rust
pub struct Message {
    pub message_type: String,      // "AnalysisRequest", "AnalysisResponse", etc.
    pub phase: String,             // "analysis", "clarification", "refinement", "validation"
    pub request_id: String,        // UUID for request tracking
    pub timestamp: DateTime<Utc>,  // ISO8601 timestamp
    pub content: serde_json::Value,// Phase-specific content
    pub metadata: MessageMetadata,  // Common metadata
}

impl Message {
    pub fn new(
        message_type: String,
        phase: String,
        request_id: String,
        content: serde_json::Value,
        metadata: MessageMetadata,
    ) -> Self;
    
    pub fn message_type(&self) -> &str;
    pub fn phase(&self) -> &str;
    pub fn request_id(&self) -> &str;
}
```

### MessageMetadata

Metadata common to all messages.

```rust
pub struct MessageMetadata {
    pub project_id: String,           // Project identifier
    pub user_id: String,              // User identifier
    pub correlation_id: String,       // Trace ID for distributed tracing
    pub processing_time: Option<u64>, // Processing time in milliseconds
    pub model: Option<String>,        // AI model name
    pub version: Option<String>,      // Protocol version
}

impl MessageMetadata {
    pub fn new(project_id: String, user_id: String, correlation_id: String) -> Self;
    pub fn with_processing_time(self, time_ms: u64) -> Self;
    pub fn with_model(self, model: String) -> Self;
    pub fn with_version(self, version: String) -> Self;
}
```

### ConfidenceScore

Represents the AI's confidence in a response.

```rust
pub struct ConfidenceScore {
    pub score: f64,                    // 0.0 to 1.0
    pub reasoning: String,             // Why this confidence level
    pub factors: Vec<ConfidenceFactor>,// Contributing factors
}

impl ConfidenceScore {
    pub fn new(score: f64, reasoning: String) -> Self;
    pub fn add_factor(self, name: String, weight: f64, value: f64) -> Self;
    pub fn calculate_from_factors(&mut self);
}
```

### ConfidenceFactor

Individual factor contributing to confidence score.

```rust
pub struct ConfidenceFactor {
    pub name: String,   // Factor name
    pub weight: f64,    // Weight (0.0 to 1.0)
    pub value: f64,     // Value (0.0 to 1.0)
}
```

## Phase-Specific Message Types

### Analysis Phase

#### AnalysisRequest

```rust
pub struct AnalysisRequest {
    pub requirements: AnalysisRequirements,
}

pub struct AnalysisRequirements {
    pub description: String,
    pub context: String,
    pub constraints: Vec<String>,
}
```

#### AnalysisResponse

```rust
pub struct AnalysisResponse {
    pub analysis: Analysis,
    pub confidence: f64,
}

pub struct Analysis {
    pub summary: String,
    pub insights: Vec<String>,
    pub recommendations: Vec<String>,
    pub risks: Vec<String>,
}
```

### Clarification Phase

#### ClarificationRequest

```rust
pub struct ClarificationRequest {
    pub ambiguities: Vec<Ambiguity>,
}

pub struct Ambiguity {
    pub topic: String,
    pub description: String,
    pub options: Vec<String>,
}
```

#### ClarificationResponse

```rust
pub struct ClarificationResponse {
    pub clarifications: Vec<Clarification>,
    pub confidence: f64,
}

pub struct Clarification {
    pub topic: String,
    pub resolution: String,
    pub rationale: String,
}
```

### Refinement Phase

#### RefinementRequest

```rust
pub struct RefinementRequest {
    pub artifact: Artifact,
    pub refinement_goals: Vec<String>,
}

pub struct Artifact {
    pub artifact_type: String, // "code", "design", "documentation"
    pub content: String,
    pub language: String,
    pub context: String,
}
```

#### RefinementResponse

```rust
pub struct RefinementResponse {
    pub refined_artifact: RefinedArtifact,
    pub confidence: f64,
}

pub struct RefinedArtifact {
    pub artifact_type: String,
    pub content: String,
    pub language: String,
    pub changes: Vec<String>,
}
```

### Validation Phase

#### ValidationRequest

```rust
pub struct ValidationRequest {
    pub artifact: Artifact,
    pub requirements: ValidationRequirements,
}

pub struct ValidationRequirements {
    pub description: String,
    pub acceptance_criteria: Vec<String>,
}
```

#### ValidationResponse

```rust
pub struct ValidationResponse {
    pub validation: Validation,
    pub confidence: f64,
}

pub struct Validation {
    pub is_valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub suggestions: Vec<String>,
}

pub struct ValidationIssue {
    pub severity: String, // "error", "warning", "info"
    pub message: String,
    pub location: String,
}
```

## Error Types

### ProtocolError

```rust
pub enum ProtocolError {
    ValidationError(String),      // Schema validation failed
    RoutingError(String),         // No handler for phase
    TimeoutError(String),         // Request timed out
    LoggingError(String),         // Failed to log interaction
    DisagreementError(String),    // Disagreement resolution failed
    FallbackError(String),        // Fallback mechanism failed
    ConfigError(String),          // Configuration error
    UnknownMessageType(String),   // Unknown message type
    InvalidMessageFormat(String), // Invalid message format
    SerializationError(String),   // Serialization error
}

pub type ProtocolResult<T> = Result<T, ProtocolError>;
```

## Core Traits

### MessageValidator

Validates messages against JSON schemas.

```rust
pub trait MessageValidator {
    fn validate(&self, message: &Message) -> Result<(), ProtocolError>;
    fn validate_schema(&self, message: &Message, schema: &JsonSchema) -> Result<(), ProtocolError>;
    fn register_schema(&mut self, message_type: &str, schema: JsonSchema);
    fn get_schema(&self, message_type: &str) -> Option<&JsonSchema>;
}
```

### MessageRouter

Routes messages to appropriate handlers based on phase.

```rust
pub trait MessageRouter {
    fn route(&self, message: &Message) -> Result<MessageHandler, ProtocolError>;
    fn register_handler(&mut self, phase: &str, handler: Box<dyn MessageHandler>);
    fn get_handler(&self, phase: &str) -> Option<&dyn MessageHandler>;
}
```

### TimeoutManager

Manages request timeouts (default 30 seconds).

```rust
pub trait TimeoutManager {
    fn start_timeout(&self, request_id: &str, duration: Duration) -> TimeoutHandle;
    fn cancel_timeout(&self, handle: TimeoutHandle);
    fn is_timed_out(&self, request_id: &str) -> bool;
}
```

### InteractionLogger

Logs all AI-Automation interactions.

```rust
pub trait InteractionLogger {
    fn log_request(&self, message: &Message) -> Result<(), ProtocolError>;
    fn log_response(&self, message: &Message) -> Result<(), ProtocolError>;
    fn log_error(&self, request_id: &str, error: &str) -> Result<(), ProtocolError>;
    fn log_timeout(&self, request_id: &str) -> Result<(), ProtocolError>;
    fn log_fallback(&self, request_id: &str, reason: &str) -> Result<(), ProtocolError>;
    fn query_interactions(&self, filter: &InteractionFilter) -> Result<Vec<Interaction>, ProtocolError>;
}
```

### FallbackHandler

Provides fallback when AI is unavailable.

```rust
pub trait FallbackHandler {
    fn handle_fallback(&self, request_id: &str, reason: &str) -> Result<Message, ProtocolError>;
    fn is_fallback_available(&self) -> bool;
}
```

## Coordinator

### ProtocolCoordinator

Wires together all components and orchestrates the complete request-response workflow.

```rust
pub struct ProtocolCoordinator {
    // Internal components
}

impl ProtocolCoordinator {
    pub fn new() -> Self;
    pub fn with_validator(self, validator: Arc<dyn MessageValidator>) -> Self;
    pub fn with_router(self, router: Arc<dyn MessageRouter>) -> Self;
    pub fn with_timeout_manager(self, manager: Arc<dyn TimeoutManager>) -> Self;
    pub fn with_logger(self, logger: Arc<dyn InteractionLogger>) -> Self;
    pub fn with_fallback_handler(self, handler: Arc<dyn FallbackHandler>) -> Self;
    pub fn with_disagreement_detector(self, detector: Arc<dyn DisagreementDetector>) -> Self;
    pub fn with_disagreement_escalator(self, escalator: Arc<dyn DisagreementEscalator>) -> Self;
    pub fn with_default_timeout(self, duration: Duration) -> Self;
    pub fn process_message(&self, message: &Message) -> ProtocolResult<Message>;
}
```

## Configuration

### ProtocolConfig

```rust
pub struct ProtocolConfig {
    pub timeout_duration: Duration,
    pub max_message_size: usize,
    pub log_retention_days: u32,
    pub log_rotation_size_mb: u32,
    pub enable_compression: bool,
}
```

## Disagreement

### Disagreement

```rust
pub struct Disagreement {
    pub id: String,
    pub request_id: String,
    pub ai_recommendation: String,
    pub automation_result: String,
    pub difference: String,
    pub severity: DisagreementSeverity,
    pub resolution_status: ResolutionStatus,
    pub developer_decision: Option<String>,
    pub timestamp: DateTime<Utc>,
}

pub enum DisagreementSeverity {
    Critical,  // Blocks execution
    High,      // Requires review
    Medium,    // Should review
    Low,       // Informational
}

pub enum ResolutionStatus {
    Pending,
    Approved,
    Rejected,
    Escalated,
}
```

## Metrics

### ProtocolMetrics

```rust
pub struct ProtocolMetrics {
    pub message_throughput: f64,
    pub timeout_rate: f64,
    pub error_rate: f64,
    pub fallback_rate: f64,
    pub average_processing_time: u64,
}
```

## Usage Examples

### Creating an Analysis Request

```rust
use workspace_tools::protocol::{
    Message, MessageMetadata, AnalysisRequest, AnalysisRequirements
};
use uuid::Uuid;

let request_id = Uuid::new_v4().to_string();
let metadata = MessageMetadata::new(
    "project-1".to_string(),
    "user-1".to_string(),
    "corr-1".to_string(),
);

let analysis_req = AnalysisRequest {
    requirements: AnalysisRequirements {
        description: "Create a User entity with authentication".to_string(),
        context: "Building a REST API with Rust and Axum".to_string(),
        constraints: vec![
            "Must use PostgreSQL".to_string(),
            "Must support JWT tokens".to_string(),
        ],
    },
};

let message = Message::new(
    "AnalysisRequest".to_string(),
    "analysis".to_string(),
    request_id,
    serde_json::to_value(&analysis_req).unwrap(),
    metadata,
);
```

### Working with Confidence Scores

```rust
use workspace_tools::protocol::ConfidenceScore;

let mut confidence = ConfidenceScore::new(0.0, "Analysis confidence".to_string())
    .add_factor("requirement_clarity".to_string(), 0.4, 0.95)
    .add_factor("domain_knowledge".to_string(), 0.3, 0.90)
    .add_factor("context_completeness".to_string(), 0.3, 0.85);

confidence.calculate_from_factors();
println!("Confidence score: {}", confidence.score); // ~0.91
```

### Error Handling

```rust
use workspace_tools::protocol::{Message, ProtocolError};

fn process_message(message: &Message) -> Result<(), ProtocolError> {
    // Validate message
    // Route to handler
    // Start timeout
    // Process message
    // Log interaction
    // Cancel timeout
    // Return response
    Ok(())
}
```

## Best Practices

### Message Design

- Keep messages focused and specific
- Provide complete context for AI understanding
- Include constraints and requirements clearly
- Use consistent terminology

### Confidence Interpretation

- Don't rely solely on confidence scores
- Consider confidence factors and reasoning
- Review low-confidence responses carefully
- Track confidence trends over time

### Error Handling

- Always handle ProtocolError variants
- Log errors with full context
- Implement retry logic for transient errors
- Escalate critical errors to developers

### Performance

- Monitor message throughput
- Track timeout rates
- Analyze error patterns
- Optimize message size

## Related Documentation

- **Requirements**: See `.kiro/specs/automation-completion/milestones/m2-ai-integration/features/ai-automation-protocol/requirements.md`
- **Design**: See `.kiro/specs/automation-completion/milestones/m2-ai-integration/features/ai-automation-protocol/design.md`
- **Tests**: See `tests/protocol_e2e_tests.rs`
- **Examples**: See `src/protocol/examples.rs`
