# Workflow Monitoring

## Introduction

Effective workflow monitoring enables proactive issue detection, performance optimization, and SLA compliance. This document covers metrics collection, SLA tracking, bottleneck detection, and observability patterns.

## Key Metrics

### Process-Level Metrics

```kotlin
data class ProcessMetrics(
    val processDefinitionKey: String,
    val version: WorkflowVersion,
    val totalInstances: Long,
    val activeInstances: Long,
    val completedInstances: Long,
    val failedInstances: Long,
    val averageDuration: Duration,
    val p50Duration: Duration,
    val p95Duration: Duration,
    val p99Duration: Duration
)

class MetricsCollector(
    private val meterRegistry: MeterRegistry
) {
    fun recordProcessStart(processDefinitionKey: String) {
        meterRegistry.counter(
            "workflow.process.started",
            "process", processDefinitionKey
        ).increment()
    }
    
    fun recordProcessCompletion(processDefinitionKey: String, duration: Duration) {
        meterRegistry.counter(
            "workflow.process.completed",
            "process", processDefinitionKey
        ).increment()
        
        meterRegistry.timer(
            "workflow.process.duration",
            "process", processDefinitionKey
        ).record(duration)
    }
    
    fun recordProcessFailure(processDefinitionKey: String, errorCode: String) {
        meterRegistry.counter(
            "workflow.process.failed",
            "process", processDefinitionKey,
            "error_code", errorCode
        ).increment()
    }
}
```

### Node-Level Metrics

```kotlin
class NodeMetricsCollector(
    private val meterRegistry: MeterRegistry
) {
    fun recordNodeExecution(
        processDefinitionKey: String,
        nodeId: String,
        duration: Duration,
        success: Boolean
    ) {
        meterRegistry.timer(
            "workflow.node.duration",
            "process", processDefinitionKey,
            "node", nodeId,
            "success", success.toString()
        ).record(duration)
        
        if (!success) {
            meterRegistry.counter(
                "workflow.node.failures",
                "process", processDefinitionKey,
                "node", nodeId
            ).increment()
        }
    }
    
    fun recordNodeWaitTime(
        processDefinitionKey: String,
        nodeId: String,
        waitTime: Duration
    ) {
        meterRegistry.timer(
            "workflow.node.wait_time",
            "process", processDefinitionKey,
            "node", nodeId
        ).record(waitTime)
    }
}
```

### Task Metrics

```kotlin
class TaskMetricsCollector(
    private val meterRegistry: MeterRegistry
) {
    fun recordTaskCreated(taskType: String) {
        meterRegistry.counter(
            "workflow.task.created",
            "type", taskType
        ).increment()
    }
    
    fun recordTaskClaimed(taskType: String, claimTime: Duration) {
        meterRegistry.timer(
            "workflow.task.claim_time",
            "type", taskType
        ).record(claimTime)
    }
    
    fun recordTaskCompleted(taskType: String, completionTime: Duration) {
        meterRegistry.timer(
            "workflow.task.completion_time",
            "type", taskType
        ).record(completionTime)
    }
    
    fun recordTaskEscalated(taskType: String) {
        meterRegistry.counter(
            "workflow.task.escalated",
            "type", taskType
        ).increment()
    }
}
```

## SLA Tracking

### SLA Definition

```kotlin
data class SLA(
    val id: String,
    val name: String,
    val processDefinitionKey: String,
    val nodeId: String?,  // null for process-level SLA
    val targetDuration: Duration,
    val warningThreshold: Double = 0.8,  // 80% of target
    val criticalThreshold: Double = 1.0   // 100% of target
)

class SLATracker(
    private val slaRepository: SLARepository,
    private val metricsCollector: MetricsCollector,
    private val alertService: AlertService
) {
    fun trackProcessSLA(processInstanceId: String) {
        val instance = stateStore.getProcessInstance(processInstanceId)
        val sla = slaRepository.findByProcessDefinitionKey(instance.processDefinitionKey)
            ?: return
        
        val elapsed = Duration.between(instance.startedAt, Instant.now())
        val percentageUsed = elapsed.toMillis().toDouble() / sla.targetDuration.toMillis()
        
        when {
            percentageUsed >= sla.criticalThreshold -> {
                alertService.sendAlert(
                    severity = AlertSeverity.CRITICAL,
                    message = "Process $processInstanceId exceeded SLA",
                    details = mapOf(
                        "elapsed" to elapsed.toString(),
                        "target" to sla.targetDuration.toString()
                    )
                )
            }
            percentageUsed >= sla.warningThreshold -> {
                alertService.sendAlert(
                    severity = AlertSeverity.WARNING,
                    message = "Process $processInstanceId approaching SLA",
                    details = mapOf(
                        "elapsed" to elapsed.toString(),
                        "target" to sla.targetDuration.toString(),
                        "remaining" to (sla.targetDuration - elapsed).toString()
                    )
                )
            }
        }
        
        metricsCollector.recordSLACompliance(
            processDefinitionKey = instance.processDefinitionKey,
            compliant = percentageUsed < sla.criticalThreshold
        )
    }
}
```

