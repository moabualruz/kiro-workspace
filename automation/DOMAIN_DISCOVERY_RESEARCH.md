# Domain Discovery Mode - Research Summary

## Overview

This document summarizes research findings for implementing domain discovery mode in AutoHelper. Domain discovery is an interactive session that helps developers extract domain models, glossaries, and event definitions from business requirements.

## Design Sections Reviewed

- **Design Section 6: Context Model** - Defines how business documents and domain artifacts are stored and used
- **Design Section 3: AI and Automation Interaction Model** - Defines the communication protocol between AI and automation components
- **Design Section 4: Operational Learning Model** - Defines how patterns are extracted and learning boundaries are enforced

## Requirements Reviewed

- **Requirement 58: Domain Discovery and Event Storming** - Interactive sessions for domain analysis, glossary extraction, entity proposals, and event proposals
- **Requirement 70: Research-First Implementation** - Implementations must be based on current best practices with documented research
- **Requirement 29: Business Document Collection** - Developers provide business documents during project creation

## Key Findings

### 1. Interactive Domain Discovery Session

**Pattern**: Event Storming and Domain-Driven Design (DDD)

Domain discovery should follow an interactive, conversational approach:

- **Guided Conversation**: AI asks targeted questions about the domain
- **Iterative Refinement**: Each answer refines the domain model
- **Visual Feedback**: Show extracted concepts as they emerge
- **Validation**: Confirm understanding before moving forward

**Best Practice**: Use event storming techniques where:

1. Identify domain events (things that happen)
2. Extract commands (actions that trigger events)
3. Define aggregates (entities that handle commands)
4. Establish bounded contexts (domain boundaries)

### 2. Domain Glossary Extraction

**Pattern**: Terminology Extraction and Standardization

The glossary should capture:

- **Terms**: Domain-specific vocabulary
- **Definitions**: Clear, unambiguous definitions
- **Synonyms**: Alternative names for concepts
- **Relationships**: How terms relate to each other
- **Examples**: Real-world examples of each term

**Best Practice**:

- Extract terms from business documents
- Validate with domain experts (developers)
- Maintain consistency across projects
- Use glossary to inform entity naming

**Storage Format**:

```yaml
glossary:
  terms:
    - term: "Order"
      definition: "A customer's request to purchase products"
      synonyms: ["Purchase", "Transaction"]
      related_terms: ["Customer", "Product", "Payment"]
      examples:
        - "Customer places an order for 3 items"
        - "Order status changes to shipped"
```

### 3. Entity Proposal Generation

**Pattern**: Domain Model Extraction from Requirements

Entities should be proposed based on:

- **Nouns in Requirements**: Identify domain objects
- **Attributes**: Extract properties from descriptions
- **Relationships**: Identify connections between entities
- **Lifecycle**: Understand state transitions

**Best Practice**:

- Start with high-level entities
- Refine attributes through conversation
- Identify relationships and cardinality
- Validate against business rules

**Proposal Format**:

```yaml
proposed_entities:
  - name: "Order"
    description: "A customer's purchase request"
    attributes:
      - name: "id"
        type: "UUID"
        required: true
      - name: "customer_id"
        type: "UUID"
        required: true
      - name: "total_amount"
        type: "Decimal"
        required: true
      - name: "status"
        type: "OrderStatus"
        required: true
    relationships:
      - entity: "Customer"
        type: "many-to-one"
        cardinality: "N:1"
      - entity: "OrderItem"
        type: "one-to-many"
        cardinality: "1:N"
```

### 4. Event Proposal Generation

**Pattern**: Event Sourcing and Domain Events

Events should be proposed based on:

- **State Changes**: What happens in the domain
- **Business Processes**: Workflows and procedures
- **Triggers**: What causes events to occur
- **Consequences**: What happens after events

**Best Practice**:

- Use past tense for event names (OrderCreated, PaymentProcessed)
- Include event payload (what data is captured)
- Identify event sources (which aggregate produces the event)
- Document event ordering and dependencies

**Proposal Format**:

```yaml
proposed_events:
  - name: "OrderCreated"
    description: "Triggered when a customer creates a new order"
    aggregate: "Order"
    payload:
      order_id: "UUID"
      customer_id: "UUID"
      items: "OrderItem[]"
      total_amount: "Decimal"
    triggers:
      - "Customer submits order form"
    consequences:
      - "Order status set to PENDING"
      - "Inventory reserved"
      - "Payment processing initiated"
```

