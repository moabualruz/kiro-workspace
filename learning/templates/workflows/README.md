# Workflow Definition Templates

This directory contains JSON Schema definitions, examples, validation scripts, and code generation templates for workflow definitions.

## Overview

The workflow definition language provides a JSON-based alternative to BPMN XML, making it easier to programmatically define, validate, and execute business process workflows.

## Directory Structure

```
workflows/
├── workflow-schema.json          # JSON Schema for workflow definitions
├── examples/                     # Example workflow definitions
│   ├── approval-workflow.json    # Expense approval with amount-based routing
│   ├── multi-step-form.json      # Customer onboarding multi-step process
│   ├── parallel-processing.json  # Order fulfillment with parallel tasks
│   └── escalation-workflow.json  # Support ticket with SLA escalation
├── validation/                   # Validation scripts
│   └── validate-workflow.js      # Node.js validator with semantic checks
└── codegen/                      # Code generation templates
    └── workflow-to-kotlin/       # Generate Kotlin workflow handlers
        └── WorkflowHandler.kt.template
```

## Workflow Schema

The workflow schema (`workflow-schema.json`) defines the structure for workflow definitions using JSON Schema Draft 7.

### Key Components

1. **Workflow Definition**: Root object containing metadata, variables, nodes, and edges
2. **Variables**: Typed workflow variables with validation rules
3. **Nodes**: Workflow activities, events, and gateways
4. **Edges**: Connections between nodes with optional conditions
5. **Error Handlers**: Global error handling strategies
6. **Compensation Handlers**: Rollback logic for failed workflows

### Node Types

- **Events**:
  - `startEvent`: Initiates workflow (message, timer, signal triggers)
  - `endEvent`: Terminates workflow
  - `timerIntermediateEvent`: Wait for duration or date
  - `messageIntermediateEvent`: Wait for or send messages
  - `signalIntermediateEvent`: Broadcast/receive signals

- **Tasks**:
  - `userTask`: Human-performed work with forms
  - `serviceTask`: Automated service calls (HTTP, gRPC, Kafka, script)
  - `scriptTask`: Inline code execution
  - `businessRuleTask`: Business rule evaluation

- **Gateways**:
  - `exclusiveGateway`: XOR - route to one path based on conditions
  - `parallelGateway`: AND - split/join parallel paths
  - `inclusiveGateway`: OR - route to one or more paths

## Expression Language

Workflows support a simple expression language for dynamic values:

### Variable References

```json
"${variableName}"
"${object.property}"
"${array[0]}"
```

### Functions

```json
"${now()}"                          // Current timestamp
"${duration('P2D')}"                // ISO 8601 duration
"${uuid()}"                         // Generate UUID
"${concat(firstName, ' ', lastName)}"
"${sum(items, 'price')}"            // Sum array property
```

### Operators

```json
"${amount > 1000}"                  // Comparison
"${status == 'approved'}"           // Equality
"${approved && verified}"           // Logical AND
"${amount >= 100 || vip == true}"   // Logical OR
"${amount > 1000 ? 'high' : 'normal'}"  // Ternary
```

## Validation

### Using the Validator

```bash
# Install dependencies
npm install ajv ajv-formats

# Validate a workflow
node validation/validate-workflow.js examples/approval-workflow.json
```

### Validation Checks

The validator performs:

1. **JSON Schema Validation**: Ensures structure matches schema
2. **Semantic Validation**:
   - At least one start and end event
   - No duplicate node IDs
   - All edge references point to valid nodes
   - No unreachable nodes
   - Gateway conditions are valid
   - Default edges exist when specified

## Code Generation

### Workflow to Kotlin

Generate Kotlin workflow handlers from workflow definitions:

```bash
# Using Handlebars template engine
handlebars workflow-definition.json \
  --template codegen/workflow-to-kotlin/WorkflowHandler.kt.template \
  --output src/main/kotlin/workflows/GeneratedHandler.kt
```

The generated code includes:

- Workflow handler class with start/resume/cancel methods
- Node-specific handlers for each task and gateway
- Variable mapping and expression evaluation
- Error handling and retry logic
- Transaction management

### Template Variables

Templates use Handlebars syntax with these variables:

- `{{workflowId}}`: Workflow identifier
- `{{workflowName}}`: Human-readable name
- `{{workflowVersion}}`: Semantic version
- `{{workflowDescription}}`: Description
- `{{workflowClassName}}`: PascalCase class name
- `{{packageName}}`: Target package name
- `{{variables}}`: Array of variable definitions
- `{{nodes}}`: Array of workflow nodes
- `{{edges}}`: Array of workflow edges
- `{{startNodeId}}`: ID of start event node

