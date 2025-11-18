# Workflow Examples

This directory contains example workflow definitions demonstrating common patterns and best practices.

## Examples

### 1. Approval Workflow (`approval-workflow.json`)

Multi-level approval workflow that routes requests based on amount:

- **< $1,000**: Auto-approved
- **$1,000 - $10,000**: Supervisor approval required
- **>= $10,000**: Manager approval required

**Demonstrates:**

- Exclusive gateways for conditional routing
- User tasks with assignment strategies
- Service tasks for automation
- Variable-based decision making

### 2. Parallel Processing (`parallel-processing.json`)

Process multiple tasks in parallel and aggregate results.

**Demonstrates:**

- Parallel gateways (split and join)
- Concurrent task execution
- Result aggregation
- Conditional processing based on aggregated results

### 3. Compensation Example (`compensation-example.json`)

Travel booking workflow with automatic compensation on failure.

**Demonstrates:**

- Compensation handlers
- Saga pattern
- Error handling
- Rollback mechanisms

### 4. Multi-Step Form (`multi-step-form.json`)

Multi-step form workflow with validation and review.

**Demonstrates:**

- Sequential user tasks
- Form definitions
- Validation logic
- Loop-back for corrections
- Review and submit pattern

## Usage

### Loading Workflow Definitions

```kotlin
import com.fasterxml.jackson.module.kotlin.jacksonObjectMapper
import com.fasterxml.jackson.module.kotlin.readValue

val objectMapper = jacksonObjectMapper()

// Load workflow definition
val workflowJson = File("approval-workflow.json").readText()
val workflow = objectMapper.readValue<WorkflowDefinition>(workflowJson)

// Deploy to engine
workflowEngine.deploy(workflow)
```

### Starting a Workflow Instance

```kotlin
// Start approval workflow
val processInstanceId = workflowEngine.startProcess(
    processDefinitionKey = "approval-workflow",
    variables = mapOf(
        "requestId" to "REQ-12345",
        "requester" to "john.doe",
        "amount" to 5000.0
    )
)
```

### Completing User Tasks

```kotlin
// Get user tasks
val tasks = taskService.getTasksForUser("supervisor-1")

// Complete task
taskService.completeTask(
    taskId = tasks.first().id,
    formData = mapOf(
        "approved" to true,
        "comments" to "Approved for processing"
    )
)
```

## Customization

### Modifying Workflows

1. **Change Conditions**: Update gateway conditions to match your business rules
2. **Add Nodes**: Insert additional tasks or events
3. **Update Variables**: Add or modify variable definitions
4. **Configure Assignments**: Change user task assignment strategies
5. **Adjust Timeouts**: Modify timer durations for your SLAs

### Example: Adding a Notification Step

```json
{
  "id": "send-notification",
  "type": "serviceTask",
  "name": "Send Notification",
  "properties": {
    "implementation": "http",
    "method": "POST",
    "url": "https://api.example.com/notifications",
    "body": {
      "to": "${requester}",
      "subject": "Request Update",
      "message": "Your request has been processed"
    }
  }
}
```

## Testing

### Unit Testing Workflow Logic

```kotlin
@Test
fun `test approval workflow routing`() {
    // Test auto-approval path
    val result1 = workflowEngine.startProcess(
        "approval-workflow",
        mapOf("amount" to 500.0)
    )
    assertThat(result1.currentNode).isEqualTo("auto-approve")
    
    // Test supervisor approval path
    val result2 = workflowEngine.startProcess(
        "approval-workflow",
        mapOf("amount" to 5000.0)
    )
    assertThat(result2.currentNode).isEqualTo("supervisor-approval")
    
    // Test manager approval path
    val result3 = workflowEngine.startProcess(
        "approval-workflow",
        mapOf("amount" to 15000.0)
    )
    assertThat(result3.currentNode).isEqualTo("manager-approval")
}
```

### Integration Testing

```kotlin
@Test
fun `test complete approval workflow`() {
    // Start workflow
    val processInstanceId = workflowEngine.startProcess(
        "approval-workflow",
        mapOf(
            "requestId" to "TEST-001",
            "requester" to "test-user",
            "amount" to 5000.0
        )
    )
    
    // Get supervisor task
    val task = taskService.getTasksForUser("supervisor-1").first()
    
    // Complete task
    taskService.completeTask(
        taskId = task.id,
        formData = mapOf("approved" to true)
    )
    
    // Verify workflow completed
    val instance = stateStore.getProcessInstance(processInstanceId)
    assertThat(instance.state).isEqualTo(ProcessInstanceState.COMPLETED)
    assertThat(instance.variables["approved"]).isEqualTo(true)
}
```

## Best Practices

1. **Use Meaningful IDs**: Node IDs should be descriptive (e.g., `approve-request` not `task1`)
2. **Document Variables**: Include descriptions for all variables
3. **Validate Definitions**: Use JSON Schema validation before deployment
4. **Test Thoroughly**: Test all paths through the workflow
5. **Version Workflows**: Use semantic versioning for workflow definitions
6. **Handle Errors**: Include error handling for all service tasks
7. **Set Timeouts**: Define timeouts for user tasks and service calls
8. **Monitor Execution**: Instrument workflows with metrics and logging

## Resources

- [BPMN Concepts](../bpmn-concepts.md)
- [JSON Workflow Schema](../json-workflow-schema.md)
- [Workflow Node Types](../workflow-node-types.md)
- [Execution Engine Architecture](../execution-engine-architecture.md)

## Contributing

When adding new examples:

1. Follow the JSON schema structure
2. Include comprehensive variable definitions
3. Add comments explaining the workflow logic
4. Provide usage examples in this README
5. Test the workflow definition before committing
