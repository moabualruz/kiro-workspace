# M2-1: AI-Automation Protocol — Design Document

## Overview

The AI-Automation Protocol is a structured communication framework enabling reliable collaboration between AI and Automation components. It provides phase-specific message types, confidence scoring, disagreement resolution, and comprehensive logging to ensure transparent, auditable AI-Automation interactions.

**Design Principles**:

- **Structured Communication**: JSON schema-validated messages for reliability
- **Phase Awareness**: Message types tailored to workflow phases
- **Transparency**: Confidence scoring and comprehensive logging
- **Resilience**: Timeout handling and fallback mechanisms
- **Auditability**: Complete interaction history with timestamps

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Automation Workflow                       │
│  (Analysis → Clarification → Generation → Validation)       │
└────────────────────┬────────────────────────────────────────┘
                     │
                     ▼
        ┌────────────────────────────┐
        │  AI-Automation Protocol    │
        │  ┌──────────────────────┐  │
        │  │ Message Validator    │  │
        │  │ (Schema Validation)  │  │
        │  └──────────────────────┘  │
        │  ┌──────────────────────┐  │
        │  │ Message Router       │  │
        │  │ (Phase-Specific)     │  │
        │  └──────────────────────┘  │
        │  ┌──────────────────────┐  │
        │  │ Timeout Manager      │  │
        │  │ (30s default)        │  │
        │  └──────────────────────┘  │
        │  ┌──────────────────────┐  │
        │  │ Interaction Logger   │  │
        │  │ (Audit Trail)        │  │
        │  └──────────────────────┘  │
        └────────────────────────────┘
                     │
        ┌────────────┴────────────┐
        ▼                         ▼
    ┌─────────┐            ┌──────────┐
    │    AI   │            │Automation│
    │Component│            │Component │
    └─────────┘            └──────────┘
```

### Component Responsibilities

**Message Validator**:

- Validates incoming messages against JSON schema
- Rejects malformed messages before processing
- Provides detailed validation error messages
- Maintains schema registry for all message types

**Message Router**:

- Routes messages to appropriate handlers based on phase
- Manages phase-specific message types
- Handles message sequencing and ordering
- Supports message queuing for out-of-order arrivals

**Timeout Manager**:

- Enforces timeout limits (default 30 seconds)
- Cancels long-running requests
- Logs timeout events with context
- Triggers fallback mechanisms on timeout

**Interaction Logger**:

- Records all AI-Automation interactions
- Captures timestamps, message content, outcomes
- Maintains audit trail for compliance
- Supports log querying and analysis

## Components and Interfaces

### Message Types

#### 1. AnalysisRequest/Response

**Purpose**: AI analyzes requirements and provides initial insights

**AnalysisRequest**:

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

**AnalysisResponse**:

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

#### 2. ClarificationRequest/Response

**Purpose**: AI clarifies ambiguous requirements

**ClarificationRequest**:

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

**ClarificationResponse**:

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

#### 3. RefinementRequest/Response

**Purpose**: AI refines generated code or artifacts

**RefinementRequest**:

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

**RefinementResponse**:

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

#### 4. ValidationRequest/Response

**Purpose**: AI validates generated artifacts against requirements

**ValidationRequest**:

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

**ValidationResponse**:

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

### Message Validator Interface

```rust
pub trait MessageValidator {
    fn validate(&self, message: &Message) -> Result<(), ValidationError>;
    fn validate_schema(&self, message: &Message, schema: &JsonSchema) -> Result<(), SchemaError>;
    fn register_schema(&mut self, message_type: &str, schema: JsonSchema);
    fn get_schema(&self, message_type: &str) -> Option<&JsonSchema>;
}

pub struct JsonSchemaValidator {
    schemas: HashMap<String, JsonSchema>,
}

impl MessageValidator for JsonSchemaValidator {
    fn validate(&self, message: &Message) -> Result<(), ValidationError> {
        let schema = self.get_schema(&message.message_type)
            .ok_or(ValidationError::UnknownMessageType)?;
        self.validate_schema(message, schema)
    }
    
    fn validate_schema(&self, message: &Message, schema: &JsonSchema) -> Result<(), SchemaError> {
        // Validate message against schema
        // Return detailed error messages for validation failures
    }
    
    fn register_schema(&mut self, message_type: &str, schema: JsonSchema) {
        self.schemas.insert(message_type.to_string(), schema);
    }
    
    fn get_schema(&self, message_type: &str) -> Option<&JsonSchema> {
        self.schemas.get(message_type)
    }
}
```

### Message Router Interface

```rust
pub trait MessageRouter {
    fn route(&self, message: &Message) -> Result<MessageHandler, RoutingError>;
    fn register_handler(&mut self, phase: &str, handler: Box<dyn MessageHandler>);
    fn get_handler(&self, phase: &str) -> Option<&dyn MessageHandler>;
}

