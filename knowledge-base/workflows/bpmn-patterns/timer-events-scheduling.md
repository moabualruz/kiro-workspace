# Timer Events and Scheduling

## Introduction

Timer events enable time-based workflow behavior including scheduled starts, delays, timeouts, and recurring tasks. This document covers timer event types, scheduling patterns, and implementation strategies.

## Timer Event Types

### Timer Start Event

Schedule workflow starts.

```kotlin
// Cron-based scheduling
@StartEvent(id = "daily-report-start")
@Scheduled(cron = "0 0 9 * * *")  // Every day at 9 AM
fun startDailyReport() {
    workflowEngine.startProcess("daily-report", mapOf(
        "reportDate" to LocalDate.now()
    ))
}

// JSON Definition
{
  "id": "daily-report-start",
  "type": "startEvent",
  "properties": {
    "trigger": "timer",
    "timerType": "cycle",
    "timerValue": "0 0 9 * * *"
  }
}
```

### Timer Intermediate Event

Wait for a duration or until a date.

```kotlin
// Duration-based wait
@IntermediateEvent(id = "wait-2-days", type = EventType.TIMER)
fun waitTwoDays() {
    // Engine handles the wait
}

// JSON Definition
{
  "id": "wait-2-days",
  "type": "timerIntermediateEvent",
  "properties": {
    "timerType": "duration",
    "timerValue": "P2D"  // ISO 8601 duration: 2 days
  }
}

// Date-based wait
{
  "id": "wait-until-date",
  "type": "timerIntermediateEvent",
  "properties": {
    "timerType": "date",
    "timerValue": "${dueDate}"  // Variable containing date
  }
}
```

### Timer Boundary Event

Timeout handling for activities.

```kotlin
@UserTask(id = "approve-request")
fun approveRequest() {
    // User task
}

@BoundaryEvent(
    attachedTo = "approve-request",
    type = BoundaryEventType.TIMER,
    timerDuration = "PT48H",  // 48 hours
    interrupting = false
)
fun handleApprovalTimeout(@Variable taskId: String) {
    // Send escalation notification
    notificationService.sendEscalation(taskId)
}

// JSON Definition
{
  "id": "timeout-boundary",
  "type": "timerBoundaryEvent",
  "properties": {
    "attachedTo": "approve-request",
    "timerType": "duration",
    "timerValue": "PT48H",
    "interrupting": false
  }
}
```

## Timer Service Implementation

### Timer Job Management

```kotlin
data class TimerJob(
    val id: String,
    val processInstanceId: String,
    val tokenId: String,
    val nodeId: String,
    val dueDate: Instant,
    val state: TimerJobState,
    val createdAt: Instant
)

enum class TimerJobState {
    PENDING,
    EXECUTED,
    CANCELLED
}

class TimerService(
    private val timerJobRepository: TimerJobRepository,
    private val executionService: ExecutionService,
    private val scheduler: ScheduledExecutorService
) {
    
    fun scheduleTimer(
        processInstanceId: String,
        tokenId: String,
        nodeId: String,
        dueDate: Instant
    ): String {
        val timerJob = TimerJob(
            id = UUID.randomUUID().toString(),
            processInstanceId = processInstanceId,
            tokenId = tokenId,
            nodeId = nodeId,
            dueDate = dueDate,
            state = TimerJobState.PENDING,
            createdAt = Instant.now()
        )
        
        timerJobRepository.save(timerJob)
        
        // Schedule execution
        val delay = Duration.between(Instant.now(), dueDate)
        scheduler.schedule(
            { executeTimer(timerJob.id) },
            delay.toMillis(),
            TimeUnit.MILLISECONDS
        )
        
        return timerJob.id
    }
    
    fun executeTimer(timerJobId: String) {
        val timerJob = timerJobRepository.findById(timerJobId)
            ?: return
        
        if (timerJob.state != TimerJobState.PENDING) {
            return  // Already executed or cancelled
        }
        
        try {
            val token = stateStore.getToken(timerJob.tokenId)
                ?: throw TokenNotFoundException(timerJob.tokenId)
            
            // Continue execution from timer node
            executionService.executeToken(token)
            
            // Mark timer as executed
            timerJob.state = TimerJobState.EXECUTED
            timerJobRepository.save(timerJob)
            
        } catch (e: Exception) {
            logger.error("Timer execution failed", e)
            throw TimerExecutionException("Failed to execute timer $timerJobId", e)
        }
    }
    
    fun cancelTimer(timerJobId: String) {
        val timerJob = timerJobRepository.findById(timerJobId)
            ?: return
        
        timerJob.state = TimerJobState.CANCELLED
        timerJobRepository.save(timerJob)
    }
}
```

### Cron Expression Support

```kotlin
class CronTimerService(
    private val timerService: TimerService
) {
    
    fun scheduleCronTimer(
        processDefinitionKey: String,
        cronExpression: String
    ) {
        val cronScheduler = CronScheduler(cronExpression)
        
        scheduler.scheduleAtFixedRate({
            if (cronScheduler.shouldExecute(Instant.now())) {
                workflowEngine.startProcess(processDefinitionKey, emptyMap())
            }
        }, 0, 1, TimeUnit.MINUTES)
    }
}

class CronScheduler(private val cronExpression: String) {
    private val parser = CronParser(CronDefinitionBuilder.instanceDefinitionFor(CronType.QUARTZ))
    private val cron = parser.parse(cronExpression)
    
    fun shouldExecute(now: Instant): Boolean {
        val execution = ExecutionTime.forCron(cron)
        val lastExecution = execution.lastExecution(ZonedDateTime.ofInstant(now, ZoneId.systemDefault()))
        
        return lastExecution.isPresent &&
            Duration.between(lastExecution.get().toInstant(), now).seconds < 60
    }
    
    fun getNextExecution(from: Instant): Instant {
        val execution = ExecutionTime.forCron(cron)
        val next = execution.nextExecution(ZonedDateTime.ofInstant(from, ZoneId.systemDefault()))
        
        return next.map { it.toInstant() }.orElseThrow()
    }
}
```

