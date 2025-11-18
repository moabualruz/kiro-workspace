# AI-Automation Protocol

A structured communication framework for reliable collaboration between AI and Automation components.

## Overview

The AI-Automation Protocol provides:

- **Structured Messages**: JSON schema-validated messages for reliable communication
- **Phase-Specific Types**: Distinct message formats for each workflow phase (Analysis, Clarification, Refinement, Validation)
- **Confidence Scoring**: Numerical confidence levels (0.0-1.0) for AI responses with contributing factors
- **Disagreement Resolution**: Conflict detection and escalation to developers
- **Comprehensive Logging**: Complete audit trail of all interactions with timestamps and outcomes
- **Timeout Handling**: Request cancellation and fallback mechanisms (default 30 seconds)
- **Error Handling**: Detailed error messages and recovery strategies

## Quick Start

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

### Creating an Analysis Response

```rust
use workspace_tools::protocol::{
    Message, MessageMetadata, AnalysisResponse, Analysis
};
use uuid::Uuid;

let request_id = Uuid::new_v4().to_string();
let metadata = MessageMetadata::new(
    "project-1".to_string(),
    "user-1".to_string(),
    "corr-1".to_string(),
).with_processing_time(150).with_model("gpt-4".to_string());

let analysis_resp = AnalysisResponse {
    analysis: Analysis {
        summary: "User entity with email and password fields".to_string(),
        insights: vec![
            "Email should be unique".to_string(),
            "Password should be hashed".to_string(),
        ],
        recommendations: vec![
            "Use bcrypt for password hashing".to_string(),
            "Add created_at timestamp".to_string(),
        ],
        risks: vec![
            "Password storage security".to_string(),
        ],
    },
    confidence: 0.95,
};

let message = Message::new(
    "AnalysisResponse".to_string(),
    "analysis".to_string(),
    request_id,
    serde_json::to_value(&analysis_resp).unwrap(),
    metadata,
);
```

## Message Types

### Analysis Phase

**AnalysisRequest**: AI analyzes requirements and provides initial insights

```json
{
  "type": "AnalysisRequest",
  "phase": "analysis",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "requirements": {
    "description": "string",
    "context": "string",
    "constraints": ["string"]
  },
  "metadata": {
    "projectId": "string",
    "userId": "string",
    "correlationId": "string"
  }
}
```

**AnalysisResponse**: AI provides analysis results

```json
{
  "type": "AnalysisResponse",
  "phase": "analysis",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "analysis": {
    "summary": "string",
    "insights": ["string"],
    "recommendations": ["string"],
    "risks": ["string"]
  },
  "confidence": 0.85,
  "metadata": {
    "processingTime": "milliseconds",
    "model": "string",
    "version": "string"
  }
}
```

### Clarification Phase

**ClarificationRequest**: AI clarifies ambiguous requirements

```json
{
  "type": "ClarificationRequest",
  "phase": "clarification",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "ambiguities": [
    {
      "topic": "string",
      "description": "string",
      "options": ["string"]
    }
  ],
  "metadata": {
    "projectId": "string",
    "userId": "string",
    "correlationId": "string"
  }
}
```

**ClarificationResponse**: AI provides clarifications

```json
{
  "type": "ClarificationResponse",
  "phase": "clarification",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "clarifications": [
    {
      "topic": "string",
      "resolution": "string",
      "rationale": "string"
    }
  ],
  "confidence": 0.90,
  "metadata": {
    "processingTime": "milliseconds",
    "model": "string",
    "version": "string"
  }
}
```

### Refinement Phase

**RefinementRequest**: AI refines generated code or artifacts

```json
{
  "type": "RefinementRequest",
  "phase": "refinement",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "artifact": {
    "type": "code|design|documentation",
    "content": "string",
    "language": "string",
    "context": "string"
  },
  "refinementGoals": ["string"],
  "metadata": {
    "projectId": "string",
    "userId": "string",
    "correlationId": "string"
  }
}
```

**RefinementResponse**: AI provides refined artifact

```json
{
  "type": "RefinementResponse",
  "phase": "refinement",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "refinedArtifact": {
    "type": "code|design|documentation",
    "content": "string",
    "language": "string",
    "changes": ["string"]
  },
  "confidence": 0.88,
  "metadata": {
    "processingTime": "milliseconds",
    "model": "string",
    "version": "string"
  }
}
```

### Validation Phase

**ValidationRequest**: AI validates artifacts against requirements

```json
{
  "type": "ValidationRequest",
  "phase": "validation",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "artifact": {
    "type": "code|design|documentation",
    "content": "string",
    "language": "string"
  },
  "requirements": {
    "description": "string",
    "acceptanceCriteria": ["string"]
  },
  "metadata": {
    "projectId": "string",
    "userId": "string",
    "correlationId": "string"
  }
}
```

**ValidationResponse**: AI provides validation results

```json
{
  "type": "ValidationResponse",
  "phase": "validation",
  "requestId": "uuid",
  "timestamp": "ISO8601",
  "validation": {
    "isValid": true,
    "issues": [
      {
        "severity": "error|warning|info",
        "message": "string",
        "location": "string"
      }
    ],
    "suggestions": ["string"]
  },
  "confidence": 0.92,
  "metadata": {
    "processingTime": "milliseconds",
    "model": "string",
    "version": "string"
  }
}
```

## Error Handling

### Protocol Errors

The protocol defines several error types:

- **ValidationError**: Schema validation failed
  - Cause: Malformed message structure
  - Recovery: Fix message format and retry

- **RoutingError**: No handler for phase
  - Cause: Unknown workflow phase
  - Recovery: Verify phase name and retry

