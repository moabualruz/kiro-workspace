# Workflow Node Types

## Introduction

This document provides detailed specifications for all workflow node types supported in the JSON workflow definition language. Each node type has specific properties, behaviors, and implementation patterns.

## Event Nodes

### Start Events

Start events initiate workflow instances.

#### None Start Event

Manual or programmatic workflow start.

**JSON Definition:**

```json
{
  "id": "start",
  "type": "startEvent",
  "name": "Process Started",
  "properties": {
    "trigger": "none"
  }
}
```

**Kotlin Implementation:**

```kotlin
@StartEvent(id = "start")
fun startProcess(@Variable orderId: String): Map<String, Any> {
    return mapOf(
        "orderId" to orderId,
        "startTime" to Instant.now(),
        "status" to "STARTED"
    )
}
```

#### Timer Start Event

Scheduled workflow start using cron expressions or intervals.

**JSON Definition:**

```json
{
  "id": "start-daily",
  "type": "startEvent",
  "name": "Daily Report Generation",
  "properties": {
    "trigger": "timer",
    "timerType": "cycle",
    "timerValue": "0 0 9 * * *"
  }
}
```

**Kotlin Implementation:**

```kotlin
@StartEvent(id = "start-daily")
@Scheduled(cron = "0 0 9 * * *")
fun startDailyReport() {
    val processVariables = mapOf(
        "reportDate" to LocalDate.now(),
        "reportType" to "DAILY"
    )
    workflowEngine.startProcess("daily-report", processVariables)
}
```

**Timer Types:**

- `cycle`: Recurring (cron expression)
- `duration`: Start after a delay (ISO 8601 duration)
- `date`: Start at a specific date/time

#### Message Start Event

Started by receiving a message.

**JSON Definition:**

```json
{
  "id": "start-on-order",
  "type": "startEvent",
  "name": "Order Received",
  "properties": {
    "trigger": "message",
    "messageName": "OrderCreated",
    "correlationKey": "${orderId}"
  }
}
```

**Kotlin Implementation:**

```kotlin
@StartEvent(id = "start-on-order")
@MessageEventSubscription(messageName = "OrderCreated")
fun startOnOrderCreated(@Payload message: OrderCreatedMessage): Map<String, Any> {
    return mapOf(
        "orderId" to message.orderId,
        "customerId" to message.customerId,
        "totalAmount" to message.totalAmount
    )
}
```

### End Events

End events terminate workflow instances.

#### None End Event

Normal workflow completion.

**JSON Definition:**

```json
{
  "id": "end-success",
  "type": "endEvent",
  "name": "Process Completed",
  "properties": {
    "result": "success"
  }
}
```

**Kotlin Implementation:**

```kotlin
@EndEvent(id = "end-success")
fun completeProcess(@Variable orderId: String) {
    orderService.markAsCompleted(orderId)
    logger.info("Order $orderId completed successfully")
}
```

#### Error End Event

Ends with an error, triggering error handling.

**JSON Definition:**

```json
{
  "id": "end-error",
  "type": "endEvent",
  "name": "Payment Failed",
  "properties": {
    "result": "error",
    "errorCode": "PAYMENT_FAILED",
    "errorMessage": "Payment processing failed"
  }
}
```

**Kotlin Implementation:**

```kotlin
@EndEvent(id = "end-error")
fun endWithError(@Variable orderId: String, @Variable errorMessage: String) {
    throw BpmnError("PAYMENT_FAILED", errorMessage)
}
```

### Intermediate Events

Events that occur during workflow execution.

#### Timer Intermediate Event

Waits for a duration or until a date.

**JSON Definition:**

```json
{
  "id": "wait-2-days",
  "type": "timerIntermediateEvent",
  "name": "Wait 2 Days",
  "properties": {
    "timerType": "duration",
    "timerValue": "P2D"
  }
}
```

**Kotlin Implementation:**

```kotlin
@IntermediateEvent(id = "wait-2-days", type = EventType.TIMER)
fun waitTwoDays() {
    // Engine handles the wait automatically
    // Execution resumes after 2 days
}
```

#### Message Intermediate Event (Catching)

Waits for a message.

**JSON Definition:**

```json
{
  "id": "wait-payment-confirmation",
  "type": "messageIntermediateEvent",
  "name": "Wait for Payment",
  "properties": {
    "direction": "catching",
    "messageName": "PaymentConfirmed",
    "correlationKey": "${orderId}"
  }
}
```

**Kotlin Implementation:**

```kotlin
@IntermediateEvent(id = "wait-payment-confirmation", type = EventType.MESSAGE)
@MessageEventSubscription(messageName = "PaymentConfirmed")
fun waitForPaymentConfirmation(@Payload payment: PaymentConfirmation) {
    // Message received, continue execution
    execution.setVariable("paymentId", payment.paymentId)
    execution.setVariable("paymentStatus", payment.status)
}
```