### SLA Monitoring Dashboard

```kotlin
data class SLADashboard(
    val processDefinitionKey: String,
    val totalInstances: Long,
    val withinSLA: Long,
    val approachingSLA: Long,
    val exceededSLA: Long,
    val complianceRate: Double,
    val averageCompletionTime: Duration,
    val targetDuration: Duration
)

class SLADashboardService {
    fun getDashboard(processDefinitionKey: String, period: Duration): SLADashboard {
        val since = Instant.now().minus(period)
        val instances = stateStore.getCompletedInstancesSince(processDefinitionKey, since)
        val sla = slaRepository.findByProcessDefinitionKey(processDefinitionKey)
            ?: throw SLANotFoundException(processDefinitionKey)
        
        val withinSLA = instances.count { it.duration < sla.targetDuration }
        val approachingSLA = instances.count {
            it.duration >= sla.targetDuration * sla.warningThreshold &&
            it.duration < sla.targetDuration
        }
        val exceededSLA = instances.count { it.duration >= sla.targetDuration }
        
        return SLADashboard(
            processDefinitionKey = processDefinitionKey,
            totalInstances = instances.size.toLong(),
            withinSLA = withinSLA.toLong(),
            approachingSLA = approachingSLA.toLong(),
            exceededSLA = exceededSLA.toLong(),
            complianceRate = withinSLA.toDouble() / instances.size,
            averageCompletionTime = instances.map { it.duration }.average(),
            targetDuration = sla.targetDuration
        )
    }
}
```

## Bottleneck Detection

### Statistical Analysis

```kotlin
class BottleneckDetector {
    fun detectBottlenecks(
        processDefinitionKey: String,
        period: Duration
    ): List<Bottleneck> {
        val since = Instant.now().minus(period)
        val instances = stateStore.getCompletedInstancesSince(processDefinitionKey, since)
        
        // Analyze node execution times
        val nodeStats = instances
            .flatMap { it.historyEvents }
            .filter { it.eventType == "NODE_EXECUTED" }
            .groupBy { it.nodeId }
            .mapValues { (_, events) ->
                val durations = events.map { it.duration }
                NodeStatistics(
                    nodeId = events.first().nodeId,
                    executionCount = events.size.toLong(),
                    averageDuration = durations.average(),
                    p95Duration = durations.percentile(0.95),
                    maxDuration = durations.maxOrNull() ?: Duration.ZERO
                )
            }
        
        // Identify bottlenecks (nodes with high average duration or high variance)
        return nodeStats.values
            .filter { it.averageDuration > Duration.ofSeconds(30) }
            .sortedByDescending { it.averageDuration }
            .map { stats ->
                Bottleneck(
                    nodeId = stats.nodeId,
                    averageDuration = stats.averageDuration,
                    p95Duration = stats.p95Duration,
                    impact = calculateImpact(stats),
                    recommendation = generateRecommendation(stats)
                )
            }
    }
    
    private fun calculateImpact(stats: NodeStatistics): BottleneckImpact {
        val totalTime = stats.averageDuration * stats.executionCount
        return when {
            totalTime > Duration.ofHours(100) -> BottleneckImpact.HIGH
            totalTime > Duration.ofHours(10) -> BottleneckImpact.MEDIUM
            else -> BottleneckImpact.LOW
        }
    }
    
    private fun generateRecommendation(stats: NodeStatistics): String {
        return when {
            stats.averageDuration > Duration.ofMinutes(5) ->
                "Consider optimizing or parallelizing this node"
            stats.p95Duration > stats.averageDuration * 2 ->
                "High variance detected, investigate outliers"
            else ->
                "Monitor for performance degradation"
        }
    }
}
```

### Real-Time Monitoring

```kotlin
class RealTimeMonitor(
    private val stateStore: StateStore,
    private val alertService: AlertService
) {
    @Scheduled(fixedDelay = 60000)  // Every minute
    fun checkActiveInstances() {
        val longRunningInstances = stateStore.getActiveInstances()
            .filter { instance ->
                val elapsed = Duration.between(instance.startedAt, Instant.now())
                val expectedDuration = getExpectedDuration(instance.processDefinitionKey)
                elapsed > expectedDuration * 2
            }
        
        longRunningInstances.forEach { instance ->
            alertService.sendAlert(
                severity = AlertSeverity.WARNING,
                message = "Long-running process detected",
                details = mapOf(
                    "processInstanceId" to instance.id,
                    "processDefinitionKey" to instance.processDefinitionKey,
                    "elapsed" to Duration.between(instance.startedAt, Instant.now()).toString()
                )
            )
        }
    }
    
    @Scheduled(fixedDelay = 300000)  // Every 5 minutes
    fun checkStuckInstances() {
        val stuckInstances = stateStore.getActiveInstances()
            .filter { instance ->
                val lastActivity = stateStore.getLastActivityTime(instance.id)
                val idleTime = Duration.between(lastActivity, Instant.now())
                idleTime > Duration.ofHours(24)
            }
        
        stuckInstances.forEach { instance ->
            alertService.sendAlert(
                severity = AlertSeverity.CRITICAL,
                message = "Stuck process detected",
                details = mapOf(
                    "processInstanceId" to instance.id,
                    "lastActivity" to stateStore.getLastActivityTime(instance.id).toString()
                )
            )
        }
    }
}
```