## Example Workflows

### 1. Approval Workflow

**Use Case**: Expense report approval with amount-based routing

**Features**:

- Validation service task
- Exclusive gateway for amount thresholds
- Auto-approval for low amounts
- Supervisor approval for medium amounts
- Manager approval for high amounts
- Timeout escalation
- Email notifications

**File**: `examples/approval-workflow.json`

### 2. Multi-Step Form

**Use Case**: Customer onboarding with progressive data collection

**Features**:

- Sequential user tasks for each step
- Validation after each step
- Address normalization service
- Account creation
- Welcome email

**File**: `examples/multi-step-form.json`

### 3. Parallel Processing

**Use Case**: Order fulfillment with concurrent operations

**Features**:

- Parallel gateway for concurrent tasks
- Inventory check
- Payment processing
- Shipping preparation
- Fraud detection
- Join gateway to wait for all tasks
- Compensation handlers for rollback

**File**: `examples/parallel-processing.json`

### 4. Escalation Workflow

**Use Case**: Support ticket with SLA-based escalation

**Features**:

- SLA deadline calculation
- Auto-assignment to agents
- Timeout-based escalation
- Multi-level escalation (agent → supervisor → manager)
- Customer response waiting
- Satisfaction survey

**File**: `examples/escalation-workflow.json`

## Best Practices

### Workflow Design

1. **Use Semantic Versioning**: Version workflows with MAJOR.MINOR.PATCH
2. **Keep Expressions Simple**: Complex logic belongs in service tasks
3. **Document Variables**: Include descriptions for all variables
4. **Use Meaningful IDs**: Node IDs should be descriptive (kebab-case)
5. **Avoid Deep Nesting**: Keep workflow structure flat when possible
6. **Plan for Errors**: Include error handlers and compensation logic

### Node Configuration

1. **Service Tasks**:
   - Always configure retry logic for external calls
   - Use exponential backoff for transient failures
   - Set reasonable timeouts
   - Map output variables explicitly

2. **User Tasks**:
   - Set realistic due dates
   - Configure escalation for SLA breaches
   - Use candidate groups for load balancing
   - Design clear, simple forms

3. **Gateways**:
   - Always specify a default path for exclusive gateways
   - Use priority ordering for condition evaluation
   - Keep conditions simple and testable
   - Document decision logic

### Testing

1. **Unit Tests**: Test individual node handlers
2. **Integration Tests**: Test complete workflow paths
3. **Edge Cases**: Test error conditions and timeouts
4. **Performance**: Test with realistic data volumes

## Integration

### Spring Boot Integration

```kotlin
@Configuration
class WorkflowConfiguration {
    
    @Bean
    fun workflowEngine(
        nodeHandlers: List<NodeHandler>,
        workflowRepository: WorkflowRepository
    ): WorkflowEngine {
        return WorkflowEngine(nodeHandlers, workflowRepository)
    }
    
    @Bean
    fun workflowDefinitionLoader(): WorkflowDefinitionLoader {
        return JsonWorkflowDefinitionLoader("classpath:workflows/")
    }
}
```

### Starting Workflows

```kotlin
@Service
class OrderService(
    private val expenseApprovalHandler: ExpenseApprovalHandler
) {
    
    fun submitExpense(expense: Expense): WorkflowInstance {
        return expenseApprovalHandler.startWorkflow(
            expenseId = expense.id,
            employeeId = expense.employeeId,
            totalAmount = expense.totalAmount,
            category = expense.category
        )
    }
}
```

## Resources

- [BPMN 2.0 Specification](https://www.omg.org/spec/BPMN/2.0/)
- [JSON Schema Documentation](https://json-schema.org/)
- [ISO 8601 Duration Format](https://en.wikipedia.org/wiki/ISO_8601#Durations)
- [Workflow Patterns](http://www.workflowpatterns.com/)

## Related Documentation

- [Workflow Node Types](../../knowledge-base/workflows/bpmn-patterns/workflow-node-types.md)
- [Execution Engine Architecture](../../knowledge-base/workflows/bpmn-patterns/execution-engine-architecture.md)
- [Workflow Versioning](../../knowledge-base/workflows/bpmn-patterns/workflow-versioning.md)
- [Human Task Management](../../knowledge-base/workflows/bpmn-patterns/human-task-management.md)