#### Message Intermediate Event (Throwing)

Sends a message.

**JSON Definition:**

```json
{
  "id": "send-notification",
  "type": "messageIntermediateEvent",
  "name": "Send Notification",
  "properties": {
    "direction": "throwing",
    "messageName": "OrderApproved",
    "messagePayload": {
      "orderId": "${orderId}",
      "approvedBy": "${approver}",
      "approvedAt": "${now()}"
    }
  }
}
```

**Kotlin Implementation:**

```kotlin
@IntermediateEvent(id = "send-notification", type = EventType.MESSAGE)
fun sendNotification(@Variable orderId: String, @Variable approver: String) {
    val message = OrderApprovedMessage(
        orderId = orderId,
        approvedBy = approver,
        approvedAt = Instant.now()
    )
    messagePublisher.publish("OrderApproved", message)
}
```

## Task Nodes

### User Task

Work performed by a human.

**JSON Definition:**

```json
{
  "id": "approve-request",
  "type": "userTask",
  "name": "Approve Request",
  "properties": {
    "assignee": "${requestApprover}",
    "candidateUsers": ["user1", "user2"],
    "candidateGroups": ["managers", "supervisors"],
    "dueDate": "${startTime + duration('P3D')}",
    "priority": "high",
    "formKey": "request-approval-form",
    "formFields": [
      {
        "id": "decision",
        "type": "enum",
        "label": "Decision",
        "options": ["approve", "reject", "request_more_info"],
        "required": true
      },
      {
        "id": "comments",
        "type": "text",
        "label": "Comments",
        "multiline": true,
        "maxLength": 500
      }
    ]
  },
  "input": {
    "requestId": "${requestId}",
    "requester": "${requester}",
    "amount": "${amount}"
  },
  "output": {
    "approved": "${formData.decision == 'approve'}",
    "comments": "${formData.comments}",
    "approvedBy": "${currentUser.id}",
    "approvedAt": "${now()}"
  }
}
```

**Kotlin Implementation:**

```kotlin
@UserTask(
    id = "approve-request",
    assignee = "\${requestApprover}",
    candidateGroups = ["managers", "supervisors"]
)
class ApproveRequestTask {
    
    fun onCreate(task: Task) {
        // Set task properties
        task.dueDate = Date.from(Instant.now().plus(Duration.ofDays(3)))
        task.priority = TaskPriority.HIGH
        
        // Set form variables
        task.setVariable("requestId", execution.getVariable("requestId"))
        task.setVariable("amount", execution.getVariable("amount"))
    }
    
    fun onComplete(task: Task) {
        // Extract form data
        val decision = task.getVariable("decision") as String
        val comments = task.getVariable("comments") as String?
        
        // Set process variables
        execution.setVariable("approved", decision == "approve")
        execution.setVariable("comments", comments)
        execution.setVariable("approvedBy", task.assignee)
        execution.setVariable("approvedAt", Instant.now())
    }
}
```

**Assignment Strategies:**

- `assignee`: Assign to a specific user
- `candidateUsers`: Pool of users who can claim the task
- `candidateGroups`: Groups whose members can claim the task
- `expression`: Dynamic assignment using expressions

### Service Task

Automated work performed by a service.

#### HTTP Service Task

**JSON Definition:**

```json
{
  "id": "call-payment-api",
  "type": "serviceTask",
  "name": "Process Payment",
  "properties": {
    "implementation": "http",
    "method": "POST",
    "url": "https://api.payment.com/v1/charges",
    "headers": {
      "Content-Type": "application/json",
      "Authorization": "Bearer ${apiToken}",
      "Idempotency-Key": "${orderId}"
    },
    "body": {
      "amount": "${totalAmount}",
      "currency": "USD",
      "customerId": "${customerId}",
      "orderId": "${orderId}"
    },
    "timeout": "PT30S",
    "retry": {
      "maxAttempts": 3,
      "backoff": "exponential",
      "initialDelay": "PT5S",
      "maxDelay": "PT1M",
      "retryableStatusCodes": [408, 429, 500, 502, 503, 504]
    }
  },
  "output": {
    "paymentId": "${response.id}",
    "paymentStatus": "${response.status}",
    "transactionId": "${response.transactionId}"
  }
}
```

**Kotlin Implementation:**

