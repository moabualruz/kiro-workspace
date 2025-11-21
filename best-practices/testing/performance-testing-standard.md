# Standard: Performance Testing

## Description

Performance Testing evaluates how a system performs under load. It measures response times, throughput, and resource utilization to identify bottlenecks and ensure the system meets performance requirements.

## Applicability

This standard applies to:

- Performance-critical systems
- High-traffic applications
- API endpoints
- Database queries
- Resource-intensive operations

## Requirements

1. **Test Under Load**
   - Simulate realistic load
   - Test peak traffic
   - Test sustained load
   - Test spike scenarios

2. **Measure Response Times**
   - Measure average response time
   - Measure p95 and p99 latency
   - Measure max response time
   - Track response time trends

3. **Identify Bottlenecks**
   - Profile CPU usage
   - Monitor memory usage
   - Track database queries
   - Identify slow operations

4. **Support Baseline Comparison**
   - Establish performance baseline
   - Compare against baseline
   - Track performance trends
   - Alert on regressions

## Implementation

### Step 1: Choose Load Testing Tool

- k6 (JavaScript)
- Locust (Python)
- JMeter (Java)
- Gatling (Scala)

### Step 2: Define Load Profiles

- Ramp-up load
- Sustained load
- Spike load
- Stress testing

### Step 3: Implement Scenarios

Create realistic user scenarios.

### Step 4: Analyze Results

Analyze performance metrics and identify bottlenecks.

## Examples

### k6 Load Test

```javascript
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  stages: [
    { duration: '30s', target: 20 },
    { duration: '1m30s', target: 100 },
    { duration: '20s', target: 0 },
  ],
};

export default function () {
  const response = http.get('http://localhost:3000/api/users');
  
  check(response, {
    'status is 200': (r) => r.status === 200,
    'response time < 200ms': (r) => r.timings.duration < 200,
  });

  sleep(1);
}
```

## Related Standards

- [Integration Testing](./integration-testing-standard.md)
- [Observability](../observability/README.md)

## Sources

- **Pattern**: Performance Testing
- **Extracted from**: 3 workspace documents
- **Industry Standard**: Essential for production systems
- **References**:
  - k6 Documentation
  - Performance Testing Guide by Microsoft

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
