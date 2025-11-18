# Workflow Execution Engine Architecture

## Introduction

This document describes the architecture of a workflow execution engine capable of executing BPMN 2.0 and JSON-defined workflows. The engine is designed for reliability, scalability, and extensibility, supporting both embedded and distributed deployment models.

## Core Architecture

### High-Level Components

```
┌─────────────────────────────────────────────────────────────┐
│                     Workflow Engine                          │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │   Process    │  │   Execution  │  │    Task      │     │
│  │  Repository  │  │    Service   │  │   Service    │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │    State     │  │    Event     │  │   Timer      │     │
│  │    Store     │  │    Bus       │  │   Service    │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │   Variable   │  │  Expression  │  │   History    │     │
│  │   Service    │  │   Engine     │  │   Service    │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
└─────────────────────────────────────────────────────────────┘
         │                    │                    │
         ▼                    ▼                    ▼
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│   Database   │    │    Message   │    │    Cache     │
│  (Postgres)  │    │    Queue     │    │   (Redis)    │
└──────────────┘    └──────────────┘    └──────────────┘
```

### Component Responsibilities

#### Process Repository

- Store and version workflow definitions
- Parse BPMN XML and JSON workflows
- Validate workflow definitions
- Deploy and undeploy workflows
- Manage workflow versions

#### Execution Service

- Create and manage process instances
- Execute workflow nodes
- Handle transitions between nodes
- Manage execution tokens
- Coordinate parallel and inclusive gateways

#### Task Service

- Manage user tasks
- Handle task assignment and claiming
- Support task delegation and escalation
- Manage task lifecycle (create, claim, complete, cancel)
- Store task forms and data

#### State Store

- Persist process instance state
- Store execution tokens
- Track active nodes
- Support state snapshots
- Enable recovery after failures

#### Event Bus

- Publish and subscribe to workflow events
- Handle message correlation
- Support signal broadcasting
- Enable inter-process communication
- Integrate with external message brokers (Kafka, RabbitMQ)

#### Timer Service

- Schedule timer events
- Execute scheduled tasks
- Handle cron-based triggers
- Support duration-based waits
- Manage timer cancellation

#### Variable Service

- Store and retrieve process variables
- Support variable scoping (global, local)
- Handle variable serialization
- Provide variable history
- Support transient variables

#### Expression Engine

- Evaluate expressions in conditions
- Support variable interpolation
- Execute inline scripts
- Provide built-in functions
- Support custom function registration

#### History Service

- Record workflow execution history
- Track completed activities
- Store variable changes
- Support audit trails
- Enable process analytics

## Execution Model

### Process Instance Lifecycle

```
┌─────────┐
│ CREATED │
└────┬────┘
     │ start()
     ▼
┌─────────┐
│ RUNNING │◄──────┐
└────┬────┘       │
     │            │ resume()
     │ suspend()  │
     ▼            │
┌───────────┐     │
│ SUSPENDED │─────┘
└───────────┘
     │
     │ complete() / cancel() / error()
     ▼
┌───────────┐
│ COMPLETED │
└───────────┘
```

**States:**

- `CREATED`: Instance created but not started
- `RUNNING`: Actively executing
- `SUSPENDED`: Paused (waiting for external event)
- `COMPLETED`: Finished (success, error, or cancelled)

### Execution Token Model

Execution tokens represent the current position in the workflow.

**Token Properties:**

- `id`: Unique token identifier
- `processInstanceId`: Parent process instance
- `nodeId`: Current node
- `parentTokenId`: Parent token (for parallel execution)
- `state`: ACTIVE, WAITING, COMPLETED

**Token Behavior:**

- **Sequential Flow**: Token moves from node to node
- **Parallel Split**: Token creates child tokens
- **Parallel Join**: Child tokens merge into parent
- **Exclusive Gateway**: Token follows one path
- **Inclusive Gateway**: Token may split into multiple paths

```kotlin
data class ExecutionToken(
    val id: String,
    val processInstanceId: String,
    val nodeId: String,
    val parentTokenId: String?,
    val state: TokenState,
    val variables: Map<String, Any>,
    val createdAt: Instant,
    val updatedAt: Instant
)

enum class TokenState {
    ACTIVE,      // Currently executing
    WAITING,     // Waiting for event or timer
    COMPLETED    // Finished execution
}
```

