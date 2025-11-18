# Loki Structured Logging and LogQL

## Overview

This guide covers structured logging with Loki, LogQL query patterns, ECS (Elastic Common Schema) format, and log correlation strategies.

## Structured Logging

### ECS Format

Elastic Common Schema provides a standard structure for logs:

```json
{
  "@timestamp": "2024-11-16T10:30:00.000Z",
  "log.level": "INFO",
  "message": "User login successful",
  "service.name": "auth-service",
  "service.version": "1.2.3",
  "trace.id": "0af7651916cd43dd8448eb211c80319c",
  "span.id": "b7ad6b7169203331",
  "user.id": "user-123",
  "tenant.id": "tenant-456",
  "event.action": "user.login",
  "event.outcome": "success",
  "http.request.method": "POST",
  "http.response.status_code": 200,
  "url.path": "/api/auth/login"
}
```

### Spring Boot Logback Configuration

`logback-spring.xml`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<configuration>
    <include resource="org/springframework/boot/logging/logback/defaults.xml"/>
    
    <appender name="CONSOLE" class="ch.qos.logback.core.ConsoleAppender">
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <!-- ECS format -->
            <fieldNames>
                <timestamp>@timestamp</timestamp>
                <message>message</message>
                <logger>log.logger</logger>
                <thread>process.thread.name</thread>
                <level>log.level</level>
                <levelValue>[ignore]</levelValue>
            </fieldNames>
            
            <!-- Include MDC fields -->
            <includeMdcKeyName>trace_id</includeMdcKeyName>
            <includeMdcKeyName>span_id</includeMdcKeyName>
            <includeMdcKeyName>tenant_id</includeMdcKeyName>
            <includeMdcKeyName>user_id</includeMdcKeyName>
            <includeMdcKeyName>correlation_id</includeMdcKeyName>
            
            <!-- Custom fields -->
            <customFields>
                {
                  "service.name":"${spring.application.name}",
                  "service.version":"${application.version:unknown}",
                  "service.environment":"${ENVIRONMENT:local}"
                }
            </customFields>
            
            <!-- Stack trace formatting -->
            <throwableConverter class="net.logstash.logback.stacktrace.ShortenedThrowableConverter">
                <maxDepthPerThrowable>30</maxDepthPerThrowable>
                <maxLength>2048</maxLength>
                <shortenedClassNameLength>20</shortenedClassNameLength>
                <exclude>^sun\.reflect\..*\.invoke</exclude>
                <exclude>^net\.sf\.cglib\.proxy\.MethodProxy\.invoke</exclude>
                <rootCauseFirst>true</rootCauseFirst>
            </throwableConverter>
        </encoder>
    </appender>
    
    <root level="INFO">
        <appender-ref ref="CONSOLE"/>
    </root>
</configuration>
```

### Kotlin Logging Example

```kotlin
import net.logstash.logback.argument.StructuredArguments.*
import org.slf4j.LoggerFactory
import org.slf4j.MDC

class UserService {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    fun processUser(userId: String, tenantId: String) {
        // Set MDC context
        MDC.put("tenant_id", tenantId)
        MDC.put("user_id", userId)
        
        try {
            logger.info(
                "Processing user",
                kv("event.action", "user.process"),
                kv("event.category", "user"),
                kv("user.id", userId),
                kv("tenant.id", tenantId)
            )
            
            // Process user
            val result = performProcessing(userId)
            
            logger.info(
                "User processed successfully",
                kv("event.action", "user.process"),
                kv("event.outcome", "success"),
                kv("user.id", userId),
                kv("processing.duration_ms", result.duration)
            )
            
        } catch (e: ValidationException) {
            logger.warn(
                "User validation failed",
                kv("event.action", "user.process"),
                kv("event.outcome", "failure"),
                kv("error.type", "validation"),
                kv("error.message", e.message),
                kv("user.id", userId)
            )
        } catch (e: Exception) {
            logger.error(
                "Failed to process user",
                kv("event.action", "user.process"),
                kv("event.outcome", "failure"),
                kv("error.type", e.javaClass.simpleName),
                kv("error.message", e.message),
                kv("user.id", userId),
                e
            )
        } finally {
            MDC.clear()
        }
    }
}
```

## LogQL Query Language

### Basic Log Queries

**Stream Selector**:

```logql
{service_name="auth-service"}
```

**Multiple Labels**:

```logql
{service_name="auth-service", log_level="ERROR"}
```

**Regex Matching**:

```logql
{service_name=~"auth-.*"}
{log_level=~"ERROR|WARN"}
{service_name!~"test-.*"}
```

### Line Filters

**Contains**:

```logql
{service_name="auth-service"} |= "login"
```

**Does Not Contain**:

```logql
{service_name="auth-service"} != "health check"
```

**Regex**:

```logql
{service_name="auth-service"} |~ "user-[0-9]+"
{service_name="auth-service"} !~ "test-.*"
```

**Case Insensitive**:

```logql
{service_name="auth-service"} |= `(?i)error`
```

### JSON Parsing

**Extract JSON Fields**:

```logql
{service_name="auth-service"} | json
```

**Filter by JSON Field**:

```logql
{service_name="auth-service"} 
  | json 
  | user_id="user-123"