## Observability Integration

### OpenTelemetry Instrumentation

```kotlin
class TracedExecutionService(
    private val tracer: Tracer,
    private val executionService: ExecutionService
) {
    fun executeToken(token: ExecutionToken) {
        val span = tracer.spanBuilder("workflow.execute_token")
            .setAttribute("process.instance.id", token.processInstanceId)
            .setAttribute("node.id", token.nodeId)
            .setAttribute("token.id", token.id)
            .startSpan()
        
        try {
            span.makeCurrent().use {
                executionService.executeToken(token)
            }
            span.setStatus(StatusCode.OK)
        } catch (e: Exception) {
            span.recordException(e)
            span.setStatus(StatusCode.ERROR, e.message ?: "Unknown error")
            throw e
        } finally {
            span.end()
        }
    }
}
```

### Structured Logging

```kotlin
class WorkflowLogger(
    private val logger: Logger
) {
    fun logProcessStart(instance: ProcessInstance) {
        logger.info(
            "Process started",
            kv("event", "process.started"),
            kv("process.instance.id", instance.id),
            kv("process.definition.key", instance.processDefinitionKey),
            kv("process.definition.version", instance.processDefinitionVersion.toString()),
            kv("business.key", instance.businessKey)
        )
    }
    
    fun logNodeExecution(token: ExecutionToken, node: WorkflowNode, duration: Duration) {
        logger.info(
            "Node executed",
            kv("event", "node.executed"),
            kv("process.instance.id", token.processInstanceId),
            kv("node.id", node.id),
            kv("node.type", node.type),
            kv("duration.ms", duration.toMillis())
        )
    }
    
    fun logProcessCompletion(instance: ProcessInstance, duration: Duration) {
        logger.info(
            "Process completed",
            kv("event", "process.completed"),
            kv("process.instance.id", instance.id),
            kv("process.definition.key", instance.processDefinitionKey),
            kv("duration.ms", duration.toMillis()),
            kv("state", instance.state.name)
        )
    }
}
```

## Dashboards and Alerts

### Grafana Dashboard Example

```json
{
  "dashboard": {
    "title": "Workflow Monitoring",
    "panels": [
      {
        "title": "Active Process Instances",
        "targets": [
          {
            "expr": "sum(workflow_process_active{process=\"order-fulfillment\"})"
          }
        ]
      },
      {
        "title": "Process Completion Rate",
        "targets": [
          {
            "expr": "rate(workflow_process_completed{process=\"order-fulfillment\"}[5m])"
          }
        ]
      },
      {
        "title": "Average Process Duration",
        "targets": [
          {
            "expr": "histogram_quantile(0.5, workflow_process_duration_bucket{process=\"order-fulfillment\"})"
          }
        ]
      },
      {
        "title": "SLA Compliance",
        "targets": [
          {
            "expr": "workflow_sla_compliance{process=\"order-fulfillment\"} * 100"
          }
        ]
      }
    ]
  }
}
```

### Alert Rules

```yaml
groups:
  - name: workflow_alerts
    rules:
      - alert: HighProcessFailureRate
        expr: rate(workflow_process_failed[5m]) > 0.1
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High process failure rate detected"
          description: "Process {{ $labels.process }} failure rate is {{ $value }}"
      
      - alert: SLAViolation
        expr: workflow_sla_compliance < 0.95
        for: 10m
        labels:
          severity: warning
        annotations:
          summary: "SLA compliance below threshold"
          description: "Process {{ $labels.process }} SLA compliance is {{ $value }}"
      
      - alert: LongRunningProcess
        expr: workflow_process_duration_seconds > 3600
        labels:
          severity: warning
        annotations:
          summary: "Long-running process detected"
          description: "Process instance {{ $labels.instance_id }} running for {{ $value }}s"
```

## Best Practices

1. **Collect Key Metrics**: Focus on actionable metrics
2. **Set Realistic SLAs**: Based on historical data
3. **Monitor Continuously**: Real-time monitoring for critical processes
4. **Alert Strategically**: Avoid alert fatigue
5. **Visualize Trends**: Use dashboards for pattern recognition
6. **Analyze Bottlenecks**: Regular performance reviews
7. **Correlate Events**: Link metrics, logs, and traces
8. **Archive History**: Retain data for trend analysis
9. **Automate Responses**: Auto-remediation where possible
10. **Review Regularly**: Periodic SLA and metric reviews

## Resources

- [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/)
- [Prometheus Best Practices](https://prometheus.io/docs/practices/)
- [Grafana Dashboards](https://grafana.com/grafana/dashboards/)

## Next Steps

- Review [Compensation and Error Handling](./compensation-error-handling.md)
- Explore [Timer Events and Scheduling](./timer-events-scheduling.md)
