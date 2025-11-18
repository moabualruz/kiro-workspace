# JSON Workflow Definition Language Schema

## Introduction

This document defines a JSON-based workflow definition language that provides a programmatic alternative to BPMN XML. The schema enables workflows to be defined, stored, and executed using standard JSON, making it easier to generate, validate, and version workflows programmatically.

## Design Principles

1. **Human-Readable**: JSON structure should be intuitive and easy to understand
2. **Machine-Parseable**: Strict schema validation for reliable execution
3. **BPMN-Compatible**: Maps to BPMN 2.0 concepts where applicable
4. **Extensible**: Support for custom node types and properties
5. **Versionable**: Built-in versioning and migration support
6. **Type-Safe**: Strong typing for variables and expressions

## Schema Structure

### Workflow Definition

The root object representing a complete workflow.

```json
{
  "$schema": "https://example.com/workflow-schema/v1.json",
  "id": "order-fulfillment",
  "name": "Order Fulfillment Workflow",
  "version": "1.0.0",
  "description": "Handles order processing from submission to delivery",
  "metadata": {
    "author": "workflow-team",
    "created": "2024-01-15T10:00:00Z",
    "tags": ["orders", "fulfillment", "production"]
  },
  "variables": {
    "orderId": { "type": "string", "required": true },
    "customerId": { "type": "string", "required": true },
    "totalAmount": { "type": "number", "default": 0 },
    "status": { "type": "string", "default": "pending" }
  },
  "nodes": [],
  "edges": [],
  "errorHandlers": [],
  "compensationHandlers": []
}
```

**Properties:**

- `$schema`: Schema version URL for validation
- `id`: Unique workflow identifier (kebab-case)
- `name`: Human-readable workflow name
- `version`: Semantic version (MAJOR.MINOR.PATCH)
- `description`: Workflow purpose and behavior
- `metadata`: Additional metadata (author, tags, etc.)
- `variables`: Workflow-level variable definitions
- `nodes`: Array of workflow nodes (activities, events, gateways)
- `edges`: Array of connections between nodes
- `errorHandlers`: Global error handling definitions
- `compensationHandlers`: Compensation logic for rollback

### Variable Definition

Defines typed variables with validation rules.

```json
{
  "orderId": {
    "type": "string",
    "required": true,
    "description": "Unique order identifier",
    "validation": {
      "pattern": "^ORD-[0-9]{6}$",
      "minLength": 10,
      "maxLength": 10
    }
  },
  "totalAmount": {
    "type": "number",
    "required": true,
    "default": 0,
    "validation": {
      "minimum": 0,
      "maximum": 1000000
    }
  },
  "items": {
    "type": "array",
    "items": {
      "type": "object",
      "properties": {
        "sku": { "type": "string" },
        "quantity": { "type": "integer" },
        "price": { "type": "number" }
      }
    }
  },
  "metadata": {
    "type": "object",
    "additionalProperties": true
  }
}
```

**Supported Types:**

- `string`, `number`, `integer`, `boolean`
- `array`, `object`
- `date`, `datetime`, `duration`
- Custom types (e.g., `email`, `url`, `uuid`)

### Node Definition

Represents a workflow node (activity, event, or gateway).

```json
{
  "id": "approve-order",
  "type": "userTask",
  "name": "Approve Order",
  "description": "Manager reviews and approves the order",
  "properties": {
    "assignee": "${orderApprover}",
    "candidateGroups": ["managers", "supervisors"],
    "dueDate": "${now() + duration('P2D')}",
    "priority": "high",
    "formKey": "order-approval-form"
  },
  "input": {
    "orderId": "${orderId}",
    "customerName": "${customer.name}",
    "totalAmount": "${totalAmount}"
  },
  "output": {
    "approved": "${formData.approved}",
    "comments": "${formData.comments}",
    "approvedBy": "${currentUser.id}",
    "approvedAt": "${now()}"
  },
  "timeout": {
    "duration": "PT48H",
    "action": "escalate",
    "escalateTo": "senior-manager"
  }
}
```

