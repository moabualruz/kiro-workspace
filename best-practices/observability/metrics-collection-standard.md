# Standard: Metrics Collection

## Description

Metrics Collection gathers quantitative data about system performance and behavior. Metrics enable monitoring, alerting, and capacity planning.

## Applicability

This standard applies to:

- All projects
- Performance monitoring
- Resource utilization
- Business metrics
- System health

## Requirements

1. **Collect Performance Metrics**
   - Request count
   - Response time
   - Error rate
   - Resource usage

2. **Use Meaningful Names**
   - Use descriptive metric names
   - Follow naming conventions
   - Support metric hierarchies
   - Document metric meanings

3. **Add Relevant Labels**
   - Add service name
   - Add endpoint/operation
   - Add status code
   - Add custom dimensions

4. **Support Aggregation**
   - Support time-series aggregation
   - Support dimensional aggregation
   - Support percentile calculation
   - Support rate calculation

## Implementation

### Step 1: Choose Metrics Framework

- Prometheus (Node.js, Go, Python)
- StatsD
- OpenTelemetry

### Step 2: Define Metrics

Create metrics for key operations.

### Step 3: Instrument Code

Add metric collection to code.

### Step 4: Configure Aggregation

Set up metric aggregation.

## Examples

### Metrics Collection

```typescript
import { Counter, Gauge, Histogram } from 'prom-client';

const httpRequestDuration = new Histogram({
  name: 'http_request_duration_seconds',
  help: 'Duration of HTTP requests in seconds',
  labelNames: ['method', 'route', 'status_code'],
  buckets: [0.1, 0.5, 1, 2, 5],
});

const activeConnections = new Gauge({
  name: 'active_connections',
  help: 'Number of active connections',
});

const requestsTotal = new Counter({
  name: 'http_requests_total',
  help: 'Total number of HTTP requests',
  labelNames: ['method', 'route', 'status_code'],
});

// Usage
app.use((req, res, next) => {
  const start = Date.now();
  
  res.on('finish', () => {
    const duration = (Date.now() - start) / 1000;
    httpRequestDuration
      .labels(req.method, req.route.path, res.statusCode)
      .observe(duration);
    
    requestsTotal
      .labels(req.method, req.route.path, res.statusCode)
      .inc();
  });
  
  next();
});
```

## Related Standards

- [Distributed Tracing](./distributed-tracing-standard.md)
- [Dashboarding](./dashboarding-standard.md)

## Sources

- **Pattern**: Metrics Collection
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for monitoring
- **References**:
  - Prometheus Documentation
  - OpenTelemetry Metrics

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