```

**Extract Specific Fields**:

```logql
{service_name="auth-service"} 
  | json user_id, tenant_id, event_action
  | tenant_id="tenant-456"
```

### Label Extraction

**Extract as Label**:

```logql
{service_name="auth-service"} 
  | json 
  | label_format tenant_id="{{.tenant_id}}"
```

**Pattern Extraction**:

```logql
{service_name="auth-service"} 
  | pattern `<_> user_id=<user_id> tenant_id=<tenant_id>`
  | user_id="user-123"
```

### Aggregations

**Count Logs**:

```logql
count_over_time({service_name="auth-service"}[5m])
```

**Rate (logs per second)**:

```logql
rate({service_name="auth-service"}[5m])
```

**Sum by Label**:

```logql
sum by (tenant_id) (
  count_over_time({service_name="auth-service"}[5m])
)
```

**Top N**:

```logql
topk(10,
  sum by (user_id) (
    count_over_time({service_name="auth-service"}[1h])
  )
)
```

### Error Rate Queries

**Error Count**:

```logql
sum(
  count_over_time({service_name="auth-service", log_level="ERROR"}[5m])
)
```

**Error Rate**:

```logql
sum(rate({service_name="auth-service", log_level="ERROR"}[5m])) 
/ 
sum(rate({service_name="auth-service"}[5m]))
```

**Errors by Type**:

```logql
sum by (error_type) (
  count_over_time(
    {service_name="auth-service"} 
    | json 
    | log_level="ERROR" [5m]
  )
)
```

## Multi-Tenant Log Queries

### Filter by Tenant

```logql
{service_name="api-service"} 
  | json 
  | tenant_id="tenant-123"
```

### Tenant Request Rate

```logql
sum by (tenant_id) (
  rate({service_name="api-service"} | json [5m])
)
```

### Top Tenants by Log Volume

```logql
topk(10,
  sum by (tenant_id) (
    count_over_time({service_name="api-service"} | json [1h])
  )
)
```

### Tenant Error Rate

```logql
sum by (tenant_id) (
  rate({service_name="api-service"} | json | log_level="ERROR" [5m])
)
```

## Log Correlation

### Trace ID Correlation

**Find Logs for Trace**:

```logql
{service_name="api-service"} 
  | json 
  | trace_id="0af7651916cd43dd8448eb211c80319c"
```

**Logs with Traces (any trace ID)**:

```logql
{service_name="api-service"} 
  | json 
  | trace_id != ""
```

### Correlation ID Queries

**Find All Logs for Request**:

```logql
{service_name=~".*"} 
  | json 
  | correlation_id="abc-123-def-456"
```

**Cross-Service Request Flow**:

```logql
{service_name=~"api-service|payment-service|notification-service"} 
  | json 
  | correlation_id="abc-123-def-456"
```

### User Journey Tracking

**All Actions by User**:

```logql
{service_name=~".*"} 
  | json 
  | user_id="user-123"
  | line_format "{{.`@timestamp`}} [{{.service_name}}] {{.message}}"
```

**User Actions in Time Range**:

```logql
{service_name=~".*"} 
  | json 
  | user_id="user-123"
  | event_action =~ "user.*"
```

## Advanced Patterns

### Latency Analysis from Logs

```logql
quantile_over_time(0.95,
  {service_name="api-service"} 
    | json 
    | unwrap processing_duration_ms [5m]
) by (endpoint)
```

### Error Pattern Detection

```logql
{service_name="api-service"} 
  | json 
  | log_level="ERROR"
  | pattern `<_> error.type=<error_type> <_>`
  | line_format "{{.error_type}}"