**Common Properties:**

- `id`: Unique node identifier
- `type`: Node type (see Node Types section)
- `name`: Display name
- `description`: Node purpose
- `properties`: Type-specific configuration
- `input`: Input variable mapping
- `output`: Output variable mapping
- `timeout`: Timeout configuration (optional)

### Edge Definition

Connects nodes to define execution flow.

```json
{
  "id": "edge-1",
  "source": "validate-order",
  "target": "check-inventory",
  "condition": "${validationResult == true}",
  "name": "Order Valid",
  "priority": 1
}
```

**Properties:**

- `id`: Unique edge identifier
- `source`: Source node ID
- `target`: Target node ID
- `condition`: Expression to evaluate (optional, defaults to true)
- `name`: Display label for the edge
- `priority`: Evaluation order for multiple outgoing edges

### Expression Language

The schema uses a simple expression language for dynamic values.

**Variable References:**

```json
"${variableName}"
"${object.property}"
"${array[0]}"
```

**Functions:**

```json
"${now()}"                          // Current timestamp
"${duration('P2D')}"                // ISO 8601 duration
"${uuid()}"                         // Generate UUID
"${concat(firstName, ' ', lastName)}"
"${sum(items, 'price')}"            // Sum array property
"${filter(items, 'quantity > 0')}"  // Filter array
```

**Operators:**

```json
"${amount > 1000}"                  // Comparison
"${status == 'approved'}"           // Equality
"${approved && verified}"           // Logical AND
"${amount >= 100 || vip == true}"   // Logical OR
"${!cancelled}"                     // Logical NOT
```

**Conditional Expressions:**

```json
"${amount > 1000 ? 'high' : 'normal'}"  // Ternary operator
```

## Node Types

### Start Event

Initiates a workflow instance.

```json
{
  "id": "start",
  "type": "startEvent",
  "name": "Order Received",
  "properties": {
    "trigger": "message",
    "messageName": "OrderCreated",
    "correlationKey": "${orderId}"
  }
}
```

**Trigger Types:**

- `none`: Manual or programmatic start
- `message`: Started by message
- `timer`: Scheduled start (cron or interval)
- `signal`: Started by signal
- `conditional`: Started when condition is true

### End Event

Terminates a workflow instance.

```json
{
  "id": "end-success",
  "type": "endEvent",
  "name": "Order Completed",
  "properties": {
    "result": "success",
    "terminateAll": false
  }
}
```

**Properties:**

- `result`: Outcome type (success, error, cancelled)
- `terminateAll`: Terminate all active paths (default: false)

### User Task

Work performed by a human.

```json
{
  "id": "review-application",
  "type": "userTask",
  "name": "Review Application",
  "properties": {
    "assignee": "${reviewer}",
    "candidateUsers": ["user1", "user2"],
    "candidateGroups": ["reviewers"],
    "dueDate": "${startTime + duration('P3D')}",
    "priority": "high",
    "formKey": "application-review-form",
    "formFields": [
      {
        "id": "decision",
        "type": "enum",
        "label": "Decision",
        "options": ["approve", "reject", "request_info"],
        "required": true
      },
      {
        "id": "comments",
        "type": "text",
        "label": "Comments",
        "multiline": true
      }
    ]
  }
}
```

### Service Task

Automated work performed by a service.

```json
{
  "id": "send-notification",
  "type": "serviceTask",
  "name": "Send Email Notification",
  "properties": {
    "implementation": "http",
    "method": "POST",
    "url": "https://api.example.com/notifications",
    "headers": {
      "Content-Type": "application/json",
      "Authorization": "Bearer ${apiToken}"
    },
    "body": {
      "to": "${customer.email}",
      "subject": "Order Confirmation",
      "template": "order-confirmation",
      "data": {
        "orderId": "${orderId}",
        "customerName": "${customer.name}"
      }
    },
    "retry": {
      "maxAttempts": 3,
      "backoff": "exponential",
      "initialDelay": "PT5S",
      "maxDelay": "PT1M"
    }
  }
}
```