### 5. Interactive Session Flow

**Recommended Approach**:

```
1. Load Business Documents
   ├─ Parse provided documents
   ├─ Extract key concepts
   └─ Identify domain boundaries

2. Initial Analysis
   ├─ Present extracted concepts
   ├─ Ask clarifying questions
   └─ Refine understanding

3. Glossary Building
   ├─ Extract terminology
   ├─ Validate definitions
   ├─ Identify relationships
   └─ Confirm glossary

4. Entity Discovery
   ├─ Propose entities
   ├─ Refine attributes
   ├─ Define relationships
   └─ Validate entities

5. Event Discovery
   ├─ Propose events
   ├─ Define payloads
   ├─ Establish ordering
   └─ Validate events

6. Finalization
   ├─ Review complete model
   ├─ Confirm accuracy
   ├─ Store in metadata
   └─ Ready for generation
```

### 6. AI-Automation Collaboration

**Pattern**: Structured Conversation Protocol

The AI component should:

- Ask targeted questions to clarify domain concepts
- Extract entities and events from answers
- Validate extracted concepts against business rules
- Propose refinements based on patterns

The Automation component should:

- Collect developer responses
- Store extracted concepts in metadata
- Validate against workspace rules
- Prepare for code generation

**Message Protocol**:

```json
{
  "type": "domain_discovery_question",
  "phase": "entity_discovery",
  "question": "What are the key attributes of an Order?",
  "context": {
    "current_entity": "Order",
    "glossary_terms": ["Order", "Customer", "Product"],
    "existing_attributes": ["id", "customer_id"]
  }
}
```

### 7. Storage and Persistence

**Pattern**: Structured Metadata Storage

Domain discovery results should be stored in:

```
.kiro/specs/{project-name}/context/
├── domain/
│   ├── glossary.md
│   ├── entities.yaml
│   ├── events.yaml
│   └── domain-model.md
```

**Glossary Storage** (Markdown):

- Human-readable format
- Easy to review and edit
- Suitable for documentation

**Entities/Events Storage** (YAML):

- Structured format
- Machine-readable
- Suitable for code generation

### 8. Validation and Consistency

**Pattern**: Multi-Level Validation

Validate:

1. **Syntax**: YAML/Markdown format is valid
2. **Completeness**: All required fields present
3. **Consistency**: No contradictions in definitions
4. **Relationships**: All referenced entities exist
5. **Naming**: Follows workspace conventions

### 9. Integration with Code Generation

**Pattern**: Metadata-Driven Generation

Domain discovery results feed into:

- Entity generation (CRUD operations)
- Event generation (event handlers)
- API generation (endpoints for entities)
- Database migrations (schema creation)

## Implementation Considerations

### 1. Interactive Prompts

Use `dialoguer` crate (already in dependencies) for:

- Multi-select entity attributes
- Text input for definitions
- Confirmation prompts
- Menu-based navigation

### 2. Document Parsing

Support parsing:

- Markdown documents
- Plain text descriptions
- YAML specifications
- JSON samples

### 3. AI Integration

Leverage AI component for:

- Question generation
- Concept extraction
- Relationship inference
- Validation suggestions

### 4. Error Handling

Handle:

- Invalid input gracefully
- Ambiguous concepts with clarification
- Conflicting definitions with resolution
- Missing required information with prompts

## Recommended Implementation Order

1. **Phase 1**: Create domain discovery session structure
2. **Phase 2**: Implement glossary extraction
3. **Phase 3**: Implement entity proposal generation
4. **Phase 4**: Implement event proposal generation
5. **Phase 5**: Integrate with code generation pipeline

## Sources and References

- **Domain-Driven Design**: Eric Evans - "Domain-Driven Design: Tackling Complexity in the Heart of Software"
- **Event Storming**: Alberto Brandolini - "Event Storming" methodology
- **Glossary Management**: Best practices from technical writing and knowledge management
- **Interactive CLI Design**: Rust `dialoguer` crate documentation
- **Metadata Storage**: YAML and Markdown best practices

## Next Steps

1. Create domain discovery session module
2. Implement interactive glossary builder
3. Implement entity proposal engine
4. Implement event proposal engine
5. Integrate with existing workflow engine
6. Add tests for domain discovery functionality