pub trait MessageHandler {
    fn handle(&self, message: &Message) -> Result<Message, HandlerError>;
    fn supports_phase(&self, phase: &str) -> bool;
}

pub struct PhaseAwareRouter {
    handlers: HashMap<String, Box<dyn MessageHandler>>,
}

impl MessageRouter for PhaseAwareRouter {
    fn route(&self, message: &Message) -> Result<MessageHandler, RoutingError> {
        let handler = self.get_handler(&message.phase)
            .ok_or(RoutingError::NoHandlerForPhase)?;
        Ok(handler)
    }
    
    fn register_handler(&mut self, phase: &str, handler: Box<dyn MessageHandler>) {
        self.handlers.insert(phase.to_string(), handler);
    }
    
    fn get_handler(&self, phase: &str) -> Option<&dyn MessageHandler> {
        self.handlers.get(phase).map(|h| h.as_ref())
    }
}
```

### Timeout Manager Interface

```rust
pub trait TimeoutManager {
    fn start_timeout(&self, request_id: &str, duration: Duration) -> TimeoutHandle;
    fn cancel_timeout(&self, handle: TimeoutHandle);
    fn is_timed_out(&self, request_id: &str) -> bool;
}

pub struct DefaultTimeoutManager {
    timeout_duration: Duration,
    active_timeouts: Arc<Mutex<HashMap<String, TimeoutHandle>>>,
}

impl TimeoutManager for DefaultTimeoutManager {
    fn start_timeout(&self, request_id: &str, duration: Duration) -> TimeoutHandle {
        // Start timeout for request
        // Log timeout event if triggered
        // Trigger fallback on timeout
    }
    
    fn cancel_timeout(&self, handle: TimeoutHandle) {
        // Cancel active timeout
    }
    
    fn is_timed_out(&self, request_id: &str) -> bool {
        // Check if request has timed out
    }
}
```

### Interaction Logger Interface

```rust
pub trait InteractionLogger {
    fn log_request(&self, message: &Message) -> Result<(), LogError>;
    fn log_response(&self, message: &Message) -> Result<(), LogError>;
    fn log_error(&self, request_id: &str, error: &str) -> Result<(), LogError>;
    fn log_timeout(&self, request_id: &str) -> Result<(), LogError>;
    fn log_fallback(&self, request_id: &str, reason: &str) -> Result<(), LogError>;
    fn query_interactions(&self, filter: &InteractionFilter) -> Result<Vec<Interaction>, QueryError>;
}

pub struct AuditTrailLogger {
    log_file: Arc<Mutex<File>>,
    buffer: Arc<Mutex<Vec<LogEntry>>>,
}

impl InteractionLogger for AuditTrailLogger {
    fn log_request(&self, message: &Message) -> Result<(), LogError> {
        let entry = LogEntry {
            timestamp: Utc::now(),
            event_type: "request",
            request_id: message.request_id.clone(),
            message_type: message.message_type.clone(),
            content: serde_json::to_string(message)?,
        };
        self.write_log_entry(&entry)?;
        Ok(())
    }
    
    fn log_response(&self, message: &Message) -> Result<(), LogError> {
        // Similar to log_request but with event_type: "response"
    }
    
    fn log_error(&self, request_id: &str, error: &str) -> Result<(), LogError> {
        // Log error event with request context
    }
    
    fn log_timeout(&self, request_id: &str) -> Result<(), LogError> {
        // Log timeout event
    }
    
    fn log_fallback(&self, request_id: &str, reason: &str) -> Result<(), LogError> {
        // Log fallback event with reason
    }
    
    fn query_interactions(&self, filter: &InteractionFilter) -> Result<Vec<Interaction>, QueryError> {
        // Query log entries matching filter criteria
    }
}
```

## Data Models

### Message Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub message_type: String,           // "AnalysisRequest", "AnalysisResponse", etc.
    pub phase: String,                  // "analysis", "clarification", "refinement", "validation"
    pub request_id: String,             // UUID for request tracking
    pub timestamp: DateTime<Utc>,       // ISO8601 timestamp
    pub content: serde_json::Value,     // Phase-specific content
    pub metadata: MessageMetadata,      // Common metadata
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub project_id: String,
    pub user_id: String,
    pub correlation_id: String,
    pub processing_time: Option<u64>,   // milliseconds
    pub model: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceScore {
    pub score: f64,                     // 0.0 to 1.0
    pub reasoning: String,              // Why this confidence level
    pub factors: Vec<ConfidenceFactor>, // Contributing factors
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceFactor {
    pub name: String,
    pub weight: f64,
    pub value: f64,
}
```

