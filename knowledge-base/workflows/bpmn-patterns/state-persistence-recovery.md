# Workflow State Persistence and Recovery

## Introduction

Reliable workflow execution requires robust state persistence and recovery mechanisms. This document covers strategies for persisting workflow state, recovering from failures, and ensuring exactly-once execution semantics.

## State Persistence Strategies

### Event Sourcing

Store all state changes as a sequence of events.

**Advantages:**

- Complete audit trail
- Time-travel debugging
- Easy replay and recovery
- Supports CQRS patterns

**Implementation:**

```kotlin
sealed class WorkflowEvent {
    abstract val processInstanceId: String
    abstract val timestamp: Instant
    abstract val sequenceNumber: Long
}

data class ProcessStartedEvent(
    override val processInstanceId: String,
    override val timestamp: Instant,
    override val sequenceNumber: Long,
    val processDefinitionId: String,
    val variables: Map<String, Any>
) : WorkflowEvent()

data class NodeExecutedEvent(
    override val processInstanceId: String,
    override val timestamp: Instant,
    override val sequenceNumber: Long,
    val nodeId: String,
    val output: Map<String, Any>
) : WorkflowEvent()

class EventSourcedStateStore(
    private val eventStore: EventStore
) {
    fun saveEvent(event: WorkflowEvent) {
        eventStore.append(event.processInstanceId, event)
    }
    
    fun rebuildState(processInstanceId: String): ProcessInstance {
        val events = eventStore.getEvents(processInstanceId)
        return events.fold(ProcessInstance.empty()) { state, event ->
            state.apply(event)
        }
    }
}
```

### Snapshot + Delta

Periodically snapshot state and store deltas between snapshots.

**Advantages:**

- Faster recovery than pure event sourcing
- Reduced storage for long-running processes
- Balance between performance and auditability

**Implementation:**

```kotlin
data class StateSnapshot(
    val processInstanceId: String,
    val sequenceNumber: Long,
    val timestamp: Instant,
    val state: ProcessInstance
)

class SnapshotStateStore(
    private val snapshotStore: SnapshotStore,
    private val eventStore: EventStore,
    private val snapshotInterval: Int = 100
) {
    fun saveState(instance: ProcessInstance, event: WorkflowEvent) {
        eventStore.append(instance.id, event)
        
        if (event.sequenceNumber % snapshotInterval == 0L) {
            val snapshot = StateSnapshot(
                processInstanceId = instance.id,
                sequenceNumber = event.sequenceNumber,
                timestamp = Instant.now(),
                state = instance
            )
            snapshotStore.save(snapshot)
        }
    }
    
    fun rebuildState(processInstanceId: String): ProcessInstance {
        val snapshot = snapshotStore.getLatest(processInstanceId)
        val events = eventStore.getEventsSince(processInstanceId, snapshot?.sequenceNumber ?: 0)
        
        return events.fold(snapshot?.state ?: ProcessInstance.empty()) { state, event ->
            state.apply(event)
        }
    }
}
```

### Direct State Storage

Store current state directly in database.

**Advantages:**

- Simple implementation
- Fast reads
- Lower storage requirements

**Disadvantages:**

- No built-in audit trail
- Harder to debug
- No time-travel capability

**Implementation:**

```kotlin
class DirectStateStore(
    private val dataSource: DataSource
) {
    fun saveState(instance: ProcessInstance) {
        dataSource.connection.use { conn ->
            conn.prepareStatement("""
                UPDATE process_instances 
                SET state = ?, variables = ?::jsonb, updated_at = ?
                WHERE id = ?
            """).use { stmt ->
                stmt.setString(1, instance.state.name)
                stmt.setString(2, objectMapper.writeValueAsString(instance.variables))
                stmt.setTimestamp(3, Timestamp.from(Instant.now()))
                stmt.setString(4, instance.id)
                stmt.executeUpdate()
            }
        }
    }
}
```

## Recovery Patterns

### Automatic Recovery on Startup

Detect and recover incomplete workflows on engine startup.

```kotlin
class WorkflowEngine(
    private val stateStore: StateStore,
    private val executionService: ExecutionService
) {
    
    fun start() {
        logger.info("Starting workflow engine...")
        
        // Recover interrupted workflows
        recoverInterruptedWorkflows()
        
        // Resume waiting workflows
        resumeWaitingWorkflows()
        
        // Start timer service
        timerService.start()
        
        logger.info("Workflow engine started")
    }
    
    private fun recoverInterruptedWorkflows() {
        val interruptedInstances = stateStore.getProcessInstancesByState(
            ProcessInstanceState.RUNNING
        )
        
        logger.info("Found ${interruptedInstances.size} interrupted workflows")
        
        interruptedInstances.forEach { instance ->
            try {
                val activeTokens = stateStore.getActiveTokens(instance.id)
                
                activeTokens.forEach { token ->
                    logger.info("Recovering token ${token.id} at node ${token.nodeId}")
                    executionService.executeToken(token)
                }
            } catch (e: Exception) {
                logger.error("Failed to recover workflow ${instance.id}", e)
                stateStore.updateProcessInstanceState(
                    instance.id,
                    ProcessInstanceState.FAILED
                )
            }
        }
    }
    
    private fun resumeWaitingWorkflows() {
        // Check for expired timers
        val expiredTimers = stateStore.getDueTimerJobs(Instant.now())
        
        logger.info("Found ${expiredTimers.size} expired timers")
        
        expiredTimers.forEach { timer ->
            try {
                timerService.executeTimer(timer)
            } catch (e: Exception) {
                logger.error("Failed to execute timer ${timer.id}", e)
            }
        }
    }
}
```

