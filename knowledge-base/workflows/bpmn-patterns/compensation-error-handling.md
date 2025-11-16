# Compensation and Error Handling

## Introduction

Robust error handling and compensation mechanisms are essential for reliable workflow execution. This document covers error handling strategies, compensation patterns, and recovery mechanisms.

## Error Handling Strategies

### Error Boundary Events

Catch errors at the activity level.

```kotlin
@ServiceTask(id = "process-payment")
fun processPayment(@Variable orderId: String): PaymentResult {
    return paymentService.process(orderId)
}

@ErrorBoundaryEvent(
    attachedTo = "process-payment",
    errorCode = "PAYMENT_FAILED"
)
fun handlePaymentError(@Variable orderId: String, @Variable errorMessage: String) {
    logger.error("Payment failed for order $orderId: $errorMessage")
    
    // Send notification
    notificationService.sendPaymentFailure(orderId, errorMessage)
    
    // Update order status
    orderService.markPaymentFailed(orderId)
}
```

### Error End Events

Terminate process with error.

```kotlin
@EndEvent(id = "end-error", type = EndEventType.ERROR)
fun endWithError(@Variable errorCode: String, @Variable errorMessage: String) {
    throw BpmnError(errorCode, errorMessage)
}
```

### Global Error Handlers

Handle uncaught errors.

```kotlin
class GlobalErrorHandler(
    private val stateStore: StateStore,
    private val alertService: AlertService
) {
    
    @EventListener
    fun handleUncaughtError(event: WorkflowErrorEvent) {
        logger.error(
            "Uncaught error in workflow",
            kv("process.instance.id", event.processInstanceId),
            kv("error.code", event.errorCode),
            kv("error.message", event.errorMessage)
        )
        
        // Update process state
        stateStore.updateProcessInstanceState(
            event.processInstanceId,
            ProcessInstanceState.FAILED
        )
        
        // Send alert
        alertService.sendAlert(
            severity = AlertSeverity.CRITICAL,
            message = "Workflow failed with uncaught error",
            details = mapOf(
                "processInstanceId" to event.processInstanceId,
                "errorCode" to event.errorCode,
                "errorMessage" to event.errorMessage
            )
        )
        
        // Trigger compensation if configured
        if (shouldCompensate(event)) {
            compensationManager.triggerCompensation(event.processInstanceId)
        }
    }
}
```

## Retry Patterns

### Automatic Retry

Retry failed operations with backoff.

```kotlin
data class RetryPolicy(
    val maxAttempts: Int = 3,
    val backoffStrategy: BackoffStrategy = BackoffStrategy.EXPONENTIAL,
    val initialDelay: Duration = Duration.ofSeconds(5),
    val maxDelay: Duration = Duration.ofMinutes(5),
    val retryableErrors: Set<String> = setOf("TIMEOUT", "SERVICE_UNAVAILABLE")
)

enum class BackoffStrategy {
    FIXED,
    LINEAR,
    EXPONENTIAL
}

class RetryableExecutionService(
    private val executionService: ExecutionService
) {
    fun executeWithRetry(
        token: ExecutionToken,
        node: WorkflowNode,
        retryPolicy: RetryPolicy
    ): ExecutionResult {
        var attempt = 0
        var lastError: Exception? = null
        
        while (attempt < retryPolicy.maxAttempts) {
            try {
                return executionService.executeNode(token, node)
            } catch (e: BpmnError) {
                if (e.errorCode !in retryPolicy.retryableErrors) {
                    throw e
                }
                
                lastError = e
                attempt++
                
                if (attempt < retryPolicy.maxAttempts) {
                    val delay = calculateDelay(attempt, retryPolicy)
                    logger.warn(
                        "Retrying after error (attempt $attempt/${retryPolicy.maxAttempts})",
                        kv("node.id", node.id),
                        kv("error.code", e.errorCode),
                        kv("delay.ms", delay.toMillis())
                    )
                    Thread.sleep(delay.toMillis())
                }
            }
        }
        
        throw RetryExhaustedException(
            "Max retry attempts (${retryPolicy.maxAttempts}) exceeded",
            lastError
        )
    }
    
    private fun calculateDelay(attempt: Int, policy: RetryPolicy): Duration {
        val delay = when (policy.backoffStrategy) {
            BackoffStrategy.FIXED -> policy.initialDelay
            BackoffStrategy.LINEAR -> policy.initialDelay * attempt
            BackoffStrategy.EXPONENTIAL -> policy.initialDelay * (1 shl (attempt - 1))
        }
        return minOf(delay, policy.maxDelay)
    }
}
```