```kotlin
@ServiceTask(id = "call-payment-api", implementation = "http")
class PaymentServiceTask(
    private val httpClient: HttpClient,
    private val retryPolicy: RetryPolicy
) {
    
    fun execute(execution: DelegateExecution) {
        val request = HttpRequest.newBuilder()
            .uri(URI.create("https://api.payment.com/v1/charges"))
            .header("Content-Type", "application/json")
            .header("Authorization", "Bearer ${getApiToken()}")
            .header("Idempotency-Key", execution.getVariable("orderId") as String)
            .POST(HttpRequest.BodyPublishers.ofString(buildRequestBody(execution)))
            .timeout(Duration.ofSeconds(30))
            .build()
        
        val response = retryPolicy.execute {
            httpClient.send(request, HttpResponse.BodyHandlers.ofString())
        }
        
        if (response.statusCode() == 200) {
            val paymentResponse = objectMapper.readValue(response.body(), PaymentResponse::class.java)
            execution.setVariable("paymentId", paymentResponse.id)
            execution.setVariable("paymentStatus", paymentResponse.status)
            execution.setVariable("transactionId", paymentResponse.transactionId)
        } else {
            throw BpmnError("PAYMENT_FAILED", "Payment API returned ${response.statusCode()}")
        }
    }
    
    private fun buildRequestBody(execution: DelegateExecution): String {
        val body = mapOf(
            "amount" to execution.getVariable("totalAmount"),
            "currency" to "USD",
            "customerId" to execution.getVariable("customerId"),
            "orderId" to execution.getVariable("orderId")
        )
        return objectMapper.writeValueAsString(body)
    }
}
```

#### Delegate Service Task

**JSON Definition:**

```json
{
  "id": "validate-order",
  "type": "serviceTask",
  "name": "Validate Order",
  "properties": {
    "implementation": "delegate",
    "class": "com.example.workflow.ValidateOrderDelegate"
  }
}
```

**Kotlin Implementation:**

```kotlin
@Component("validateOrderDelegate")
class ValidateOrderDelegate(
    private val orderService: OrderService
) : JavaDelegate {
    
    override fun execute(execution: DelegateExecution) {
        val orderId = execution.getVariable("orderId") as String
        
        try {
            val validationResult = orderService.validate(orderId)
            
            execution.setVariable("validationResult", validationResult.isValid)
            execution.setVariable("validationErrors", validationResult.errors)
            
            if (!validationResult.isValid) {
                logger.warn("Order $orderId validation failed: ${validationResult.errors}")
            }
        } catch (e: Exception) {
            logger.error("Error validating order $orderId", e)
            throw BpmnError("VALIDATION_ERROR", "Failed to validate order: ${e.message}")
        }
    }
}
```

### Script Task

Executes inline code.

**JSON Definition:**

```json
{
  "id": "calculate-total",
  "type": "scriptTask",
  "name": "Calculate Total",
  "properties": {
    "language": "kotlin",
    "script": "val items = execution.getVariable(\"items\") as List<OrderItem>\nval total = items.sumOf { it.price * it.quantity }\nexecution.setVariable(\"totalAmount\", total)",
    "resultVariable": "totalAmount"
  }
}
```

**Kotlin Implementation:**

```kotlin
@ScriptTask(id = "calculate-total", language = "kotlin")
fun calculateTotal(execution: DelegateExecution) {
    val items = execution.getVariable("items") as List<OrderItem>
    val total = items.sumOf { it.price * it.quantity }
    execution.setVariable("totalAmount", total)
}
```

### Business Rule Task

Evaluates business rules using DMN.

**JSON Definition:**

```json
{
  "id": "evaluate-loan-eligibility",
  "type": "businessRuleTask",
  "name": "Evaluate Loan Eligibility",
  "properties": {
    "decisionRef": "loan-eligibility",
    "decisionVersion": "1.0",
    "resultVariable": "eligibilityResult"
  },
  "input": {
    "creditScore": "${applicant.creditScore}",
    "annualIncome": "${applicant.annualIncome}",
    "existingDebt": "${applicant.totalDebt}",
    "loanAmount": "${requestedAmount}"
  },
  "output": {
    "eligible": "${result.eligible}",
    "maxLoanAmount": "${result.maxAmount}",
    "interestRate": "${result.rate}",
    "reason": "${result.reason}"
  }
}
```

**Kotlin Implementation:**

```kotlin
@BusinessRuleTask(id = "evaluate-loan-eligibility", decisionRef = "loan-eligibility")
class LoanEligibilityTask(
    private val dmnEngine: DmnEngine
) {
    
    fun execute(execution: DelegateExecution) {
        val variables = mapOf(
            "creditScore" to execution.getVariable("applicant.creditScore"),
            "annualIncome" to execution.getVariable("applicant.annualIncome"),
            "existingDebt" to execution.getVariable("applicant.totalDebt"),
            "loanAmount" to execution.getVariable("requestedAmount")
        )
        
        val result = dmnEngine.evaluateDecision("loan-eligibility", variables)
        
        execution.setVariable("eligible", result.getSingleEntry<Boolean>("eligible"))
        execution.setVariable("maxLoanAmount", result.getSingleEntry<BigDecimal>("maxAmount"))
        execution.setVariable("interestRate", result.getSingleEntry<BigDecimal>("rate"))
        execution.setVariable("reason", result.getSingleEntry<String>("reason"))
    }
}
```

