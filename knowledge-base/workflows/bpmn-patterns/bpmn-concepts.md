# BPMN 2.0 Concepts

## Introduction

Business Process Model and Notation (BPMN) 2.0 is the industry standard for modeling business processes. It provides a graphical notation that is easy to understand by all business stakeholders while being precise enough for technical implementation. This guide covers the core BPMN concepts essential for designing workflow-driven applications.

## Core Elements

### Process Models

A **process model** represents a sequence of activities that accomplish a business goal. In BPMN, processes are contained within pools and can be subdivided into lanes.

**Key Characteristics:**

- **Start Event**: Every process must have at least one start event
- **End Event**: Every process must have at least one end event
- **Flow**: Activities are connected by sequence flows showing execution order
- **Pools and Lanes**: Organize activities by participants or roles

**Example Process Structure:**

```
[Start Event] → [Task 1] → [Gateway] → [Task 2] → [End Event]
```

### Tasks

Tasks represent work that needs to be performed. BPMN 2.0 defines several task types:

#### User Task

Work performed by a human participant.

**Characteristics:**

- Requires human interaction
- Can have forms for data input
- Supports assignment strategies (user, group, role)
- Can be claimed, delegated, or escalated

**Use Cases:**

- Approval workflows
- Data entry forms
- Review processes
- Manual verification

#### Service Task

Automated work performed by a system or service.

**Characteristics:**

- No human interaction required
- Executes programmatically
- Can call external services (REST, SOAP, gRPC)
- Supports retry and error handling

**Use Cases:**

- API calls
- Database operations
- Email notifications
- File processing

#### Script Task

Executes a script in a specified language.

**Characteristics:**

- Runs inline code
- Supports multiple scripting languages (JavaScript, Groovy, Python)
- Has access to process variables
- Executes synchronously

**Use Cases:**

- Data transformation
- Simple calculations
- Variable manipulation
- Conditional logic

#### Business Rule Task

Evaluates business rules using a rules engine.

**Characteristics:**

- Integrates with DMN (Decision Model and Notation)
- Separates business logic from process flow
- Supports complex decision tables
- Enables business user rule management

**Use Cases:**

- Pricing calculations
- Eligibility checks
- Risk assessment
- Policy evaluation

#### Send/Receive Tasks

Handle message exchange between processes.

**Characteristics:**

- **Send Task**: Sends a message to an external participant
- **Receive Task**: Waits for a message from an external participant
- Supports asynchronous communication
- Can correlate messages to process instances

**Use Cases:**

- Inter-process communication
- External system integration
- Event-driven workflows
- Asynchronous notifications

### Gateways

Gateways control the flow of execution by splitting or merging paths.

#### Exclusive Gateway (XOR)

Routes the flow to exactly one outgoing path based on conditions.

**Characteristics:**

- Evaluates conditions in order
- First true condition wins
- Requires a default path
- Most commonly used gateway

**Symbol:** Diamond with an "X"

**Example:**

```
[Task] → <XOR Gateway>
              ├─[amount > 1000]→ [Manager Approval]
              ├─[amount > 100]→ [Supervisor Approval]
              └─[default]→ [Auto Approve]
```

#### Parallel Gateway (AND)

Splits flow into multiple concurrent paths or synchronizes multiple paths.

**Characteristics:**

- **Split**: Creates parallel execution paths
- **Join**: Waits for all incoming paths to complete
- No conditions evaluated
- All paths execute simultaneously

**Symbol:** Diamond with a "+"

**Example:**

```
[Order Received] → <AND Split>
                      ├→ [Check Inventory]
                      ├→ [Verify Payment]
                      └→ [Calculate Shipping]
                   → <AND Join> → [Ship Order]
```

#### Inclusive Gateway (OR)

Routes flow to one or more outgoing paths based on conditions.

**Characteristics:**

- Evaluates all conditions
- Multiple paths can be true
- At least one path must be taken
- Join waits for all active paths

**Symbol:** Diamond with an "O"

**Example:**

```
[Application] → <OR Gateway>
                   ├─[credit_check_required]→ [Credit Check]
                   ├─[background_check_required]→ [Background Check]
                   └─[reference_check_required]→ [Reference Check]
                → <OR Join> → [Final Decision]
```

#### Event-Based Gateway

Routes flow based on which event occurs first.

**Characteristics:**

- Waits for one of multiple events
- First event to occur determines the path
- Other events are discarded
- Used for timeout patterns

**Symbol:** Diamond with a pentagon inside

**Example:**

```
[Wait for Response] → <Event Gateway>
                         ├→ [Message Received] → [Process Response]
                         └→ [Timer (2 days)] → [Send Reminder]
```

### Events

Events represent something that happens during process execution.

#### Start Events

Trigger the beginning of a process.

**Types:**

- **None Start Event**: Manual or programmatic start
- **Timer Start Event**: Scheduled start (cron, interval)
- **Message Start Event**: Started by receiving a message
- **Signal Start Event**: Started by a broadcast signal
- **Conditional Start Event**: Started when a condition becomes true

