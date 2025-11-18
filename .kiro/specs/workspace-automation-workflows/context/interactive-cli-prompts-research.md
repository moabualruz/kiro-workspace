# Research Summary: Interactive CLI Prompts

## Design Sections Reviewed

- **Design Section 5 (Human Experience Model)**: Defines the CLI user experience flows including project creation, entity addition, and approval checkpoints
- **Design Section 12 (Role-Based Access Control)**: Defines roles and permissions that affect prompt visibility and options
- **Design Section 13 (Project Lifecycle States)**: Defines project states that affect available actions

## Requirements Reviewed

- **Requirement 16 (Project Creation with Architecture Selection)**: Requires interactive prompts for architecture, technology stack, deployment target, compliance requirements, and business documents
- **Requirement 17 (Incremental Entity Addition)**: Requires interactive prompts for entity definition with fields, relationships, and validation rules
- **Requirement 44 (Developer Prompt Format Standard)**: Requires structured format for all commands with required fields and clear error messages
- **Requirement 51 (Human Approval Pipeline)**: Requires approval checkpoints with multiple approval channels
- **Requirement 64 (CLI Command Specification)**: Requires standardized CLI command structure

## Best Practices Researched

### Interactive Prompt Design Patterns

1. **Wizard Pattern**: Multi-step guided process for complex operations
   - Project creation wizard with sequential steps
   - Entity builder wizard with field definition
   - Approval checkpoint wizard with review and decision

2. **Builder Pattern**: Interactive construction of complex objects
   - Field builder for entity attributes
   - Relationship builder for entity connections
   - Validation rule builder for constraints

3. **Confirmation Pattern**: Explicit user confirmation for significant actions
   - Show summary before execution
   - Provide review option to inspect details
   - Allow approval/rejection with rationale

4. **Error Recovery Pattern**: Handle invalid input gracefully
   - Provide clear error messages
   - Suggest valid options
   - Allow retry without losing context

### User Experience Best Practices

1. **Progressive Disclosure**: Show only relevant options based on previous answers
   - Architecture type determines available frameworks
   - Workspace type determines compliance options
   - Project state determines available actions

2. **Sensible Defaults**: Provide defaults but require explicit confirmation
   - Suggest common choices
   - Allow override
   - Document why defaults are suggested

3. **Validation Feedback**: Provide immediate feedback on input
   - Validate format as user types
   - Suggest corrections
   - Explain validation rules

4. **Context Preservation**: Maintain context across prompts
   - Remember previous answers
   - Allow editing previous responses
   - Show summary of all choices

### Implementation Patterns

1. **Dialoguer Library**: Rust library for interactive prompts
   - `Input`: Text input with validation
   - `Select`: Single choice from list
   - `MultiSelect`: Multiple choices from list
   - `Confirm`: Yes/no confirmation
   - `FuzzySelect`: Searchable selection

2. **Structured Prompts**: Organize prompts into logical groups
   - Basic information (name, type)
   - Technical configuration (stack, framework)
   - Governance (compliance, security)
   - Documentation (business documents)

3. **Approval Workflow**: Multi-step approval process
   - Show what will be created/modified
   - Request approval
   - Allow review before approval
   - Log approval decision

## Recommended Approach

Based on design and requirements, implement:

1. **Interactive Prompt Framework**
   - Base trait for all prompts
   - Validation framework
   - Error handling
   - Context management

2. **Project Creation Wizard**
   - Step 1: Basic information (name, type)
   - Step 2: Architecture selection
   - Step 3: Technology stack
   - Step 4: Compliance requirements
   - Step 5: Business documents
   - Step 6: Review and confirm

3. **Entity Builder Wizard**
   - Step 1: Entity name
   - Step 2: Field definition (interactive builder)
   - Step 3: Relationships (interactive builder)
   - Step 4: Validation rules (interactive builder)
   - Step 5: Review and confirm

4. **Approval Checkpoint Prompts**
   - Show summary of changes
   - Provide review option
   - Request approval decision
   - Log approval with rationale

5. **Error Recovery**
   - Validate input immediately
   - Provide clear error messages
   - Suggest corrections
   - Allow retry

## Implementation Considerations

- Use `dialoguer` for interactive prompts (already in Cargo.toml)
- Implement validation at prompt level
- Provide sensible defaults where appropriate
- Allow editing previous responses
- Show progress through multi-step wizards
- Log all user decisions for audit trail
- Support both interactive and non-interactive modes (for scripting)

## Gaps or Concerns

- Need to handle terminal capabilities (some terminals may not support interactive prompts)
- Need to support piped input for non-interactive mode
- Need to ensure prompts work on Windows CMD shell
- Need to handle long lists (use fuzzy select for large option sets)

## Sources

- Dialoguer documentation: <https://docs.rs/dialoguer/>
- CLI best practices: <https://clig.dev/>
- User experience patterns: <https://www.interaction-design.org/>