### Disagreement Model

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DisagreementSeverity {
    Critical,   // Blocks execution
    High,       // Requires review
    Medium,     // Should review
    Low,        // Informational
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResolutionStatus {
    Pending,
    Approved,
    Rejected,
    Escalated,
}
```

### Interaction Log Entry

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: String,             // "request", "response", "error", "timeout", "fallback"
    pub request_id: String,
    pub message_type: String,
    pub phase: String,
    pub content: String,                // Full message content
    pub outcome: String,                // "success", "error", "timeout", "fallback"
    pub error_message: Option<String>,
    pub processing_time: Option<u64>,   // milliseconds
}

#[derive(Debug, Clone)]
pub struct InteractionFilter {
    pub request_id: Option<String>,
    pub message_type: Option<String>,
    pub phase: Option<String>,
    pub event_type: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}
```

## Error Handling

### Error Types

```rust
#[derive(Debug)]
pub enum ProtocolError {
    ValidationError(String),            // Schema validation failed
    RoutingError(String),               // No handler for phase
    TimeoutError(String),               // Request timed out
    LoggingError(String),               // Failed to log interaction
    DisagreementError(String),          // Disagreement resolution failed
    FallbackError(String),              // Fallback mechanism failed
}

impl Display for ProtocolError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            ProtocolError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            ProtocolError::RoutingError(msg) => write!(f, "Routing error: {}", msg),
            ProtocolError::TimeoutError(msg) => write!(f, "Timeout error: {}", msg),
            ProtocolError::LoggingError(msg) => write!(f, "Logging error: {}", msg),
            ProtocolError::DisagreementError(msg) => write!(f, "Disagreement error: {}", msg),
            ProtocolError::FallbackError(msg) => write!(f, "Fallback error: {}", msg),
        }
    }
}
```

### Error Handling Strategy

1. **Validation Errors**: Return detailed error messages, reject message
2. **Routing Errors**: Log error, escalate to developer
3. **Timeout Errors**: Cancel request, trigger fallback, log timeout
4. **Logging Errors**: Log to stderr, continue processing
5. **Disagreement Errors**: Escalate to developer, wait for approval
6. **Fallback Errors**: Log error, continue with static generation

## Testing Strategy

### Unit Tests

**Message Validator Tests**:

- Valid message passes validation
- Invalid message fails validation
- Schema validation errors are detailed
- Unknown message types are rejected

**Message Router Tests**:

- Messages route to correct handler
- Unknown phases are rejected
- Handlers are called with correct messages

**Timeout Manager Tests**:

- Timeouts trigger after duration
- Timeouts can be cancelled
- Timeout events are logged

**Interaction Logger Tests**:

- Requests are logged
- Responses are logged
- Errors are logged
- Queries return correct entries

### Integration Tests

**End-to-End Protocol Tests**:

- Complete request-response cycle
- Timeout handling with fallback
- Disagreement resolution workflow
- Interaction logging and querying

**Phase-Specific Tests**:

- Analysis phase workflow
- Clarification phase workflow
- Refinement phase workflow
- Validation phase workflow

### Test Coverage Goals

- Message validation: 95%+
- Message routing: 90%+
- Timeout handling: 90%+
- Interaction logging: 85%+
- Error handling: 90%+

## Performance Considerations

### Latency Targets

- Message validation: < 10ms
- Message routing: < 5ms
- Timeout check: < 1ms
- Log write: < 50ms (async)

### Throughput Targets

- 1000+ messages/second
- 100+ concurrent requests
- Log queries: < 1 second for 1M entries

### Resource Constraints

- Memory: < 100MB for protocol components
- Disk: Log rotation at 1GB
- CPU: < 5% for protocol overhead

## Security Considerations

### Message Security

- Validate all incoming messages
- Sanitize message content
- Prevent injection attacks
- Encrypt sensitive data in logs

### Access Control

- Verify user authorization
- Enforce project isolation
- Audit all interactions
- Log access attempts

### Compliance

- HIPAA audit trail requirements
- GDPR data retention policies
- SOC 2 compliance logging
- PCI DSS security requirements

## Deployment Considerations

### Configuration

```toml
[ai_automation_protocol]
timeout_duration_seconds = 30
max_message_size_bytes = 1048576
log_retention_days = 90
log_rotation_size_mb = 1024
enable_compression = true
```

### Monitoring

- Message throughput metrics
- Timeout rate monitoring
- Error rate tracking
- Log query performance

### Rollback Strategy

- Version message schemas
- Support multiple schema versions
- Gradual rollout of changes
- Fallback to previous version

## Future Enhancements

### Phase 2: Advanced Features

1. **Message Compression**: Reduce message size for large payloads
2. **Message Encryption**: Encrypt sensitive data in transit
3. **Message Batching**: Batch multiple messages for efficiency
4. **Caching**: Cache responses for identical requests
5. **Rate Limiting**: Prevent abuse and resource exhaustion

### Phase 3: Enterprise Features

1. **Multi-Tenant Support**: Isolate messages by tenant
2. **Message Signing**: Cryptographic message verification
3. **Audit Compliance**: Enhanced compliance reporting
4. **Message Replay**: Replay messages for debugging
5. **Analytics**: Message pattern analysis and insights

---

**Last Updated**: November 18, 2025
**Status**: Design Complete
**Next Phase**: Implementation Planning