### Checkpoint and Restart

Save checkpoints at strategic points for fast recovery.

```kotlin
class CheckpointManager(
    private val stateStore: StateStore
) {
    
    fun saveCheckpoint(token: ExecutionToken, node: WorkflowNode) {
        val checkpoint = Checkpoint(
            id = UUID.randomUUID().toString(),
            tokenId = token.id,
            processInstanceId = token.processInstanceId,
            nodeId = node.id,
            variables = token.variables,
            timestamp = Instant.now()
        )
        
        stateStore.saveCheckpoint(checkpoint)
    }
    
    fun restoreFromCheckpoint(processInstanceId: String): ExecutionToken? {
        val checkpoint = stateStore.getLatestCheckpoint(processInstanceId)
            ?: return null
        
        return ExecutionToken(
            id = checkpoint.tokenId,
            processInstanceId = checkpoint.processInstanceId,
            nodeId = checkpoint.nodeId,
            parentTokenId = null,
            state = TokenState.ACTIVE,
            variables = checkpoint.variables,
            createdAt = checkpoint.timestamp,
            updatedAt = Instant.now()
        )
    }
}
```

### Compensation-Based Recovery

Use compensation handlers to undo completed work.

```kotlin
class CompensationManager(
    private val stateStore: StateStore,
    private val processRepository: ProcessRepository
) {
    
    fun triggerCompensation(processInstanceId: String) {
        val completedNodes = stateStore.getCompletedNodes(processInstanceId)
        
        // Execute compensation in reverse order
        completedNodes.reversed().forEach { nodeId ->
            val compensationHandler = processRepository.getCompensationHandler(
                processInstanceId,
                nodeId
            )
            
            if (compensationHandler != null) {
                try {
                    executeCompensation(compensationHandler, processInstanceId)
                } catch (e: Exception) {
                    logger.error("Compensation failed for node $nodeId", e)
                    throw CompensationException("Failed to compensate node $nodeId", e)
                }
            }
        }
    }
    
    private fun executeCompensation(
        handler: CompensationHandler,
        processInstanceId: String
    ) {
        val variables = stateStore.getProcessVariables(processInstanceId)
        handler.execute(variables)
        
        stateStore.saveHistoryEvent(
            HistoryEvent(
                id = UUID.randomUUID().toString(),
                processInstanceId = processInstanceId,
                eventType = "COMPENSATION_EXECUTED",
                nodeId = handler.nodeId,
                timestamp = Instant.now(),
                data = mapOf("handlerId" to handler.id)
            )
        )
    }
}
```

## Idempotency Patterns

### Idempotency Keys

Use unique keys to prevent duplicate execution.

```kotlin
class IdempotentExecutionService(
    private val stateStore: StateStore,
    private val executionService: ExecutionService
) {
    
    fun executeNode(token: ExecutionToken, node: WorkflowNode) {
        val idempotencyKey = "${token.id}:${node.id}"
        
        // Check if already executed
        if (stateStore.isExecuted(idempotencyKey)) {
            logger.info("Node ${node.id} already executed for token ${token.id}")
            return
        }
        
        try {
            // Execute node
            val result = executionService.executeNode(token, node)
            
            // Mark as executed
            stateStore.markExecuted(idempotencyKey, result)
            
        } catch (e: Exception) {
            logger.error("Node execution failed", e)
            throw e
        }
    }
}
```

### Versioned State Updates

Use optimistic locking to prevent concurrent modifications.

