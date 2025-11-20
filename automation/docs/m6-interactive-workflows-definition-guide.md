# M6-2: Interactive Workflows — Workflow Definition Guide

This guide explains how to define interactive workflows for the AutoHelper CLI tool. Workflow definitions specify the inputs to collect, validation rules, and steps to execute.

## Table of Contents

1. [Overview](#overview)
2. [Workflow Definition Format](#workflow-definition-format)
3. [Input Prompt Configuration](#input-prompt-configuration)
4. [Validation Rules Configuration](#validation-rules-configuration)
5. [Workflow Steps](#workflow-steps)
6. [Examples](#examples)
7. [Best Practices](#best-practices)

---

## Overview

A workflow definition is a configuration file (JSON or YAML) that specifies:

1. **Metadata**: Name, description, version
2. **Input prompts**: What information to collect from the user
3. **Validation rules**: How to validate each input
4. **Workflow steps**: What actions to execute
5. **Error handling**: How to handle failures

### Workflow Definition File Locations

Workflow definitions are stored in:

```
automation/src/cli/interactive/workflows/
├── create-entity.yaml
├── create-project.yaml
├── generate-code.yaml
└── ...
```

### File Format

Workflow definitions can be written in:

- **YAML** (recommended for readability)
- **JSON** (for programmatic generation)

---

## Workflow Definition Format

### Basic Structure

```yaml
# Workflow metadata
id: create-entity
name: Create Entity
description: Create a new entity with fields and relationships
version: 1.0.0

# Input prompts to collect from user
inputs:
  - id: entity_name
    field_name: Entity name
    description: Name of the entity to create
    format: PascalCase (e.g., User, Order, Product)
    type: text
    required: true
    validation:
      type: text
      constraints:
        min_length: 1
        max_length: 100
        pattern: "^[A-Z][a-zA-Z0-9]*$"

# Workflow steps to execute
steps:
  - id: validate_inputs
    name: Validating inputs
    action: validate
    
  - id: create_entity
    name: Creating entity definition
    action: execute
    command: create_entity
    
  - id: generate_endpoints
    name: Generating CRUD endpoints
    action: execute
    command: generate_crud_endpoints

# Error handling strategy
error_handling:
  strategy: stop_on_first_failure
  max_retries: 3
```

### Complete Structure

```yaml
# Workflow metadata (required)
id: workflow-id                    # Unique identifier
name: Workflow Name                # Display name
description: What this does        # Description
version: 1.0.0                     # Version number

# Input prompts (optional)
inputs:
  - id: input_id
    field_name: Field Name
    description: What this is for
    format: Format description
    type: text|number|choice|email|url|path
    required: true|false
    default_value: default_value
    validation:
      type: text|number|email|url|path
      constraints:
        min_length: 1
        max_length: 100
        pattern: regex_pattern
        allowed_values: [value1, value2]
    help_text: Additional help

# Workflow steps (required)
steps:
  - id: step_id
    name: Step Name
    description: What this step does
    action: validate|execute|conditional|parallel
    command: command_name
    timeout: 30s
    retry_policy:
      max_attempts: 3
      backoff_strategy: linear|exponential
      backoff_duration: 1s

# Error handling (optional)
error_handling:
  strategy: stop_on_first_failure|continue_on_failure|skip_failed_steps
  max_retries: 3
  retry_delay: 1s
  on_failure: abort|skip|prompt_user
```

---

## Input Prompt Configuration

### Input Prompt Structure

```yaml
inputs:
  - id: unique_id                    # Unique identifier for this input
    field_name: Display Name         # What to show the user
    description: What this is for    # Explanation
    format: Format description       # Expected format
    type: text                       # Input type
    required: true                   # Is it required?
    default_value: default           # Default if not provided
    validation:                      # Validation rules
      type: text
      constraints:
        min_length: 1
        max_length: 100
    help_text: Additional help       # Help text
```

### Input Types

#### Text Input

```yaml
- id: project_name
  field_name: Project name
  description: Name of the project to create
  format: kebab-case (e.g., my-api, web-app)
  type: text
  required: true
  validation:
    type: text
    constraints:
      min_length: 1
      max_length: 50
      pattern: "^[a-z0-9-]+$"
```

#### Number Input

```yaml
- id: port
  field_name: Port number
  description: Port to listen on
  format: Number between 1000 and 65535
  type: number
  required: false
  default_value: 3000
  validation:
    type: number
    constraints:
      min_value: 1000
      max_value: 65535
```

#### Choice Input

```yaml
- id: technology
  field_name: Technology
  description: Which technology to use
  format: Select from available options
  type: choice
  required: true
  validation:
    type: choice
    constraints:
      allowed_values:
        - rust-axum
        - typescript-nestjs
        - python-fastapi
        - go-gin
        - kotlin-spring-boot
```

#### Email Input

```yaml
- id: email
  field_name: Email address
  description: Your email address
  format: Valid email format (e.g., user@example.com)
  type: email
  required: true
  validation:
    type: email
```

#### URL Input

```yaml
- id: repository_url
  field_name: Repository URL
  description: URL of the Git repository
  format: Valid URL (e.g., https://github.com/user/repo)
  type: url
  required: false
  validation:
    type: url
```

#### Path Input

```yaml
- id: output_path
  field_name: Output path
  description: Where to save the generated files
  format: Valid file path (e.g., src/services/user.service.ts)
  type: path
  required: false
  default_value: ./output
  validation:
    type: path
```

### Optional Inputs

```yaml
- id: description
  field_name: Description
  description: Optional description of the entity
  format: Any text
  type: text
  required: false              # Not required
  default_value: ""            # Default empty string
  help_text: Leave blank if not needed
```

### Inputs with Default Values

```yaml
- id: port
  field_name: Port
  description: Port to listen on
  format: Number
  type: number
  required: false
  default_value: 3000          # Used if not provided
```

---

## Validation Rules Configuration

### Validation Structure

```yaml
validation:
  type: text|number|email|url|path|choice
  constraints:
    min_length: 1              # For text
    max_length: 100            # For text
    min_value: 0               # For numbers
    max_value: 100             # For numbers
    pattern: "^[a-z]+$"        # Regex pattern
    allowed_values:            # For choice
      - value1
      - value2
```

### Text Validation

```yaml
validation:
  type: text
  constraints:
    min_length: 1              # Minimum length
    max_length: 100            # Maximum length
    pattern: "^[A-Z][a-zA-Z0-9]*$"  # Regex pattern
```

**Example: Entity Name**

```yaml
- id: entity_name
  field_name: Entity name
  type: text
  validation:
    type: text
    constraints:
      min_length: 1
      max_length: 100
      pattern: "^[A-Z][a-zA-Z0-9]*$"  # PascalCase
```

### Number Validation

```yaml
validation:
  type: number
  constraints:
    min_value: 0               # Minimum value
    max_value: 65535          # Maximum value
```

**Example: Port Number**

```yaml
- id: port
  field_name: Port
  type: number
  validation:
    type: number
    constraints:
      min_value: 1000
      max_value: 65535
```

### Email Validation

```yaml
validation:
  type: email
  # No additional constraints needed
```

**Example: Email Address**

```yaml
- id: email
  field_name: Email
  type: email
  validation:
    type: email
```

### URL Validation

```yaml
validation:
  type: url
  # No additional constraints needed
```

**Example: Repository URL**

```yaml
- id: repo_url
  field_name: Repository URL
  type: url
  validation:
    type: url
```

### Path Validation

```yaml
validation:
  type: path
  # No additional constraints needed
```

**Example: File Path**

```yaml
- id: output_path
  field_name: Output path
  type: path
  validation:
    type: path
```

### Choice Validation

```yaml
validation:
  type: choice
  constraints:
    allowed_values:
      - option1
      - option2
      - option3
```

**Example: Technology Selection**

```yaml
- id: technology
  field_name: Technology
  type: choice
  validation:
    type: choice
    constraints:
      allowed_values:
        - rust-axum
        - typescript-nestjs
        - python-fastapi
        - go-gin
        - kotlin-spring-boot
```

### Pattern Validation

```yaml
validation:
  type: text
  constraints:
    pattern: "^[a-z0-9-]+$"    # Regex pattern
```

**Common Patterns**

```yaml
# kebab-case (lowercase with hyphens)
pattern: "^[a-z0-9-]+$"

# PascalCase (uppercase first letter)
pattern: "^[A-Z][a-zA-Z0-9]*$"

# snake_case (lowercase with underscores)
pattern: "^[a-z0-9_]+$"

# camelCase (lowercase first letter)
pattern: "^[a-z][a-zA-Z0-9]*$"

# Email-like
pattern: "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$"

# URL-like
pattern: "^https?://.*"

# UUID
pattern: "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
```

---

## Workflow Steps

### Step Structure

```yaml
steps:
  - id: step_id                      # Unique identifier
    name: Step Name                  # Display name
    description: What this does      # Description
    action: validate|execute|conditional|parallel
    command: command_name            # Command to execute
    timeout: 30s                     # Timeout duration
    retry_policy:                    # Retry configuration
      max_attempts: 3
      backoff_strategy: linear|exponential
      backoff_duration: 1s
```

### Validation Step

```yaml
- id: validate_inputs
  name: Validating inputs
  description: Validate all user inputs
  action: validate
  timeout: 5s
```

### Execution Step

```yaml
- id: create_entity
  name: Creating entity
  description: Create the entity definition
  action: execute
  command: create_entity
  timeout: 30s
  retry_policy:
    max_attempts: 3
    backoff_strategy: linear
    backoff_duration: 1s
```

### Conditional Step

```yaml
- id: add_relationships
  name: Adding relationships
  description: Add relationships if specified
  action: conditional
  condition: "inputs.add_relationships == true"
  steps:
    - id: create_relationship
      name: Creating relationship
      action: execute
      command: create_relationship
```

### Parallel Steps

```yaml
- id: generate_all
  name: Generating code
  description: Generate all code artifacts
  action: parallel
  steps:
    - id: generate_endpoints
      name: Generating endpoints
      action: execute
      command: generate_endpoints
    - id: generate_migration
      name: Generating migration
      action: execute
      command: generate_migration
    - id: generate_tests
      name: Generating tests
      action: execute
      command: generate_tests
```

### Step Timeouts

```yaml
- id: long_running_step
  name: Long running operation
  action: execute
  command: long_operation
  timeout: 120s              # 2 minutes
```

### Retry Policy

```yaml
- id: flaky_step
  name: Potentially flaky operation
  action: execute
  command: flaky_operation
  retry_policy:
    max_attempts: 3          # Try up to 3 times
    backoff_strategy: exponential
    backoff_duration: 1s     # Start with 1s, then 2s, then 4s
```

---

## Examples

### Example 1: Create Entity Workflow

```yaml
id: create-entity
name: Create Entity
description: Create a new entity with fields and relationships
version: 1.0.0

inputs:
  - id: entity_name
    field_name: Entity name
    description: Name of the entity to create
    format: PascalCase (e.g., User, Order, Product)
    type: text
    required: true
    validation:
      type: text
      constraints:
        min_length: 1
        max_length: 100
        pattern: "^[A-Z][a-zA-Z0-9]*$"
    help_text: Use PascalCase for entity names

  - id: add_fields
    field_name: Add fields?
    description: Do you want to add fields to this entity?
    format: yes/no
    type: choice
    required: true
    default_value: "yes"
    validation:
      type: choice
      constraints:
        allowed_values: ["yes", "no"]

steps:
  - id: validate_inputs
    name: Validating inputs
    action: validate
    timeout: 5s

  - id: create_entity
    name: Creating entity definition
    action: execute
    command: create_entity
    timeout: 10s

  - id: generate_endpoints
    name: Generating CRUD endpoints
    action: execute
    command: generate_crud_endpoints
    timeout: 30s

  - id: generate_migration
    name: Creating database migration
    action: execute
    command: generate_migration
    timeout: 10s

  - id: run_tests
    name: Running tests
    action: execute
    command: run_tests
    timeout: 60s

error_handling:
  strategy: stop_on_first_failure
  max_retries: 3
```

### Example 2: Create Project Workflow

```yaml
id: create-project
name: Create Project
description: Create a new project from a boilerplate
version: 1.0.0

inputs:
  - id: project_name
    field_name: Project name
    description: Name of the project to create
    format: kebab-case (e.g., my-api, web-app)
    type: text
    required: true
    validation:
      type: text
      constraints:
        min_length: 1
        max_length: 50
        pattern: "^[a-z0-9-]+$"

  - id: technology
    field_name: Technology
    description: Which technology to use
    format: Select from available options
    type: choice
    required: true
    validation:
      type: choice
      constraints:
        allowed_values:
          - rust-axum
          - typescript-nestjs
          - python-fastapi
          - go-gin
          - kotlin-spring-boot

  - id: location
    field_name: Location
    description: Where to create the project
    format: Path relative to workspace root
    type: path
    required: false
    default_value: projects/
    validation:
      type: path

  - id: skip_deps
    field_name: Skip dependency installation?
    description: Skip installing dependencies
    format: yes/no
    type: choice
    required: false
    default_value: "no"
    validation:
      type: choice
      constraints:
        allowed_values: ["yes", "no"]

steps:
  - id: validate_inputs
    name: Validating inputs
    action: validate
    timeout: 5s

  - id: create_project
    name: Creating project structure
    action: execute
    command: create_project
    timeout: 30s

  - id: install_deps
    name: Installing dependencies
    action: conditional
    condition: "inputs.skip_deps != 'yes'"
    steps:
      - id: install
        name: Installing dependencies
        action: execute
        command: install_dependencies
        timeout: 300s
        retry_policy:
          max_attempts: 3
          backoff_strategy: exponential
          backoff_duration: 5s

  - id: run_tests
    name: Running initial tests
    action: execute
    command: run_tests
    timeout: 60s

error_handling:
  strategy: stop_on_first_failure
  max_retries: 3
```

### Example 3: Generate Code Workflow

```yaml
id: generate-code
name: Generate Code
description: Generate code for a project
version: 1.0.0

inputs:
  - id: project_name
    field_name: Project name
    description: Name of the project
    format: kebab-case
    type: text
    required: true
    validation:
      type: text
      constraints:
        pattern: "^[a-z0-9-]+$"

  - id: skip_validation
    field_name: Skip validation?
    description: Skip validation phase
    format: yes/no
    type: choice
    required: false
    default_value: "no"
    validation:
      type: choice
      constraints:
        allowed_values: ["yes", "no"]

steps:
  - id: validate_inputs
    name: Validating inputs
    action: validate
    timeout: 5s

  - id: validate_project
    name: Validating project
    action: conditional
    condition: "inputs.skip_validation != 'yes'"
    steps:
      - id: validate
        name: Validating project metadata
        action: execute
        command: validate_project
        timeout: 30s

  - id: generate_code
    name: Generating code
    action: execute
    command: generate_code
    timeout: 120s

  - id: approval
    name: Awaiting approval
    action: execute
    command: request_approval
    timeout: 300s

  - id: apply_changes
    name: Applying changes
    action: execute
    command: apply_changes
    timeout: 60s

error_handling:
  strategy: stop_on_first_failure
  max_retries: 1
```

---

## Best Practices

### 1. Use Clear, Descriptive Names

```yaml
# Good
- id: entity_name
  field_name: Entity name
  description: Name of the entity to create

# Bad
- id: name
  field_name: Name
  description: Name
```

### 2. Provide Format Examples

```yaml
# Good
format: kebab-case (e.g., my-api, web-app)

# Bad
format: kebab-case
```

### 3. Use Appropriate Input Types

```yaml
# Good - specific type for email
- id: email
  type: email
  validation:
    type: email

# Bad - generic text for email
- id: email
  type: text
  validation:
    type: text
```

### 4. Validate Thoroughly

```yaml
# Good - multiple validation rules
validation:
  type: text
  constraints:
    min_length: 1
    max_length: 100
    pattern: "^[A-Z][a-zA-Z0-9]*$"

# Bad - no validation
validation:
  type: text
```

### 5. Set Reasonable Timeouts

```yaml
# Good - appropriate timeout for operation
- id: generate_code
  action: execute
  command: generate_code
  timeout: 120s

# Bad - too short timeout
- id: generate_code
  action: execute
  command: generate_code
  timeout: 5s
```

### 6. Use Conditional Steps for Optional Operations

```yaml
# Good - conditional step
- id: add_relationships
  action: conditional
  condition: "inputs.add_relationships == true"
  steps:
    - id: create_relationship
      action: execute
      command: create_relationship

# Bad - always execute
- id: create_relationship
  action: execute
  command: create_relationship
```

### 7. Provide Help Text for Complex Inputs

```yaml
# Good - helpful explanation
- id: pattern
  field_name: Validation pattern
  description: Regex pattern for validation
  format: Valid regex pattern
  help_text: |
    Use standard regex syntax.
    Examples:
    - ^[a-z]+$ (lowercase letters only)
    - ^[A-Z][a-zA-Z0-9]*$ (PascalCase)
    - ^[a-z0-9-]+$ (kebab-case)

# Bad - no help
- id: pattern
  field_name: Pattern
  description: Pattern
```

### 8. Use Parallel Steps for Independent Operations

```yaml
# Good - parallel execution
- id: generate_all
  action: parallel
  steps:
    - id: generate_endpoints
      action: execute
      command: generate_endpoints
    - id: generate_migration
      action: execute
      command: generate_migration
    - id: generate_tests
      action: execute
      command: generate_tests

# Bad - sequential execution
- id: generate_endpoints
  action: execute
  command: generate_endpoints
- id: generate_migration
  action: execute
  command: generate_migration
- id: generate_tests
  action: execute
  command: generate_tests
```

### 9. Set Appropriate Default Values

```yaml
# Good - sensible defaults
- id: port
  type: number
  default_value: 3000

- id: location
  type: path
  default_value: projects/

# Bad - no defaults for optional fields
- id: port
  type: number
  required: false
```

### 10. Use Retry Policies for Flaky Operations

```yaml
# Good - retry for potentially flaky operation
- id: install_deps
  action: execute
  command: install_dependencies
  retry_policy:
    max_attempts: 3
    backoff_strategy: exponential
    backoff_duration: 5s

# Bad - no retry
- id: install_deps
  action: execute
  command: install_dependencies
```

---

## See Also

- [User Guide](m6-interactive-workflows-user-guide.md)
- [Troubleshooting Guide](m6-interactive-workflows-troubleshooting.md)
- [CLI Commands Reference](cli-commands.md)

</content>