## Scheduling Patterns

### Delayed Execution

Execute after a delay.

```kotlin
// Wait 2 days before sending reminder
{
  "nodes": [
    {"id": "send-order-confirmation", "type": "serviceTask"},
    {"id": "wait-2-days", "type": "timerIntermediateEvent", "properties": {"timerValue": "P2D"}},
    {"id": "send-reminder", "type": "serviceTask"}
  ]
}
```

### Recurring Tasks

Execute periodically.

```kotlin
// Daily report generation
@StartEvent(id = "daily-report")
@Scheduled(cron = "0 0 9 * * *")
fun generateDailyReport() {
    workflowEngine.startProcess("daily-report")
}

// Weekly cleanup
@StartEvent(id = "weekly-cleanup")
@Scheduled(cron = "0 0 0 * * SUN")
fun weeklyCleanup() {
    workflowEngine.startProcess("cleanup")
}

// Monthly billing
@StartEvent(id = "monthly-billing")
@Scheduled(cron = "0 0 0 1 * *")
fun monthlyBilling() {
    workflowEngine.startProcess("billing")
}
```

### Timeout Patterns

Handle timeouts gracefully.

```kotlin
// Non-interrupting timeout (send reminder, continue waiting)
@BoundaryEvent(
    attachedTo = "user-approval",
    type = BoundaryEventType.TIMER,
    timerDuration = "PT24H",
    interrupting = false
)
fun sendReminder(@Variable taskId: String) {
    notificationService.sendReminder(taskId)
}

// Interrupting timeout (cancel task, take alternative path)
@BoundaryEvent(
    attachedTo = "user-approval",
    type = BoundaryEventType.TIMER,
    timerDuration = "PT72H",
    interrupting = true
)
fun handleTimeout(@Variable taskId: String) {
    taskService.cancel(taskId)
    // Flow continues on timeout path
}
```

### Deadline Management

Enforce deadlines.

```kotlin
class DeadlineManager {
    fun setDeadline(
        processInstanceId: String,
        deadline: Instant,
        action: DeadlineAction
    ) {
        val timerJobId = timerService.scheduleTimer(
            processInstanceId = processInstanceId,
            tokenId = getCurrentTokenId(processInstanceId),
            nodeId = "deadline-handler",
            dueDate = deadline
        )
        
        stateStore.saveDeadline(
            Deadline(
                id = UUID.randomUUID().toString(),
                processInstanceId = processInstanceId,
                timerJobId = timerJobId,
                deadline = deadline,
                action = action
            )
        )
    }
    
    fun handleDeadline(processInstanceId: String, action: DeadlineAction) {
        when (action) {
            DeadlineAction.CANCEL -> {
                workflowEngine.cancelProcess(processInstanceId)
            }
            DeadlineAction.ESCALATE -> {
                escalationService.escalate(processInstanceId)
            }
            DeadlineAction.NOTIFY -> {
                notificationService.sendDeadlineNotification(processInstanceId)
            }
        }
    }
}

enum class DeadlineAction {
    CANCEL,
    ESCALATE,
    NOTIFY
}
```

## Best Practices

1. **Use ISO 8601 Durations**: Standard format for durations (P2D, PT1H30M)
2. **Validate Cron Expressions**: Test cron expressions before deployment
3. **Handle Timezone**: Be explicit about timezones
4. **Set Reasonable Timeouts**: Based on SLA requirements
5. **Monitor Timer Execution**: Track timer job execution
6. **Clean Up Expired Timers**: Archive or delete old timer jobs
7. **Test Timer Logic**: Unit test timer calculations
8. **Use Non-Interrupting for Reminders**: Keep process running
9. **Use Interrupting for Hard Timeouts**: Cancel and take alternative path
10. **Document Timer Behavior**: Clear documentation of timer semantics

## Common Patterns

### Reminder Pattern

```
[User Task] ──┬─→ [Complete]
              │
              └─[Timer 24h, non-interrupting]─→ [Send Reminder]
```

### Timeout with Escalation

```
[User Task] ──┬─→ [Complete]
              │
              └─[Timer 48h, interrupting]─→ [Escalate] ─→ [Manager Approval]
```

### Scheduled Batch Processing

```
[Timer Start: Daily 2 AM] ─→ [Fetch Records] ─→ [Process Batch] ─→ [Send Report]
```

### Delayed Notification

```
[Order Placed] ─→ [Wait 7 Days] ─→ [Send Review Request]
```

## Resources

- [ISO 8601 Duration Format](https://en.wikipedia.org/wiki/ISO_8601#Durations)
- [Cron Expression Guide](https://crontab.guru/)
- [BPMN Timer Events](https://www.omg.org/spec/BPMN/2.0/)

## Next Steps

- Explore workflow examples in [workflow-examples/](./workflow-examples/)
- Review [BPMN Concepts](./bpmn-concepts.md) for foundational knowledge