### Node Execution Algorithm

```kotlin
interface NodeExecutor {
    fun execute(token: ExecutionToken, node: WorkflowNode): ExecutionResult
}

sealed class ExecutionResult {
    data class Continue(val outgoingEdges: List<String>) : ExecutionResult()
    data class Wait(val waitCondition: WaitCondition) : ExecutionResult()
    data class Complete(val output: Map<String, Any>) : ExecutionResult()
    data class Error(val errorCode: String, val message: String) : ExecutionResult()
}

class ExecutionService(
    private val stateStore: StateStore,
    private val nodeExecutors: Map<String, NodeExecutor>,
    private val eventBus: EventBus
) {
    
    fun executeToken(token: ExecutionToken) {
        val node = processRepository.getNode(token.processInstanceId, token.nodeId)
        val executor = nodeExecutors[node.type] 
            ?: throw IllegalStateException("No executor for node type: ${node.type}")
        
        try {
            when (val result = executor.execute(token, node)) {
                is ExecutionResult.Continue -> {
                    result.outgoingEdges.forEach { edgeId ->
                        val edge = processRepository.getEdge(token.processInstanceId, edgeId)
                        if (evaluateCondition(edge.condition, token.variables)) {
                            val nextToken = token.copy(
                                id = UUID.randomUUID().toString(),
                                nodeId = edge.target
                            )
                            stateStore.saveToken(nextToken)
                            executeToken(nextToken)
                        }
                    }
                    stateStore.completeToken(token.id)
                }
                
                is ExecutionResult.Wait -> {
                    stateStore.updateTokenState(token.id, TokenState.WAITING)
                    registerWaitCondition(token, result.waitCondition)
                }
                
                is ExecutionResult.Complete -> {
                    stateStore.completeToken(token.id)
                    checkProcessCompletion(token.processInstanceId)
                }
                
                is ExecutionResult.Error -> {
                    handleError(token, result.errorCode, result.message)
                }
            }
        } catch (e: Exception) {
            handleError(token, "EXECUTION_ERROR", e.message ?: "Unknown error")
        }
    }
}
```

## State Persistence

### Database Schema

```sql
-- Process Definitions
CREATE TABLE process_definitions (
    id VARCHAR(255) PRIMARY KEY,
    key VARCHAR(255) NOT NULL,
    version INTEGER NOT NULL,
    name VARCHAR(255),
    definition JSONB NOT NULL,
    deployed_at TIMESTAMP NOT NULL,
    UNIQUE(key, version)
);

-- Process Instances
CREATE TABLE process_instances (
    id VARCHAR(255) PRIMARY KEY,
    process_definition_id VARCHAR(255) NOT NULL,
    business_key VARCHAR(255),
    state VARCHAR(50) NOT NULL,
    variables JSONB,
    started_at TIMESTAMP NOT NULL,
    ended_at TIMESTAMP,
    FOREIGN KEY (process_definition_id) REFERENCES process_definitions(id)
);

-- Execution Tokens
CREATE TABLE execution_tokens (
    id VARCHAR(255) PRIMARY KEY,
    process_instance_id VARCHAR(255) NOT NULL,
    node_id VARCHAR(255) NOT NULL,
    parent_token_id VARCHAR(255),
    state VARCHAR(50) NOT NULL,
    variables JSONB,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    FOREIGN KEY (process_instance_id) REFERENCES process_instances(id),
    FOREIGN KEY (parent_token_id) REFERENCES execution_tokens(id)
);

-- User Tasks
CREATE TABLE user_tasks (
    id VARCHAR(255) PRIMARY KEY,
    process_instance_id VARCHAR(255) NOT NULL,
    node_id VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    assignee VARCHAR(255),
    candidate_users TEXT[],
    candidate_groups TEXT[],
    state VARCHAR(50) NOT NULL,
    form_data JSONB,
    due_date TIMESTAMP,
    created_at TIMESTAMP NOT NULL,
    claimed_at TIMESTAMP,
    completed_at TIMESTAMP,
    FOREIGN KEY (process_instance_id) REFERENCES process_instances(id)
);

-- Timer Jobs
CREATE TABLE timer_jobs (
    id VARCHAR(255) PRIMARY KEY,
    process_instance_id VARCHAR(255) NOT NULL,
    token_id VARCHAR(255) NOT NULL,
    node_id VARCHAR(255) NOT NULL,
    due_date TIMESTAMP NOT NULL,
    state VARCHAR(50) NOT NULL,
    created_at TIMESTAMP NOT NULL,
    FOREIGN KEY (process_instance_id) REFERENCES process_instances(id),
    FOREIGN KEY (token_id) REFERENCES execution_tokens(id)
);

-- Message Subscriptions
CREATE TABLE message_subscriptions (
    id VARCHAR(255) PRIMARY KEY,
    process_instance_id VARCHAR(255) NOT NULL,
    token_id VARCHAR(255) NOT NULL,
    message_name VARCHAR(255) NOT NULL,
    correlation_key VARCHAR(255),
    created_at TIMESTAMP NOT NULL,
    FOREIGN KEY (process_instance_id) REFERENCES process_instances(id),
    FOREIGN KEY (token_id) REFERENCES execution_tokens(id)
);

-- History
CREATE TABLE history_events (
    id VARCHAR(255) PRIMARY KEY,
    process_instance_id VARCHAR(255) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    node_id VARCHAR(255),
    timestamp TIMESTAMP NOT NULL,
    data JSONB,
    FOREIGN KEY (process_instance_id) REFERENCES process_instances(id)
);

-- Indexes
CREATE INDEX idx_process_instances_state ON process_instances(state);
CREATE INDEX idx_execution_tokens_process ON execution_tokens(process_instance_id);
CREATE INDEX idx_execution_tokens_state ON execution_tokens(state);
CREATE INDEX idx_user_tasks_assignee ON user_tasks(assignee);
CREATE INDEX idx_user_tasks_state ON user_tasks(state);
CREATE INDEX idx_timer_jobs_due_date ON timer_jobs(due_date) WHERE state = 'PENDING';
CREATE INDEX idx_message_subscriptions_name ON message_subscriptions(message_name);
CREATE INDEX idx_history_events_process ON history_events(process_instance_id);
```