```

### Request Success Rate

```logql
sum(
  count_over_time(
    {service_name="api-service"} 
    | json 
    | event_outcome="success" [5m]
  )
) 
/ 
sum(
  count_over_time({service_name="api-service"} | json [5m])
)
```

### Slow Query Detection

```logql
{service_name="api-service"} 
  | json 
  | unwrap processing_duration_ms 
  | processing_duration_ms > 1000
```

## Grafana Integration

### Logs Panel Configuration

```json
{
  "type": "logs",
  "title": "Application Logs",
  "targets": [
    {
      "expr": "{service_name=\"$service\"} | json | tenant_id=~\"$tenant_id\"",
      "refId": "A"
    }
  ],
  "options": {
    "showTime": true,
    "showLabels": true,
    "showCommonLabels": false,
    "wrapLogMessage": true,
    "prettifyLogMessage": true,
    "enableLogDetails": true,
    "dedupStrategy": "none",
    "sortOrder": "Descending"
  }
}
```

### Trace to Logs Correlation

Configure in Tempo datasource:

```yaml
jsonData:
  tracesToLogs:
    datasourceUid: loki
    tags: ['trace_id', 'span_id']
    mappedTags: [
      {key: 'service.name', value: 'service_name'}
    ]
    mapTagNamesEnabled: true
    spanStartTimeShift: '-1m'
    spanEndTimeShift: '1m'
    filterByTraceID: true
    filterBySpanID: false
```

### Logs to Traces Correlation

Configure in Loki datasource:

```yaml
jsonData:
  derivedFields:
    - datasourceUid: tempo
      matcherRegex: "trace_id=(\\w+)"
      name: "TraceID"
      url: "$${__value.raw}"
```

## Best Practices

### 1. Use Structured Logging

```kotlin
// ✅ Good: Structured
logger.info(
    "User login",
    kv("user.id", userId),
    kv("event.action", "user.login"),
    kv("event.outcome", "success")
)

// ❌ Bad: Unstructured
logger.info("User $userId logged in successfully")
```

### 2. Include Correlation IDs

```kotlin
MDC.put("trace_id", traceId)
MDC.put("correlation_id", correlationId)
MDC.put("tenant_id", tenantId)
```

### 3. Use Consistent Field Names

Follow ECS naming conventions:

- `user.id`, `user.name`, `user.email`
- `event.action`, `event.outcome`, `event.category`
- `error.type`, `error.message`, `error.stack_trace`
- `http.request.method`, `http.response.status_code`

### 4. Add Context to Errors

```kotlin
logger.error(
    "Payment processing failed",
    kv("event.action", "payment.process"),
    kv("event.outcome", "failure"),
    kv("error.type", e.javaClass.simpleName),
    kv("error.message", e.message),
    kv("payment.id", paymentId),
    kv("payment.amount", amount),
    kv("tenant.id", tenantId),
    e
)
```

### 5. Use Log Levels Appropriately

- **ERROR**: Failures requiring immediate attention
- **WARN**: Potential issues, degraded functionality
- **INFO**: Important business events
- **DEBUG**: Detailed diagnostic information
- **TRACE**: Very detailed diagnostic information

### 6. Avoid High Cardinality Labels

```logql
# ❌ Bad: High cardinality (unique per request)
{service_name="api", user_id="user-123"}

# ✅ Good: Low cardinality labels, high cardinality in JSON
{service_name="api"} | json | user_id="user-123"
```

## Performance Optimization

### 1. Use Label Filters First

```logql
# ✅ Fast: Label filter first
{service_name="api", log_level="ERROR"} | json

# ❌ Slow: Parse all logs first
{service_name="api"} | json | log_level="ERROR"
```

### 2. Limit Time Range

```logql
# Query last 1 hour instead of 24 hours
{service_name="api"}[1h]
```

### 3. Use Aggregations

```logql
# ✅ Fast: Aggregate first
sum by (tenant_id) (count_over_time({service_name="api"} | json [5m]))

# ❌ Slow: Return all logs
{service_name="api"} | json
```

## References

- [Loki LogQL Documentation](https://grafana.com/docs/loki/latest/query/)
- [LogQL Query Examples](https://grafana.com/docs/loki/latest/query/query_examples/)
- [Elastic Common Schema](https://www.elastic.co/guide/en/ecs/current/index.html)
- [Logstash Logback Encoder](https://github.com/logfellow/logstash-logback-encoder)