**Example:**

```kotlin
// Timer Start Event - Daily at 9 AM
@Scheduled(cron = "0 0 9 * * *")
fun startDailyReport() {
    workflowEngine.startProcess("daily-report")
}
```

#### Intermediate Events

Occur during process execution.

**Types:**

- **Timer Intermediate Event**: Wait for a duration or until a date
- **Message Intermediate Event**: Wait for or send a message
- **Signal Intermediate Event**: Wait for or broadcast a signal
- **Conditional Intermediate Event**: Wait for a condition
- **Link Intermediate Event**: Navigate to another part of the process

**Catching vs Throwing:**

- **Catching**: Waits for the event to occur (pause execution)
- **Throwing**: Triggers the event (continues execution)

**Example:**

```kotlin
// Timer Intermediate Event - Wait 2 days
workflowEngine.waitForDuration(
    processInstanceId = processId,
    duration = Duration.ofDays(2)
)
```

#### End Events

Terminate a process or subprocess.

**Types:**

- **None End Event**: Normal completion
- **Terminate End Event**: Immediately ends all active paths
- **Message End Event**: Sends a message before ending
- **Error End Event**: Ends with an error (triggers error handling)
- **Escalation End Event**: Escalates to a parent process
- **Cancel End Event**: Cancels a transaction
- **Compensation End Event**: Triggers compensation

**Example:**

```kotlin
// Error End Event
throw BpmnError("PAYMENT_FAILED", "Payment processing failed")
```

### Subprocesses

Subprocesses encapsulate a set of activities within a process.

#### Embedded Subprocess

A subprocess that is part of the parent process.

**Characteristics:**

- Shares the same process instance
- Can access parent variables
- Useful for grouping related activities
- Can have boundary events

**Example:**

```
[Start] → [Subprocess: Order Fulfillment]
            ├→ [Check Inventory]
            ├→ [Reserve Items]
            └→ [Generate Packing List]
        → [Ship Order] → [End]
```

#### Call Activity

Calls an independent, reusable process.

**Characteristics:**

- Separate process instance
- Reusable across multiple processes
- Can pass variables in/out
- Supports versioning

**Example:**

```kotlin
// Call Activity - Reusable Credit Check
val creditCheckResult = workflowEngine.callActivity(
    processDefinitionKey = "credit-check",
    variables = mapOf("customerId" to customerId)
)
```

#### Event Subprocess

A subprocess triggered by an event.

**Characteristics:**

- Triggered by start events (timer, message, error, escalation)
- Can be interrupting or non-interrupting
- Used for exception handling and parallel flows

**Types:**

- **Interrupting**: Cancels the main process flow
- **Non-Interrupting**: Runs in parallel with the main flow

**Example:**

```
[Main Process]
  └─[Event Subprocess: Error Handler] (triggered by error event)
      └→ [Log Error] → [Notify Admin] → [End]
```

#### Transaction Subprocess

A subprocess that supports compensation and rollback.

**Characteristics:**

- All-or-nothing execution
- Supports compensation handlers
- Can be cancelled
- Used for distributed transactions

**Example:**

```
[Transaction: Book Travel]
  ├→ [Book Flight] (compensation: Cancel Flight)
  ├→ [Book Hotel] (compensation: Cancel Hotel)
  └→ [Book Car] (compensation: Cancel Car)
```

## Advanced Concepts

### Boundary Events

Events attached to activities that can interrupt or run in parallel.

**Types:**

- **Timer Boundary Event**: Timeout handling
- **Error Boundary Event**: Error handling
- **Message Boundary Event**: External interruption
- **Signal Boundary Event**: Broadcast interruption
- **Escalation Boundary Event**: Escalation handling
- **Conditional Boundary Event**: Condition-based interruption

**Interrupting vs Non-Interrupting:**

- **Interrupting**: Cancels the activity (solid border)
- **Non-Interrupting**: Runs in parallel (dashed border)

**Example:**

```kotlin
// Timer Boundary Event - SLA timeout
@BoundaryEvent(
    attachedTo = "user-task-approval",
    type = BoundaryEventType.TIMER,
    interrupting = false
)
fun handleSlaTimeout(processInstanceId: String) {
    notificationService.sendEscalation(processInstanceId)
}
```

### Multi-Instance Activities

Execute an activity multiple times (loop).

**Types:**

- **Sequential Multi-Instance**: Execute one at a time
- **Parallel Multi-Instance**: Execute all simultaneously

**Characteristics:**

- Iterate over a collection
- Can have completion conditions
- Supports loop cardinality
- Useful for batch processing

**Example:**

```kotlin
// Parallel Multi-Instance - Process all items
@MultiInstance(
    collection = "orderItems",
    elementVariable = "item",
    parallel = true
)
fun processOrderItem(item: OrderItem) {
    inventoryService.reserveItem(item)
}
```