### State Store Implementation

```kotlin
interface StateStore {
    fun saveProcessInstance(instance: ProcessInstance)
    fun getProcessInstance(id: String): ProcessInstance?
    fun updateProcessInstanceState(id: String, state: ProcessInstanceState)
    
    fun saveToken(token: ExecutionToken)
    fun getToken(id: String): ExecutionToken?
    fun getActiveTokens(processInstanceId: String): List<ExecutionToken>
    fun updateTokenState(id: String, state: TokenState)
    fun completeToken(id: String)
    
    fun saveUserTask(task: UserTask)
    fun getUserTask(id: String): UserTask?
    fun getUserTasksByAssignee(assignee: String): List<UserTask>
    fun claimUserTask(id: String, userId: String)
    fun completeUserTask(id: String, formData: Map<String, Any>)
    
    fun saveTimerJob(job: TimerJob)
    fun getDueTimerJobs(now: Instant): List<TimerJob>
    fun completeTimerJob(id: String)
    
    fun saveMessageSubscription(subscription: MessageSubscription)
    fun getMessageSubscriptions(messageName: String): List<MessageSubscription>
    fun deleteMessageSubscription(id: String)
    
    fun saveHistoryEvent(event: HistoryEvent)
    fun getHistoryEvents(processInstanceId: String): List<HistoryEvent>
}

class PostgresStateStore(
    private val dataSource: DataSource
) : StateStore {
    
    override fun saveProcessInstance(instance: ProcessInstance) {
        dataSource.connection.use { conn ->
            conn.prepareStatement("""
                INSERT INTO process_instances 
                (id, process_definition_id, business_key, state, variables, started_at)
                VALUES (?, ?, ?, ?, ?::jsonb, ?)
            """).use { stmt ->
                stmt.setString(1, instance.id)
                stmt.setString(2, instance.processDefinitionId)
                stmt.setString(3, instance.businessKey)
                stmt.setString(4, instance.state.name)
                stmt.setString(5, objectMapper.writeValueAsString(instance.variables))
                stmt.setTimestamp(6, Timestamp.from(instance.startedAt))
                stmt.executeUpdate()
            }
        }
    }
    
    override fun saveToken(token: ExecutionToken) {
        dataSource.connection.use { conn ->
            conn.prepareStatement("""
                INSERT INTO execution_tokens 
                (id, process_instance_id, node_id, parent_token_id, state, variables, created_at, updated_at)
                VALUES (?, ?, ?, ?, ?, ?::jsonb, ?, ?)
                ON CONFLICT (id) DO UPDATE SET
                    state = EXCLUDED.state,
                    variables = EXCLUDED.variables,
                    updated_at = EXCLUDED.updated_at
            """).use { stmt ->
                stmt.setString(1, token.id)
                stmt.setString(2, token.processInstanceId)
                stmt.setString(3, token.nodeId)
                stmt.setString(4, token.parentTokenId)
                stmt.setString(5, token.state.name)
                stmt.setString(6, objectMapper.writeValueAsString(token.variables))
                stmt.setTimestamp(7, Timestamp.from(token.createdAt))
                stmt.setTimestamp(8, Timestamp.from(token.updatedAt))
                stmt.executeUpdate()
            }
        }
    }
    
    // Additional methods...
}
```

