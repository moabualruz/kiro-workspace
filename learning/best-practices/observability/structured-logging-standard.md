# Standard: Structured Logging

## Description

Structured Logging uses a consistent format (typically JSON) for log messages, making logs machine-readable and easier to search, filter, and analyze.

## Applicability

This standard applies to:

- All projects
- Application logging
- Infrastructure logging
- Security logging
- Audit logging

## Requirements

1. **Use JSON Logging Format**
   - Log as JSON objects
   - Include timestamp
   - Include log level
   - Include context information

2. **Include Correlation IDs**
   - Generate unique correlation IDs
   - Include in all logs
   - Propagate across services
   - Support request tracing

3. **Avoid Sensitive Data**
   - Never log passwords
   - Never log API keys
   - Never log personal information
   - Redact sensitive fields

4. **Support Log Levels**
   - DEBUG: Detailed information
   - INFO: General information
   - WARN: Warning messages
   - ERROR: Error messages

## Implementation

### Step 1: Choose Logging Framework

- Winston (Node.js)
- Pino (Node.js)
- Python logging
- Rust tracing

### Step 2: Configure JSON Output

Set up JSON formatting.

### Step 3: Add Correlation IDs

Include correlation IDs in logs.

### Step 4: Redact Sensitive Data

Remove sensitive information.

## Examples

### Structured Logging

```typescript
import winston from 'winston';

const logger = winston.createLogger({
  format: winston.format.json(),
  transports: [
    new winston.transports.Console(),
  ],
});

// Log with context
logger.info('User created', {
  userId: user.id,
  email: user.email,
  correlationId: req.correlationId,
});

// Log errors
logger.error('Failed to create user', {
  error: error.message,
  stack: error.stack,
  correlationId: req.correlationId,
});
```

## Related Standards

- [Distributed Tracing](./distributed-tracing-standard.md)
- [Log Aggregation](./log-aggregation-standard.md)

## Sources

- **Pattern**: Structured Logging
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for observability
- **References**:
  - Structured Logging Best Practices
  - JSON Logging Standard

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
