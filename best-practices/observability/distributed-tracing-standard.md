# Standard: Distributed Tracing

## Description

Distributed Tracing tracks requests across multiple services in a distributed system. It enables understanding of request flow and identifying performance bottlenecks.

## Applicability

This standard applies to:

- Distributed systems
- Microservices
- Multi-service requests
- Performance analysis
- Debugging

## Requirements

1. **Trace Requests Across Services**
   - Generate trace IDs
   - Propagate trace context
   - Track span hierarchy
   - Support distributed context

2. **Include Business Context**
   - Add user ID
   - Add request ID
   - Add operation name
   - Add custom attributes

3. **Support Sampling**
   - Sample high-volume traces
   - Sample errors always
   - Support dynamic sampling
   - Configure sampling rates

4. **Handle Trace Propagation**
   - Use W3C Trace Context
   - Support baggage propagation
   - Handle cross-service calls
   - Support async operations

## Implementation

### Step 1: Choose Tracing Framework

- OpenTelemetry
- Jaeger
- Zipkin

### Step 2: Instrument Code

Add tracing to code.

### Step 3: Configure Sampling

Set up sampling strategy.

### Step 4: Export Traces

Send traces to backend.

## Examples

### Distributed Tracing

```typescript
import { trace, context } from '@opentelemetry/api';

const tracer = trace.getTracer('my-service');

async function handleRequest(req, res) {
  const span = tracer.startSpan('handleRequest');
  
  return context.with(
    trace.setSpan(context.active(), span),
    async () => {
      try {
        span.setAttributes({
          'http.method': req.method,
          'http.url': req.url,
          'user.id': req.user?.id,
        });
        
        const result = await processRequest(req);
        span.setStatus({ code: SpanStatusCode.OK });
        return result;
      } catch (error) {
        span.recordException(error);
        span.setStatus({ code: SpanStatusCode.ERROR });
        throw error;
      } finally {
        span.end();
      }
    }
  );
}
```

## Related Standards

- [Structured Logging](./structured-logging-standard.md)
- [Metrics Collection](./metrics-collection-standard.md)

## Sources

- **Pattern**: Distributed Tracing
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for microservices
- **References**:
  - OpenTelemetry Documentation
  - Jaeger Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