### Circuit Breaker

Prevent cascading failures.

```kotlin
class CircuitBreakerService(
    private val executionService: ExecutionService
) {
    private val circuitBreakers = ConcurrentHashMap<String, CircuitBreaker>()
    
    fun executeWithCircuitBreaker(
        token: ExecutionToken,
        node: WorkflowNode
    ): ExecutionResult {
        val circuitBreaker = circuitBreakers.computeIfAbsent(node.id) {
            CircuitBreaker.of(
                node.id,
                CircuitBreakerConfig.custom()
                    .failureRateThreshold(50.0f)
                    .waitDurationInOpenState(Duration.ofSeconds(60))
                    .slidingWindowSize(10)
                    .build()
            )
        }
        
        return Try.ofSupplier(
            CircuitBreaker.decorateSupplier(circuitBreaker) {
                executionService.executeNode(token, node)
            }
        ).getOrElseThrow { e ->
            when (e) {
                is CallNotPermittedException ->
                    BpmnError("CIRCUIT_OPEN", "Circuit breaker is open for node ${node.id}")
                else -> e
            }
        }
    }
}
```

## Compensation Patterns

### Compensation Handlers

Define compensation logic for completed activities.

```kotlin
@ServiceTask(id = "reserve-inventory")
fun reserveInventory(@Variable orderId: String) {
    inventoryService.reserve(orderId)
}

@CompensationHandler(activityId = "reserve-inventory")
fun compensateInventoryReservation(@Variable orderId: String) {
    logger.info("Compensating inventory reservation for order $orderId")
    inventoryService.releaseReservation(orderId)
}

@ServiceTask(id = "charge-payment")
fun chargePayment(@Variable orderId: String) {
    paymentService.charge(orderId)
}

@CompensationHandler(activityId = "charge-payment")
fun compensatePaymentCharge(@Variable orderId: String) {
    logger.info("Compensating payment charge for order $orderId")
    paymentService.refund(orderId)
}
```

### Transaction Subprocess

Group activities with compensation.

```json
{
  "id": "book-travel",
  "type": "transaction",
  "nodes": [
    {
      "id": "book-flight",
      "type": "serviceTask",
      "compensation": {
        "handler": "cancel-flight"
      }
    },
    {
      "id": "book-hotel",
      "type": "serviceTask",
      "compensation": {
        "handler": "cancel-hotel"
      }
    },
    {
      "id": "book-car",
      "type": "serviceTask",
      "compensation": {
        "handler": "cancel-car"
      }
    }
  ]
}
```

### Saga Pattern

Coordinate distributed transactions.

