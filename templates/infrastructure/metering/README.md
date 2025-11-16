# Usage Metering Templates

This directory contains reusable usage metering templates for tracking and billing.

## Overview

These templates follow usage metering best practices including:

- **Metric Types**: API calls, storage, events, compute
- **Aggregation**: Hourly, daily, monthly aggregation
- **Cost Allocation**: Cost breakdown by category
- **Quota Enforcement**: Rate limiting and quota checks
- **Anomaly Detection**: Unusual usage pattern detection
- **Metrics Export**: Prometheus metrics for monitoring

## Templates

- `usage-metering-annotation.kt` - Usage metering annotation
- `usage-metering-service.kt` - Usage metering service
- `usage-metering-interceptor.kt` - HTTP interceptor for automatic metering

## Metric Types

### API Calls

Track API endpoint usage:

```kotlin
@RecordUsage(MetricType.API_CALLS)
@GetMapping("/users")
fun listUsers(): ResponseEntity<List<UserResponse>> { }
```

### Storage

Track storage usage:

```kotlin
@RecordUsage(MetricType.STORAGE, unit = "bytes")
fun uploadFile(file: MultipartFile): ResponseEntity<FileResponse> { }
```

### Events

Track event processing:

```kotlin
@RecordUsage(MetricType.EVENTS)
fun publishEvent(event: DomainEvent) { }
```

### Compute

Track compute usage:

```kotlin
@RecordUsage(MetricType.COMPUTE, unit = "milliseconds")
fun processReport(reportId: String): ResponseEntity<Report> { }
```

## Usage

### Annotation-Based

```kotlin
@Service
class UserService {
  @RecordUsage(MetricType.API_CALLS)
  fun getUser(id: String): User {
    // Usage automatically recorded
  }

  @RecordUsage(MetricType.API_CALLS, weight = 2)
  fun listUsers(): List<User> {
    // Counts as 2 API calls
  }
}
```

### Programmatic

```kotlin
@Service
class ReportService(
  private val usageMeteringService: UsageMeteringService
) {
  fun generateReport(reportId: String): Report {
    val startTime = System.currentTimeMillis()

    val report = // generate report

    val duration = System.currentTimeMillis() - startTime
    usageMeteringService.recordUsage(
      MetricType.COMPUTE,
      duration,
      "milliseconds"
    )

    return report
  }
}
```

## Aggregation

### Hourly Aggregation

```kotlin
usageMeteringService.aggregateHourly()
// Aggregates all usage from past hour
// Stores in aggregated_usage table
```

### Daily Aggregation

```kotlin
usageMeteringService.aggregateDaily()
// Aggregates all usage from past day
// Stores in daily_usage table
```

### Monthly Aggregation

```kotlin
usageMeteringService.aggregateMonthly()
// Aggregates all usage from past month
// Stores in monthly_usage table
```

## Cost Allocation

### By Category

```kotlin
val costs = usageMeteringService.getCostBreakdown(tenantId, month)
// Returns: {
//   api_calls: 50.00,
//   storage: 100.00,
//   events: 25.00,
//   compute: 75.00,
//   total: 250.00
// }
```

### By Service

```kotlin
val costs = usageMeteringService.getCostByService(tenantId, month)
// Returns: {
//   user_service: 50.00,
//   order_service: 100.00,
//   analytics_service: 100.00
// }
```

## Quota Enforcement

### Check Quota

```kotlin
@RecordUsage(MetricType.API_CALLS)
@CheckQuota(MetricType.API_CALLS, limit = 10000)
@GetMapping("/users")
fun listUsers(): ResponseEntity<List<UserResponse>> { }
```

### Rate Limiting

```kotlin
@RateLimit(requestsPerMinute = 100)
@PostMapping("/users")
fun createUser(@RequestBody request: CreateUserRequest): ResponseEntity<UserResponse> { }
```

## Anomaly Detection

### Detect Unusual Usage

```kotlin
val anomalies = usageMeteringService.detectAnomalies(tenantId)
// Returns: [
//   {
//     metric: "api_calls",
//     expected: 1000,
//     actual: 5000,
//     deviation: 400%
//   }
// ]
```

## Best Practices

### 1. Granular Metrics

Track at appropriate granularity:

```kotlin
// ✅ Good: Specific metric types
@RecordUsage(MetricType.API_CALLS)
@RecordUsage(MetricType.STORAGE)

// ❌ Avoid: Too generic
@RecordUsage(MetricType.GENERAL)
```

### 2. Weight Appropriately

Assign weights based on resource usage:

```kotlin
// Simple query: weight 1
@RecordUsage(MetricType.API_CALLS, weight = 1)
fun getUser(id: String): User { }

// Complex query: weight 5
@RecordUsage(MetricType.API_CALLS, weight = 5)
fun listUsersWithFilters(filters: Map<String, String>): List<User> { }
```

### 3. Monitor Costs

Track costs in real-time:

```kotlin
val currentCost = usageMeteringService.getCurrentMonthCost(tenantId)
if (currentCost > tenantPlan.costLimit) {
  // Alert or throttle
}
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Usage metering service
- Annotation processing
- Aggregation jobs
- Cost allocation
- Quota enforcement

## References

- [Usage-Based Billing](https://www.chargebee.com/blog/usage-based-billing/)
- [Metering Best Practices](https://www.stripe.com/docs/billing/subscriptions/metered-billing)
- [Cost Allocation](https://aws.amazon.com/blogs/aws-cost-management/cost-allocation-best-practices/)