### Compensation

Undo completed work when a process fails or is cancelled.

**Characteristics:**

- Defined using compensation handlers
- Triggered by compensation events
- Executes in reverse order
- Used for saga patterns

**Example:**

```kotlin
// Compensation Handler
@CompensationHandler(activityId = "reserve-inventory")
fun compensateInventoryReservation(orderId: String) {
    inventoryService.releaseReservation(orderId)
}

// Trigger Compensation
workflowEngine.triggerCompensation(processInstanceId)
```

## Best Practices

### Process Design

1. **Keep It Simple**: Start with the happy path, add exceptions later
2. **Use Meaningful Names**: Activity names should be verb-noun (e.g., "Approve Request")
3. **Limit Complexity**: Avoid deeply nested subprocesses
4. **Model for Humans**: BPMN should be readable by business stakeholders
5. **Version Your Processes**: Use semantic versioning for process definitions

### Gateway Usage

1. **Prefer Exclusive Gateways**: Use XOR for most branching scenarios
2. **Avoid Gateway Chains**: Combine conditions when possible
3. **Always Have a Default Path**: Prevent stuck processes
4. **Use Parallel Gateways for Independence**: Only when tasks are truly independent

### Event Handling

1. **Use Boundary Events for Timeouts**: Better than polling
2. **Prefer Message Events for Integration**: Loose coupling with external systems
3. **Use Error Events for Business Errors**: Not technical exceptions
4. **Signal Events for Broadcasting**: When multiple processes need to react

### Subprocess Guidelines

1. **Use Embedded Subprocesses for Grouping**: Visual organization
2. **Use Call Activities for Reusability**: Shared logic across processes
3. **Use Event Subprocesses for Exception Handling**: Clean error handling
4. **Use Transaction Subprocesses for Compensation**: Distributed transactions

## Common Patterns

### Approval Workflow

```
[Start] → [Submit Request] → [Manager Approval]
            → <XOR Gateway>
                ├─[approved]→ [Process Request] → [End]
                └─[rejected]→ [Notify Requester] → [End]
```

### Parallel Processing with Synchronization

```
[Start] → <AND Split>
            ├→ [Task A]
            ├→ [Task B]
            └→ [Task C]
        → <AND Join> → [Aggregate Results] → [End]
```

### Timeout with Escalation

```
[User Task: Approval]
  └─[Timer Boundary Event: 2 days] → [Escalate to Manager]
```

### Error Handling with Retry

```
[Service Task: API Call]
  └─[Error Boundary Event] → [Wait 1 minute] → [Retry API Call]
```

## Kotlin Implementation Example

```kotlin
// BPMN Process Definition
@ProcessDefinition(key = "order-fulfillment", version = 1)
class OrderFulfillmentProcess {
    
    @StartEvent
    fun start(@Variable orderId: String): Map<String, Any> {
        return mapOf("orderId" to orderId, "status" to "STARTED")
    }
    
    @ServiceTask(id = "validate-order")
    fun validateOrder(@Variable orderId: String): Boolean {
        return orderService.validate(orderId)
    }
    
    @ExclusiveGateway(id = "check-validation")
    fun checkValidation(@Variable validationResult: Boolean): String {
        return if (validationResult) "valid" else "invalid"
    }
    
    @UserTask(
        id = "approve-order",
        assignee = "\${orderApprover}",
        candidateGroups = ["managers"]
    )
    fun approveOrder(): String {
        // User task - waits for human interaction
        return "pending"
    }
    
    @BoundaryEvent(
        attachedTo = "approve-order",
        type = BoundaryEventType.TIMER,
        timerDuration = "PT48H",
        interrupting = false
    )
    fun handleApprovalTimeout(@Variable orderId: String) {
        notificationService.sendEscalation(orderId, "Approval timeout")
    }
    
    @ServiceTask(id = "process-payment")
    fun processPayment(@Variable orderId: String): PaymentResult {
        return paymentService.process(orderId)
    }
    
    @ErrorBoundaryEvent(
        attachedTo = "process-payment",
        errorCode = "PAYMENT_FAILED"
    )
    fun handlePaymentError(@Variable orderId: String) {
        orderService.markAsFailed(orderId)
    }
    
    @EndEvent
    fun end(@Variable orderId: String) {
        orderService.complete(orderId)
    }
}
```

## Resources

- [BPMN 2.0 Specification](https://www.omg.org/spec/BPMN/2.0/)
- [Camunda BPMN Tutorial](https://camunda.com/bpmn/)
- [BPMN Best Practices](https://camunda.com/best-practices/modeling-beyond-the-happy-path/)
- [Workflow Patterns](http://www.workflowpatterns.com/)

## Next Steps

- Explore [JSON Workflow Schema](./json-workflow-schema.md) for defining workflows programmatically
- Learn about [Workflow Node Types](./workflow-node-types.md) for implementation details
- Review [Execution Engine Architecture](./execution-engine-architecture.md) for building workflow engines