## Scalability Patterns

### Horizontal Scaling

**Job Queue Pattern:**

```kotlin
class JobQueueExecutionService(
    private val jobQueue: JobQueue,
    private val stateStore: StateStore
) {
    
    fun startProcessInstance(processDefinitionId: String, variables: Map<String, Any>): String {
        val instance = ProcessInstance(
            id = UUID.randomUUID().toString(),
            processDefinitionId = processDefinitionId,
            state = ProcessInstanceState.CREATED,
            variables = variables,
            startedAt = Instant.now()
        )
        
        stateStore.saveProcessInstance(instance)
        
        // Enqueue job for async execution
        jobQueue.enqueue(StartProcessJob(instance.id))
        
        return instance.id
    }
    
    @JobHandler
    fun handleStartProcessJob(job: StartProcessJob) {
        val instance = stateStore.getProcessInstance(job.processInstanceId)
            ?: throw IllegalStateException("Process instance not found")
        
        // Find start event and create initial token
        val startNode = processRepository.getStartNode(instance.processDefinitionId)
        val token = ExecutionToken(
            id = UUID.randomUUID().toString(),
            processInstanceId = instance.id,
            nodeId = startNode.id,
            parentTokenId = null,
            state = TokenState.ACTIVE,
            variables = instance.variables,
            createdAt = Instant.now(),
            updatedAt = Instant.now()
        )
        
        stateStore.saveToken(token)
        stateStore.updateProcessInstanceState(instance.id, ProcessInstanceState.RUNNING)
        
        // Enqueue execution job
        jobQueue.enqueue(ExecuteTokenJob(token.id))
    }
    
    @JobHandler
    fun handleExecuteTokenJob(job: ExecuteTokenJob) {
        val token = stateStore.getToken(job.tokenId)
            ?: throw IllegalStateException("Token not found")
        
        executeToken(token)
    }
}
```

### Partitioning Strategy

**Tenant-Based Partitioning:**

```kotlin
class PartitionedStateStore(
    private val partitions: Map<String, StateStore>
) : StateStore {
    
    private fun getPartition(processInstanceId: String): StateStore {
        val tenantId = extractTenantId(processInstanceId)
        return partitions[tenantId] 
            ?: throw IllegalStateException("No partition for tenant: $tenantId")
    }
    
    override fun saveProcessInstance(instance: ProcessInstance) {
        getPartition(instance.id).saveProcessInstance(instance)
    }
    
    // Delegate all methods to appropriate partition...
}
```

## Best Practices

1. **Idempotent Operations**: All node executions should be idempotent
2. **Transactional Boundaries**: Use database transactions for state changes
3. **Async Processing**: Use job queues for long-running operations
4. **Monitoring**: Instrument all operations with metrics and tracing
5. **Error Handling**: Implement retry logic and dead letter queues
6. **State Snapshots**: Periodically snapshot process state for recovery
7. **Cleanup**: Archive completed instances to prevent database bloat

## Resources

- [Temporal Architecture](https://docs.temporal.io/clusters)
- [Camunda Architecture](https://docs.camunda.org/manual/latest/introduction/architecture/)
- [Workflow Patterns](http://www.workflowpatterns.com/)

## Next Steps

- Review [State Persistence and Recovery](./state-persistence-recovery.md)
- Explore [Workflow Monitoring](./workflow-monitoring.md)
- Learn about [Human Task Management](./human-task-management.md)