```kotlin
data class SagaStep(
    val id: String,
    val execute: (Map<String, Any>) -> Unit,
    val compensate: (Map<String, Any>) -> Unit
)

class SagaOrchestrator {
    fun executeSaga(steps: List<SagaStep>, variables: Map<String, Any>) {
        val completedSteps = mutableListOf<SagaStep>()
        
        try {
            steps.forEach { step ->
                logger.info("Executing saga step ${step.id}")
                step.execute(variables)
                completedSteps.add(step)
            }
        } catch (e: Exception) {
            logger.error("Saga failed at step ${completedSteps.lastOrNull()?.id}, compensating", e)
            
            // Compensate in reverse order
            completedSteps.reversed().forEach { step ->
                try {
                    logger.info("Compensating saga step ${step.id}")
                    step.compensate(variables)
                } catch (ce: Exception) {
                    logger.error("Compensation failed for step ${step.id}", ce)
                }
            }
            
            throw SagaException("Saga execution failed", e)
        }
    }
}

// Usage
val bookTravelSaga = listOf(
    SagaStep(
        id = "book-flight",
        execute = { vars -> flightService.book(vars["flightId"] as String) },
        compensate = { vars -> flightService.cancel(vars["flightId"] as String) }
    ),
    SagaStep(
        id = "book-hotel",
        execute = { vars -> hotelService.book(vars["hotelId"] as String) },
        compensate = { vars -> hotelService.cancel(vars["hotelId"] as String) }
    ),
    SagaStep(
        id = "book-car",
        execute = { vars -> carService.book(vars["carId"] as String) },
        compensate = { vars -> carService.cancel(vars["carId"] as String) }
    )
)

sagaOrchestrator.executeSaga(bookTravelSaga, variables)
```

## Dead Letter Queue

Handle permanently failed operations.

```kotlin
class DeadLetterQueueService(
    private val dlqRepository: DeadLetterQueueRepository,
    private val alertService: AlertService
) {
    
    fun sendToDeadLetterQueue(
        processInstanceId: String,
        nodeId: String,
        error: Exception,
        context: Map<String, Any>
    ) {
        val dlqEntry = DeadLetterQueueEntry(
            id = UUID.randomUUID().toString(),
            processInstanceId = processInstanceId,
            nodeId = nodeId,
            errorMessage = error.message ?: "Unknown error",
            stackTrace = error.stackTraceToString(),
            context = context,
            timestamp = Instant.now(),
            retryCount = 0,
            status = DLQStatus.PENDING
        )
        
        dlqRepository.save(dlqEntry)
        
        alertService.sendAlert(
            severity = AlertSeverity.HIGH,
            message = "Workflow operation sent to DLQ",
            details = mapOf(
                "processInstanceId" to processInstanceId,
                "nodeId" to nodeId,
                "error" to error.message
            )
        )
    }
    
    fun retryFromDeadLetterQueue(entryId: String) {
        val entry = dlqRepository.findById(entryId)
            ?: throw DLQEntryNotFoundException(entryId)
        
        try {
            // Retry the operation
            val token = stateStore.getToken(entry.context["tokenId"] as String)
            val node = processRepository.getNode(entry.processInstanceId, entry.nodeId)
            
            executionService.executeNode(token, node)
            
            // Mark as resolved
            entry.status = DLQStatus.RESOLVED
            entry.resolvedAt = Instant.now()
            dlqRepository.save(entry)
            
        } catch (e: Exception) {
            entry.retryCount++
            entry.lastRetryAt = Instant.now()
            dlqRepository.save(entry)
            
            throw DLQRetryException("DLQ retry failed", e)
        }
    }
}
```

## Best Practices

1. **Define Error Codes**: Use meaningful error codes
2. **Implement Idempotency**: Ensure compensation is idempotent
3. **Log Errors**: Comprehensive error logging
4. **Monitor Failures**: Track failure rates and patterns
5. **Test Error Paths**: Test error handling and compensation
6. **Document Compensation**: Clear compensation logic documentation
7. **Use Circuit Breakers**: Prevent cascading failures
8. **Implement Timeouts**: Prevent indefinite waiting
9. **Retry Strategically**: Retry transient errors only
10. **Alert on Failures**: Notify on critical failures

## Resources

- [Saga Pattern](https://microservices.io/patterns/data/saga.html)
- [Circuit Breaker Pattern](https://martinfowler.com/bliki/CircuitBreaker.html)
- [BPMN Error Events](https://www.omg.org/spec/BPMN/2.0/)

## Next Steps

- Review [Timer Events and Scheduling](./timer-events-scheduling.md)
- Explore workflow examples in [workflow-examples/](./workflow-examples/)