## Gateway Nodes

### Exclusive Gateway (XOR)

Routes to exactly one path.

**JSON Definition:**

```json
{
  "id": "check-amount",
  "type": "exclusiveGateway",
  "name": "Check Amount",
  "properties": {
    "default": "edge-low"
  }
}
```

**Outgoing Edges:**

```json
[
  {
    "id": "edge-high",
    "source": "check-amount",
    "target": "manager-approval",
    "condition": "${totalAmount > 10000}",
    "name": "High Value",
    "priority": 1
  },
  {
    "id": "edge-medium",
    "source": "check-amount",
    "target": "supervisor-approval",
    "condition": "${totalAmount > 1000}",
    "name": "Medium Value",
    "priority": 2
  },
  {
    "id": "edge-low",
    "source": "check-amount",
    "target": "auto-approve",
    "name": "Low Value"
  }
]
```

**Kotlin Implementation:**

```kotlin
// Exclusive gateways are handled by the engine based on edge conditions
// No explicit implementation needed
```

### Parallel Gateway (AND)

Splits or joins parallel paths.

**JSON Definition (Split):**

```json
{
  "id": "parallel-split",
  "type": "parallelGateway",
  "name": "Process in Parallel",
  "properties": {
    "direction": "diverging"
  }
}
```

**JSON Definition (Join):**

```json
{
  "id": "parallel-join",
  "type": "parallelGateway",
  "name": "Wait for All",
  "properties": {
    "direction": "converging"
  }
}
```

**Kotlin Implementation:**

```kotlin
// Parallel gateways are handled by the engine
// Split: Creates parallel execution tokens
// Join: Waits for all incoming tokens before continuing
```

### Inclusive Gateway (OR)

Routes to one or more paths.

**JSON Definition:**

```json
{
  "id": "check-requirements",
  "type": "inclusiveGateway",
  "name": "Check Requirements",
  "properties": {
    "direction": "diverging"
  }
}
```

**Outgoing Edges:**

```json
[
  {
    "id": "edge-credit",
    "source": "check-requirements",
    "target": "credit-check",
    "condition": "${creditCheckRequired}",
    "name": "Credit Check"
  },
  {
    "id": "edge-background",
    "source": "check-requirements",
    "target": "background-check",
    "condition": "${backgroundCheckRequired}",
    "name": "Background Check"
  },
  {
    "id": "edge-reference",
    "source": "check-requirements",
    "target": "reference-check",
    "condition": "${referenceCheckRequired}",
    "name": "Reference Check"
  }
]
```

## Best Practices

### Node Naming

1. **Use Action Verbs**: "Approve Request", "Send Notification", "Calculate Total"
2. **Be Specific**: "Send Email Notification" vs "Send Notification"
3. **Avoid Technical Jargon**: Use business terminology
4. **Keep It Concise**: 2-4 words maximum

### Node IDs

1. **Use Kebab-Case**: `approve-request`, `send-notification`
2. **Be Descriptive**: `calculate-discount` vs `calc-disc`
3. **Avoid Numbers**: `approve-request-v2` vs `approve-request-2`
4. **Unique Within Workflow**: No duplicate IDs

### Error Handling

1. **Use Error End Events**: For business errors
2. **Use Boundary Events**: For timeouts and exceptions
3. **Provide Error Codes**: Meaningful error codes for routing
4. **Include Error Messages**: Descriptive messages for debugging

### Performance

1. **Minimize Service Calls**: Batch operations when possible
2. **Use Async Where Appropriate**: Don't block on long-running tasks
3. **Set Timeouts**: Prevent hanging workflows
4. **Implement Retry Logic**: Handle transient failures

## Resources

- [BPMN 2.0 Specification](https://www.omg.org/spec/BPMN/2.0/)
- [Camunda BPMN Implementation](https://docs.camunda.org/manual/latest/reference/bpmn20/)
- [Temporal Workflow Patterns](https://docs.temporal.io/workflows)

## Next Steps

- Review [Execution Engine Architecture](./execution-engine-architecture.md) for implementation details
- Explore [State Persistence and Recovery](./state-persistence-recovery.md) for reliability
- Learn about [Workflow Versioning](./workflow-versioning.md) for migrations