**Implementation Types:**

- `http`: HTTP/REST API call
- `grpc`: gRPC service call
- `kafka`: Kafka message publish
- `script`: Inline script execution
- `delegate`: Custom Java/Kotlin class

### Script Task

Executes inline code.

```json
{
  "id": "calculate-discount",
  "type": "scriptTask",
  "name": "Calculate Discount",
  "properties": {
    "language": "javascript",
    "script": "var discount = totalAmount > 1000 ? totalAmount * 0.1 : 0; discount;",
    "resultVariable": "discountAmount"
  }
}
```

**Supported Languages:**

- `javascript`, `groovy`, `python`, `kotlin`

### Business Rule Task

Evaluates business rules.

```json
{
  "id": "evaluate-credit",
  "type": "businessRuleTask",
  "name": "Evaluate Credit Score",
  "properties": {
    "decisionRef": "credit-evaluation",
    "decisionVersion": "1.0",
    "input": {
      "creditScore": "${applicant.creditScore}",
      "income": "${applicant.annualIncome}",
      "existingDebt": "${applicant.totalDebt}"
    },
    "output": {
      "approved": "${result.approved}",
      "maxLoanAmount": "${result.maxAmount}",
      "interestRate": "${result.rate}"
    }
  }
}
```

### Exclusive Gateway (XOR)

Routes to one path based on conditions.

```json
{
  "id": "check-amount",
  "type": "exclusiveGateway",
  "name": "Check Order Amount",
  "properties": {
    "default": "edge-default"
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
    "id": "edge-default",
    "source": "check-amount",
    "target": "auto-approve",
    "name": "Low Value"
  }
]
```

### Parallel Gateway (AND)

Splits or joins parallel paths.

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

**Direction:**

- `diverging`: Split into parallel paths
- `converging`: Join parallel paths

### Inclusive Gateway (OR)

Routes to one or more paths based on conditions.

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

### Timer Intermediate Event

Waits for a duration or until a date.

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

**Timer Types:**

- `duration`: Wait for a duration (ISO 8601)
- `date`: Wait until a specific date
- `cycle`: Repeat at intervals (cron expression)

### Message Intermediate Event

Waits for or sends a message.

```json
{
  "id": "wait-for-payment",
  "type": "messageIntermediateEvent",
  "name": "Wait for Payment Confirmation",
  "properties": {
    "direction": "catching",
    "messageName": "PaymentConfirmed",
    "correlationKey": "${orderId}"
  }
}
```

**Direction:**

- `catching`: Wait for message
- `throwing`: Send message

## Complete Example

```json
{
  "$schema": "https://example.com/workflow-schema/v1.json",
  "id": "order-approval",
  "name": "Order Approval Workflow",
  "version": "1.0.0",
  "description": "Handles order approval based on amount",
  "variables": {
    "orderId": { "type": "string", "required": true },
    "totalAmount": { "type": "number", "required": true },
    "approved": { "type": "boolean", "default": false }
  },
  "nodes": [
    {
      "id": "start",
      "type": "startEvent",
      "name": "Order Submitted"
    },
    {
      "id": "validate-order",
      "type": "serviceTask",
      "name": "Validate Order",
      "properties": {
        "implementation": "delegate",
        "class": "com.example.ValidateOrderDelegate"
      }
    },
    {
      "id": "check-amount",
      "type": "exclusiveGateway",
      "name": "Check Amount"
    },
    {
      "id": "auto-approve",
      "type": "serviceTask",
      "name": "Auto Approve",
      "properties": {
        "implementation": "script",
        "language": "kotlin",
        "script": "execution.setVariable(\"approved\", true)"
      }
    },
    {
      "id": "manual-approval",
      "type": "userTask",
      "name": "Manual Approval",
      "properties": {
        "assignee": "${manager}",
        "formKey": "approval-form"
      }
    },
    {
      "id": "end",
      "type": "endEvent",
      "name": "Order Processed"
    }
  ],
  "edges": [
    {
      "id": "edge-1",
      "source": "start",
      "target": "validate-order"
    },
    {
      "id": "edge-2",
      "source": "validate-order",
      "target": "check-amount"
    },
    {
      "id": "edge-3",
      "source": "check-amount",
      "target": "auto-approve",
      "condition": "${totalAmount < 1000}",
      "name": "Low Amount"
    },
    {
      "id": "edge-4",
      "source": "check-amount",
      "target": "manual-approval",
      "condition": "${totalAmount >= 1000}",
      "name": "High Amount"
    },
    {
      "id": "edge-5",
      "source": "auto-approve",
      "target": "end"
    },
    {
      "id": "edge-6",
      "source": "manual-approval",
      "target": "end"
    }
  ]
}
```