- **TimeoutError**: Request exceeded timeout
  - Cause: AI processing took too long
  - Recovery: Trigger fallback mechanism

- **LoggingError**: Failed to log interaction
  - Cause: Disk full or permission denied
  - Recovery: Check disk space and permissions

- **DisagreementError**: Disagreement resolution failed
  - Cause: Unable to resolve conflict
  - Recovery: Escalate to developer

- **FallbackError**: Fallback mechanism failed
  - Cause: Static generation unavailable
  - Recovery: Manual intervention required

### Error Handling Example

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

## Configuration

### Timeout Configuration

Default timeout: 30 seconds

```rust
use workspace_tools::protocol::ProtocolConfig;
use std::time::Duration;

let config = ProtocolConfig {
    timeout_duration: Duration::from_secs(30),
    max_message_size: 1_048_576, // 1MB
    log_retention_days: 90,
    log_rotation_size_mb: 1024,
    enable_compression: true,
};
```

### Log Configuration

- **Log Retention**: 90 days by default
- **Log Rotation**: 1GB per file
- **Compression**: Optional gzip compression
- **Query Support**: Filter by request ID, phase, timestamp

## Metadata Fields

All messages include metadata:

- `project_id`: Project identifier for isolation
- `user_id`: User who initiated the request
- `correlation_id`: Trace ID for distributed tracing
- `processing_time`: Time spent processing (milliseconds)
- `model`: AI model name (e.g., "gpt-4")
- `version`: Protocol version for compatibility

## Confidence Scoring

Confidence scores range from 0.0 to 1.0:

- **0.0-0.5**: Low confidence, requires review
- **0.5-0.75**: Medium confidence, may need clarification
- **0.75-0.9**: High confidence, generally reliable
- **0.9-1.0**: Very high confidence, highly reliable

### Calculating Confidence from Factors

```rust
use workspace_tools::protocol::ConfidenceScore;

let mut confidence = ConfidenceScore::new(0.0, "Analysis confidence".to_string())
    .add_factor("requirement_clarity".to_string(), 0.4, 0.95)
    .add_factor("domain_knowledge".to_string(), 0.3, 0.90)
    .add_factor("context_completeness".to_string(), 0.3, 0.85);

confidence.calculate_from_factors();
println!("Confidence score: {}", confidence.score); // ~0.91
```

Confidence factors:

- **Requirement Clarity**: How clear are the requirements?
- **Domain Knowledge**: How well does AI understand the domain?
- **Context Completeness**: How complete is the context?
- **Historical Accuracy**: How accurate were previous responses?

## Disagreement Resolution

When AI and Automation disagree:

1. **Detection**: Compare AI recommendations with automation results
2. **Classification**: Determine severity (Critical, High, Medium, Low)
3. **Logging**: Record disagreement with full context
4. **Escalation**: Escalate critical disagreements to developer
5. **Resolution**: Wait for developer approval or override

## Interaction Logging

All interactions are logged with:

- **Timestamp**: ISO8601 format
- **Event Type**: request, response, error, timeout, fallback
- **Request ID**: Unique identifier for tracing
- **Message Type**: AnalysisRequest, ClarificationResponse, etc.
- **Phase**: analysis, clarification, refinement, validation
- **Content**: Full message content
- **Outcome**: success, error, timeout, fallback
- **Processing Time**: Time spent processing

### Querying Logs

```rust
use workspace_tools::protocol::InteractionFilter;

let filter = InteractionFilter {
    request_id: Some("req-123".to_string()),
    message_type: Some("AnalysisRequest".to_string()),
    phase: Some("analysis".to_string()),
    event_type: Some("response".to_string()),
    start_time: None,
    end_time: None,
};

// Query logs matching filter
// let interactions = logger.query_interactions(&filter)?;
```

## Timeout Handling

### Default Timeout: 30 seconds

When a request times out:

1. **Cancellation**: Request is cancelled immediately
2. **Logging**: Timeout event is logged
3. **Fallback**: Static generation fallback is triggered
4. **Notification**: Developer is notified of timeout

### Custom Timeout

```rust
use std::time::Duration;

let timeout = Duration::from_secs(60);
```

## Fallback Behavior

When AI is unavailable:

1. **Detection**: AI request fails or times out
2. **Fallback**: Switch to static generation
3. **Logging**: Log fallback event with reason
4. **Continuation**: System continues with generated artifacts
5. **Notification**: Developer is notified of fallback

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

## Examples

### Complete Request-Response Cycle

See `tests/protocol_e2e_tests.rs` for comprehensive examples including:

- Analysis request/response cycle
- Clarification request/response cycle
- Refinement request/response cycle
- Validation request/response cycle
- Error scenarios
- Confidence scoring

## Module Structure

- `types`: Core message types and data structures
- `error`: Error types and handling
- `schemas`: JSON schema definitions and validation
- `validator`: Message validation logic
- `handlers`: Phase-specific message handlers
- `router`: Message routing logic
- `timeout`: Timeout management
- `logger`: Interaction logging
- `disagreement`: Disagreement detection and resolution
- `confidence`: Confidence scoring
- `fallback`: Fallback mechanisms
- `coordinator`: Protocol orchestration
- `config`: Configuration management
- `metrics`: Performance metrics

## Related Documentation

- **Requirements**: See `.kiro/specs/automation-completion/milestones/m2-ai-integration/features/ai-automation-protocol/requirements.md`
- **Design**: See `.kiro/specs/automation-completion/milestones/m2-ai-integration/features/ai-automation-protocol/design.md`
- **Tests**: See `tests/protocol_e2e_tests.rs`
