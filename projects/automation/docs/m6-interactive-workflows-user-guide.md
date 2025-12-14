# M6-2: Interactive Workflows — User Guide

This guide explains how to use interactive workflows in the AutoHelper CLI tool. Interactive workflows provide a guided, step-by-step experience for complex automation tasks.

## Table of Contents

1. [Overview](#overview)
2. [Getting Started](#getting-started)
3. [Input Prompts](#input-prompts)
4. [Input Validation](#input-validation)
5. [Progress Feedback](#progress-feedback)
6. [Workflow Summary](#workflow-summary)
7. [Common Workflows](#common-workflows)
8. [Tips and Best Practices](#tips-and-best-practices)
9. [Troubleshooting](#troubleshooting)

---

## Overview

Interactive workflows guide you through complex tasks by:

1. **Prompting for inputs**: The system asks for required information step-by-step
2. **Validating inputs**: Each input is validated immediately with clear error messages
3. **Providing progress feedback**: You see real-time updates as the workflow executes
4. **Displaying a summary**: After completion, you get a comprehensive summary of what was done

### When to Use Interactive Workflows

Use interactive workflows when:

- You're unsure about required parameters
- You want guided step-by-step execution
- You prefer to be prompted rather than remembering all options
- You want real-time feedback during execution

### When to Use Non-Interactive Mode

Use non-interactive mode (with all parameters specified) when:

- You know all required parameters
- You're automating the command in a script
- You want faster execution without prompts
- You're integrating with other tools

---

## Getting Started

### Running an Interactive Workflow

To start an interactive workflow, run a command without specifying all required parameters:

```bash
# Interactive mode - you'll be prompted for inputs
wst entity add my-api

# Non-interactive mode - all parameters specified
wst entity add my-api --name User
```

### Example: Creating an Entity Interactively

```bash
$ wst entity add my-api

? Entity name: User
? Add fields? (yes/no): yes
? Field name: id
? Field type: UUID
? Required? (yes/no): yes
? Unique? (yes/no): yes
? Add another field? (yes/no): yes
? Field name: name
? Field type: String
? Required? (yes/no): yes
? Unique? (yes/no): no
? Add another field? (yes/no): no

✓ Entity 'User' created successfully
```

---

## Input Prompts

### Understanding Prompts

Each prompt displays:

1. **Field name**: What information is being requested
2. **Description**: Why this information is needed
3. **Format**: What format the input should be in
4. **Optional indicator**: Whether the field is optional
5. **Default value**: If a default is available

### Example Prompt

```
? Project name (kebab-case, e.g., my-api): 
```

Breaking this down:

- `?` - This is a prompt
- `Project name` - The field being requested
- `(kebab-case, e.g., my-api)` - Format and example
- `:` - Ready for input

### Input Types

Different prompts accept different input types:

#### Text Input

```
? Entity name: User
```

Enter any text. Press Enter to submit.

#### Choice Input

```
? Technology (1-5):
  1) rust-axum
  2) typescript-nestjs
  3) python-fastapi
  4) go-gin
  5) kotlin-spring-boot
? Technology: 1
```

Enter the number of your choice or the choice name.

#### Yes/No Input

```
? Add fields? (yes/no): yes
```

Enter `yes`, `no`, `y`, or `n`.

#### Multiline Input

```
? Description (press Ctrl+D when done):
This is a multi-line
description that spans
multiple lines
```

Enter multiple lines. Press Ctrl+D (or Ctrl+Z on Windows) to finish.

#### Optional Input

```
? Email (optional, press Enter to skip): 
```

Press Enter to skip optional fields. A default value will be used if available.

---

## Input Validation

### What Gets Validated

The system validates:

- **Type**: Is the input the correct type? (text, number, email, etc.)
- **Length**: Is the input within the allowed length? (min/max characters)
- **Format**: Does the input match the required format? (email, URL, path, etc.)
- **Allowed values**: Is the input one of the allowed values?

### Validation Error Messages

When validation fails, you see a clear error message:

```
? Project name: my-project!

✗ Invalid project name
  Error: Project names must use kebab-case (lowercase letters, numbers, hyphens)
  Example: my-api, web-app, backend-service
  
? Project name: my-project
```

### Understanding Error Messages

Error messages include:

1. **What's wrong**: The specific validation rule that failed
2. **Why it matters**: Why this validation exists
3. **How to fix it**: What format or values are allowed
4. **Example**: An example of a valid input

### Re-prompting on Validation Failure

If your input fails validation, the system automatically re-prompts:

```
? Email: invalid-email

✗ Invalid email format
  Error: Email must be a valid email address
  Example: user@example.com
  
? Email: user@example.com
✓ Valid email
```

You can try again up to 3 times. After 3 failures, the workflow aborts.

### Common Validation Rules

#### Project Names

- **Format**: kebab-case (lowercase letters, numbers, hyphens)
- **Length**: 1-50 characters
- **Examples**: `my-api`, `web-app`, `backend-service`

```
? Project name: MyProject
✗ Invalid project name
  Error: Project names must use kebab-case
  
? Project name: my-project
✓ Valid
```

#### Entity Names

- **Format**: PascalCase (uppercase first letter, no spaces)
- **Length**: 1-100 characters
- **Examples**: `User`, `Order`, `Product`

```
? Entity name: user
✗ Invalid entity name
  Error: Entity names must use PascalCase
  
? Entity name: User
✓ Valid
```

#### Email Addresses

- **Format**: Valid email format
- **Examples**: `user@example.com`, `john.doe@company.co.uk`

```
? Email: user@invalid
✗ Invalid email format
  Error: Email must be a valid email address
  
? Email: user@example.com
✓ Valid
```

#### File Paths

- **Format**: Valid file path
- **Examples**: `src/services/user.service.ts`, `./config/app.yaml`

```
? File path: src/services/user.service.ts
✓ Valid
```

#### URLs

- **Format**: Valid URL format
- **Examples**: `https://example.com`, `http://localhost:3000`

```
? URL: https://example.com
✓ Valid
```

---

## Progress Feedback

### Understanding Progress Display

During workflow execution, you see:

1. **Current step**: What step is currently running
2. **Progress indicator**: How many steps are complete
3. **Status messages**: Success or failure of each step

### Example Progress Display

```
Executing workflow: Create Entity

Step 1 of 5: Validating inputs
✓ Complete (0.2s)

Step 2 of 5: Creating entity definition
⏳ Running...
```

After completion:

```
Executing workflow: Create Entity

Step 1 of 5: Validating inputs
✓ Complete (0.2s)

Step 2 of 5: Creating entity definition
✓ Complete (0.5s)

Step 3 of 5: Generating CRUD endpoints
✓ Complete (1.2s)

Step 4 of 5: Creating database migration
✓ Complete (0.8s)

Step 5 of 5: Running tests
✓ Complete (2.1s)

Workflow complete! (4.8s total)
```

### Progress Indicators

Different indicators show different states:

- `⏳` - Step is currently running
- `✓` - Step completed successfully
- `✗` - Step failed
- `⚠` - Step completed with warnings

### Long-Running Operations

For operations that take more than a few seconds, you see periodic updates:

```
Step 3 of 5: Generating code
⏳ Running... (5s elapsed)
⏳ Running... (10s elapsed)
⏳ Running... (15s elapsed)
✓ Complete (18.3s)
```

This prevents the appearance of the tool being stuck.

---

## Workflow Summary

### Understanding the Summary

After a workflow completes, you see a comprehensive summary showing:

1. **Workflow name**: What workflow was executed
2. **Execution time**: How long it took
3. **Step results**: Status of each step
4. **Success/failure counts**: How many steps succeeded/failed
5. **Recommendations**: Next steps or actions

### Example Summary - Success

```
╔════════════════════════════════════════════════════════════════╗
║                    WORKFLOW SUMMARY                           ║
╚════════════════════════════════════════════════════════════════╝

Workflow: Create Entity
Status: ✓ SUCCESS
Duration: 4.8 seconds
Started: 2024-01-15 14:30:00
Completed: 2024-01-15 14:30:04

STEPS EXECUTED:
  ✓ Step 1: Validating inputs (0.2s)
  ✓ Step 2: Creating entity definition (0.5s)
  ✓ Step 3: Generating CRUD endpoints (1.2s)
  ✓ Step 4: Creating database migration (0.8s)
  ✓ Step 5: Running tests (2.1s)

RESULTS:
  Total Steps: 5
  Successful: 5
  Failed: 0
  Success Rate: 100%

NEXT STEPS:
  1. Review the generated entity: wst entity show my-api User
  2. Add more fields if needed: wst entity add my-api
  3. Generate API endpoints: wst generate-code my-api
  4. Run tests: wst test my-api

RECOMMENDATIONS:
  • Consider adding validation rules to the User entity
  • Add relationships to other entities if needed
  • Review the generated database migration before deploying
```

### Example Summary - Partial Failure

```
╔════════════════════════════════════════════════════════════════╗
║                    WORKFLOW SUMMARY                           ║
╚════════════════════════════════════════════════════════════════╝

Workflow: Create Entity
Status: ⚠ PARTIAL SUCCESS
Duration: 3.2 seconds
Started: 2024-01-15 14:30:00
Completed: 2024-01-15 14:30:03

STEPS EXECUTED:
  ✓ Step 1: Validating inputs (0.2s)
  ✓ Step 2: Creating entity definition (0.5s)
  ✓ Step 3: Generating CRUD endpoints (1.2s)
  ✗ Step 4: Creating database migration (0.8s)
    Error: Migration file already exists
  ⊘ Step 5: Running tests (skipped due to previous failure)

RESULTS:
  Total Steps: 5
  Successful: 3
  Failed: 1
  Skipped: 1
  Success Rate: 60%

FAILURE DETAILS:
  Step 4: Creating database migration
  Error: Migration file already exists at migrations/2024_01_15_create_users_table.sql
  
  This can happen if:
  • The entity was already created previously
  • A migration with the same name exists
  • The migration directory has conflicting files

RECOVERY OPTIONS:
  1. Delete the existing migration: rm migrations/2024_01_15_create_users_table.sql
  2. Retry the workflow: wst entity add my-api --name User --force
  3. Use a different entity name: wst entity add my-api --name User2

RECOMMENDATIONS:
  • Check for existing migrations before retrying
  • Use --force flag to overwrite existing files if appropriate
  • Review the migration directory for conflicts
```

### Example Summary - Complete Failure

```
╔════════════════════════════════════════════════════════════════╗
║                    WORKFLOW SUMMARY                           ║
╚════════════════════════════════════════════════════════════════╝

Workflow: Create Entity
Status: ✗ FAILED
Duration: 0.5 seconds
Started: 2024-01-15 14:30:00
Completed: 2024-01-15 14:30:00

STEPS EXECUTED:
  ✗ Step 1: Validating inputs (0.5s)
    Error: Invalid entity name 'user'

RESULTS:
  Total Steps: 5
  Successful: 0
  Failed: 1
  Skipped: 4
  Success Rate: 0%

FAILURE DETAILS:
  Step 1: Validating inputs
  Error: Invalid entity name 'user'
  
  Entity names must use PascalCase (e.g., User, Order, Product)
  
  This can happen if:
  • Entity name is not in PascalCase
  • Entity name contains invalid characters
  • Entity name is too long (max 100 characters)

RECOVERY OPTIONS:
  1. Retry with correct entity name: wst entity add my-api --name User
  2. Use interactive mode for guidance: wst entity add my-api
  3. Check entity naming rules: wst help entity add

RECOMMENDATIONS:
  • Use PascalCase for entity names (User, Order, Product)
  • Avoid special characters and spaces
  • Keep entity names concise but descriptive
```

---

## Common Workflows

### Creating a New Project

```bash
$ wst scaffold

? Project name: my-api
? Technology (1-5):
  1) rust-axum
  2) typescript-nestjs
  3) python-fastapi
  4) go-gin
  5) kotlin-spring-boot
? Technology: 1
? Location (default: projects/): projects/
? Skip dependency installation? (yes/no): no
? Skip initial tests? (yes/no): no

✓ Project 'my-api' created successfully
```

### Adding an Entity

```bash
$ wst entity add my-api

? Entity name: User
? Add fields? (yes/no): yes
? Field name: id
? Field type (1-5):
  1) UUID
  2) String
  3) Number
  4) Boolean
  5) Timestamp
? Field type: 1
? Required? (yes/no): yes
? Unique? (yes/no): yes
? Add another field? (yes/no): yes
? Field name: name
? Field type: 2
? Required? (yes/no): yes
? Unique? (yes/no): no
? Add another field? (yes/no): no

✓ Entity 'User' created successfully
```

### Generating Code

```bash
$ wst generate-code my-api

Generating code for my-api...

✓ Validation passed
✓ Code generated (15 files)
✓ Metadata updated

⚠ Approval required for:
  - New entity: Order
  - New API endpoints: 5
  - Database migration: create_orders_table

Review changes:
  wst diff my-api

Approve? (yes/no/review): yes

✓ Changes approved
✓ Code applied (3 new files, 2 modified)
✓ Metadata updated
✓ Audit trail created

Generation complete!
```

---

## Tips and Best Practices

### 1. Use Interactive Mode When Learning

When you're new to a workflow, use interactive mode to get guidance:

```bash
# Interactive - you'll be prompted for each step
wst entity add my-api

# Non-interactive - requires knowing all parameters
wst entity add my-api --name User --fields id:UUID,name:String
```

### 2. Review Changes Before Approval

Always review changes before approving:

```bash
# See what will change
wst diff my-api

# Review the changes, then approve
wst approve my-api
```

### 3. Use Verbose Mode for Debugging

If something goes wrong, use verbose mode to see more details:

```bash
# Show detailed progress
wst generate-code my-api --verbose

# Show detailed test output
wst test my-api --verbose
```

### 4. Save Time with Non-Interactive Mode

Once you know the parameters, use non-interactive mode:

```bash
# Faster - no prompts
wst entity add my-api --name User

# Slower - interactive prompts
wst entity add my-api
```

### 5. Use --force to Skip Confirmations

For automated scripts, use --force to skip confirmation prompts:

```bash
# Skip confirmation
wst entity remove my-api User --force

# Requires confirmation
wst entity remove my-api User
```

### 6. Check Help for More Options

Each command has detailed help:

```bash
# Show help for a command
wst entity add --help

# Show help for the main tool
wst --help
```

### 7. Use Filtering for Large Workspaces

When working with many projects, use filtering:

```bash
# Run tests only for projects matching "api"
wst test --filter "api"

# Run linters only for projects matching "web"
wst lint --filter "web"
```

---

## Troubleshooting

### Workflow Stuck or Hanging

If a workflow appears to be stuck:

1. **Wait a bit longer**: Some operations take time
2. **Check for prompts**: You might be waiting for input
3. **Press Ctrl+C**: Cancel the workflow
4. **Check logs**: Look for error messages

```bash
# Cancel a stuck workflow
Ctrl+C

# Check what went wrong
wst workflow status my-api
```

### Validation Keeps Failing

If validation keeps failing:

1. **Read the error message carefully**: It explains what's wrong
2. **Check the format**: Make sure you're using the right format
3. **Try the example**: Use the example provided in the error message
4. **Ask for help**: Use `--help` to see more information

```bash
# Get help for a command
wst entity add --help

# Try again with correct format
wst entity add my-api --name User
```

### Workflow Fails Partway Through

If a workflow fails partway through:

1. **Read the failure message**: It explains what went wrong
2. **Follow the recovery options**: The summary provides next steps
3. **Fix the issue**: Address the underlying problem
4. **Retry**: Run the workflow again

```bash
# Check the summary for recovery options
# Follow the recommended steps
# Retry the workflow
wst entity add my-api --name User
```

### Can't Find a Command

If you can't find a command:

1. **Check the help**: Use `--help` to see available commands
2. **Check the documentation**: See the CLI Commands Reference
3. **Check your spelling**: Make sure you spelled the command correctly

```bash
# Show all available commands
wst --help

# Show help for a specific command
wst entity --help
```

### Permission Denied

If you see "permission denied":

1. **Check file permissions**: Make sure you have write access
2. **Check directory permissions**: Make sure the directory is writable
3. **Run with appropriate permissions**: You might need elevated privileges

```bash
# Check permissions
ls -la projects/

# Fix permissions if needed
chmod 755 projects/
```

---

## See Also

- [Workflow Definition Guide](m6-interactive-workflows-definition-guide.md)
- [Troubleshooting Guide](m6-interactive-workflows-troubleshooting.md)
- [CLI Commands Reference](cli-commands.md)
- [Error Codes Reference](error-codes.md)

</content>