## Validation

### JSON Schema Validation

Use JSON Schema to validate workflow definitions:

```kotlin
import com.networknt.schema.JsonSchemaFactory
import com.networknt.schema.SpecVersion

fun validateWorkflow(workflowJson: String): ValidationResult {
    val schemaFactory = JsonSchemaFactory.getInstance(SpecVersion.VersionFlag.V7)
    val schema = schemaFactory.getSchema(
        javaClass.getResourceAsStream("/workflow-schema-v1.json")
    )
    
    val jsonNode = ObjectMapper().readTree(workflowJson)
    val errors = schema.validate(jsonNode)
    
    return if (errors.isEmpty()) {
        ValidationResult.success()
    } else {
        ValidationResult.failure(errors.map { it.message })
    }
}
```

### Semantic Validation

Additional validation beyond JSON Schema:

```kotlin
fun validateWorkflowSemantics(workflow: WorkflowDefinition): List<ValidationError> {
    val errors = mutableListOf<ValidationError>()
    
    // Check for exactly one start event
    val startEvents = workflow.nodes.filter { it.type == "startEvent" }
    if (startEvents.isEmpty()) {
        errors.add(ValidationError("Workflow must have at least one start event"))
    }
    
    // Check for at least one end event
    val endEvents = workflow.nodes.filter { it.type == "endEvent" }
    if (endEvents.isEmpty()) {
        errors.add(ValidationError("Workflow must have at least one end event"))
    }
    
    // Check all edges reference valid nodes
    workflow.edges.forEach { edge ->
        if (workflow.nodes.none { it.id == edge.source }) {
            errors.add(ValidationError("Edge ${edge.id} references unknown source: ${edge.source}"))
        }
        if (workflow.nodes.none { it.id == edge.target }) {
            errors.add(ValidationError("Edge ${edge.id} references unknown target: ${edge.target}"))
        }
    }
    
    // Check for unreachable nodes
    val reachableNodes = findReachableNodes(workflow)
    workflow.nodes.forEach { node ->
        if (node.type != "startEvent" && node.id !in reachableNodes) {
            errors.add(ValidationError("Node ${node.id} is unreachable"))
        }
    }
    
    return errors
}
```

## Best Practices

1. **Use Semantic Versioning**: Version workflows with MAJOR.MINOR.PATCH
2. **Validate Early**: Validate workflow definitions at design time
3. **Keep Expressions Simple**: Complex logic belongs in service tasks
4. **Document Variables**: Include descriptions for all variables
5. **Use Meaningful IDs**: Node IDs should be descriptive (kebab-case)
6. **Avoid Deep Nesting**: Keep workflow structure flat when possible
7. **Test Workflows**: Write unit tests for workflow definitions
8. **Version Control**: Store workflow definitions in Git

## Resources

- [JSON Schema Specification](https://json-schema.org/)
- [ISO 8601 Duration Format](https://en.wikipedia.org/wiki/ISO_8601#Durations)
- [Expression Language Reference](./expression-language.md)
- [Workflow Validation Guide](./workflow-validation.md)

## Next Steps

- Learn about [Workflow Node Types](./workflow-node-types.md) for detailed node specifications
- Explore [Execution Engine Architecture](./execution-engine-architecture.md) for implementation
- Review [Workflow Versioning](./workflow-versioning.md) for migration strategies