```kotlin
data class VersionedState(
    val processInstanceId: String,
    val version: Long,
    val state: ProcessInstance
)

class VersionedStateStore(
    private val dataSource: DataSource
) {
    
    fun updateState(state: VersionedState): Boolean {
        dataSource.connection.use { conn ->
            val updated = conn.prepareStatement("""
                UPDATE process_instances 
                SET state = ?, variables = ?::jsonb, version = version + 1, updated_at = ?
                WHERE id = ? AND version = ?
            """).use { stmt ->
                stmt.setString(1, state.state.state.name)
                stmt.setString(2, objectMapper.writeValueAsString(state.state.variables))
                stmt.setTimestamp(3, Timestamp.from(Instant.now()))
                stmt.setString(4, state.processInstanceId)
                stmt.setLong(5, state.version)
                stmt.executeUpdate()
            }
            
            return updated > 0
        }
    }
    
    fun updateStateWithRetry(state: VersionedState, maxRetries: Int = 3): Boolean {
        repeat(maxRetries) { attempt ->
            if (updateState(state)) {
                return true
            }
            
            // Reload current state and retry
            val currentState = getState(state.processInstanceId)
            if (currentState.version != state.version) {
                logger.warn("Version conflict detected, retrying... (attempt ${attempt + 1})")
                Thread.sleep(100 * (attempt + 1))
            }
        }
        
        throw ConcurrentModificationException("Failed to update state after $maxRetries retries")
    }
}
```

## Transaction Management

### Database Transactions

Ensure atomicity of state changes.

```kotlin
class TransactionalExecutionService(
    private val dataSource: DataSource,
    private val stateStore: StateStore
) {
    
    fun executeNodeTransactionally(token: ExecutionToken, node: WorkflowNode) {
        dataSource.connection.use { conn ->
            conn.autoCommit = false
            
            try {
                // Execute node
                val result = executeNode(token, node)
                
                // Save state changes
                stateStore.saveToken(token.copy(
                    variables = result.output,
                    updatedAt = Instant.now()
                ))
                
                // Save history
                stateStore.saveHistoryEvent(
                    HistoryEvent(
                        id = UUID.randomUUID().toString(),
                        processInstanceId = token.processInstanceId,
                        eventType = "NODE_EXECUTED",
                        nodeId = node.id,
                        timestamp = Instant.now(),
                        data = result.output
                    )
                )
                
                conn.commit()
                
            } catch (e: Exception) {
                conn.rollback()
                logger.error("Node execution failed, rolled back transaction", e)
                throw e
            }
        }
    }
}
```

### Saga Pattern

Coordinate distributed transactions across services.

```kotlin
class SagaOrchestrator(
    private val stateStore: StateStore,
    private val compensationManager: CompensationManager
) {
    
    fun executeSaga(processInstanceId: String, steps: List<SagaStep>) {
        val completedSteps = mutableListOf<SagaStep>()
        
        try {
            steps.forEach { step ->
                executeStep(step, processInstanceId)
                completedSteps.add(step)
            }
        } catch (e: Exception) {
            logger.error("Saga failed, triggering compensation", e)
            
            // Compensate in reverse order
            completedSteps.reversed().forEach { step ->
                try {
                    compensateStep(step, processInstanceId)
                } catch (ce: Exception) {
                    logger.error("Compensation failed for step ${step.id}", ce)
                }
            }
            
            throw SagaException("Saga execution failed", e)
        }
    }
    
    private fun executeStep(step: SagaStep, processInstanceId: String) {
        step.execute(stateStore.getProcessVariables(processInstanceId))
        
        stateStore.saveHistoryEvent(
            HistoryEvent(
                id = UUID.randomUUID().toString(),
                processInstanceId = processInstanceId,
                eventType = "SAGA_STEP_EXECUTED",
                nodeId = step.id,
                timestamp = Instant.now(),
                data = mapOf("stepId" to step.id)
            )
        )
    }
    
    private fun compensateStep(step: SagaStep, processInstanceId: String) {
        step.compensate(stateStore.getProcessVariables(processInstanceId))
        
        stateStore.saveHistoryEvent(
            HistoryEvent(
                id = UUID.randomUUID().toString(),
                processInstanceId = processInstanceId,
                eventType = "SAGA_STEP_COMPENSATED",
                nodeId = step.id,
                timestamp = Instant.now(),
                data = mapOf("stepId" to step.id)
            )
        )
    }
}
```

## Best Practices

1. **Persist Before Execution**: Save state before executing nodes
2. **Use Transactions**: Wrap state changes in database transactions
3. **Implement Idempotency**: Ensure operations can be safely retried
4. **Version State**: Use optimistic locking for concurrent updates
5. **Checkpoint Strategically**: Save checkpoints at long-running operations
6. **Test Recovery**: Regularly test recovery scenarios
7. **Monitor State Size**: Archive or compress large state objects
8. **Implement Timeouts**: Prevent indefinite waiting
9. **Use Dead Letter Queues**: Handle permanently failed operations
10. **Document Compensation**: Clearly define compensation logic

## Resources

- [Temporal Durable Execution](https://docs.temporal.io/workflows#durable-execution)
- [Saga Pattern](https://microservices.io/patterns/data/saga.html)
- [Event Sourcing](https://martinfowler.com/eaaDev/EventSourcing.html)

## Next Steps

- Review [Workflow Versioning](./workflow-versioning.md)
- Explore [Workflow Monitoring](./workflow-monitoring.md)
- Learn about [Compensation and Error Handling](./compensation-error-handling.md)
