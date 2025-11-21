# Standards Exception Management — User Guide

## Overview

This guide explains how to request exceptions to standards violations when you encounter legitimate use cases that don't conform to workspace standards.

## When to Request an Exception

Request an exception when:

- You have a legitimate business or technical reason for a standards violation
- The violation cannot be resolved by refactoring or alternative approaches
- The exception is temporary or scoped to specific files/projects
- You want to document the reason for the violation

**Do NOT request an exception for**:

- Violations that can be easily fixed
- Violations that indicate code quality issues
- Violations that are part of a larger refactoring effort
- Violations that should be addressed through standards updates

## Exception Scope Options

When requesting an exception, you must specify its scope:

### Single File

**Use when**: The violation applies to a specific file only

**Example**: A legacy file that cannot be refactored due to dependencies

```
Scope: Single File
File: src/legacy/old-api-handler.ts
```

**Applies to**: Only the specified file

### Project

**Use when**: The violation applies to an entire project

**Example**: A third-party integration that doesn't follow your naming conventions

```
Scope: Project
Project: integrations/payment-gateway
```

**Applies to**: All files in the specified project

### Workspace

**Use when**: The violation applies across the entire workspace

**Example**: A temporary exception during a major refactoring

```
Scope: Workspace
```

**Applies to**: All files in all projects

## Exception Duration Options

When requesting an exception, you must specify its duration:

### Permanent

**Use when**: The exception should remain indefinitely

**Example**: A legacy system that will never be refactored

```
Duration: Permanent
```

**Effect**: Exception never expires

### Time-Limited

**Use when**: The exception should expire after a specific date

**Example**: A temporary workaround during a migration

```
Duration: Time-Limited
Expires: 2025-06-30
```

**Effect**: Exception automatically expires on the specified date

## Requesting an Exception

### Via CLI

Use the `wst exception request` command to request an exception:

```bash
wst exception request \
  --standard naming-conventions \
  --file src/legacy/old-api.ts \
  --scope single-file \
  --duration permanent \
  --rationale "Legacy API handler that cannot be refactored due to external dependencies"
```

**Command Options**:

- `--standard`: The standard being violated (required)
- `--file`: The file with the violation (required)
- `--scope`: Exception scope: `single-file`, `project`, or `workspace` (required)
- `--duration`: Exception duration: `permanent` or `time-limited` (required)
- `--expires`: Expiration date for time-limited exceptions (required if duration is time-limited)
- `--rationale`: Reason for the exception (required)

### Via API

Send a POST request to create an exception request:

```bash
curl -X POST http://localhost:3000/api/exceptions/requests \
  -H "Content-Type: application/json" \
  -d '{
    "standard_id": "naming-conventions",
    "violation_location": {
      "file": "src/legacy/old-api.ts",
      "line": 42,
      "column": 0
    },
    "scope": "single-file",
    "duration": "permanent",
    "rationale": "Legacy API handler that cannot be refactored due to external dependencies"
  }'
```

**Request Body**:

```json
{
  "standard_id": "string",           // ID of the standard being violated
  "violation_location": {
    "file": "string",                // File path with violation
    "line": "number",                // Line number (optional)
    "column": "number"               // Column number (optional)
  },
  "scope": "single-file|project|workspace",  // Exception scope
  "duration": "permanent|time-limited",      // Exception duration
  "expires_at": "ISO 8601 date",    // Required if duration is time-limited
  "rationale": "string"              // Reason for exception (required)
}
```

## Writing a Good Rationale

Your rationale is critical for administrator review. Write a clear, concise explanation that includes:

1. **What**: What is the violation?
2. **Why**: Why can't you fix it?
3. **Impact**: What's the business or technical impact?
4. **Duration**: How long is this needed?

### Good Examples

**Example 1: Legacy System**

```
Standard: naming-conventions
Violation: Function names use snake_case instead of camelCase

Rationale: This is a legacy API handler that integrates with an external 
payment system. The external system requires snake_case function names 
for webhook callbacks. Refactoring would break the integration. This 
exception is permanent as the external system cannot be changed.
```

**Example 2: Temporary Workaround**

```
Standard: error-handling
Violation: Missing error handling in async operation

Rationale: Temporary workaround during migration from callback-based 
to async/await. The error handling will be added when the migration 
is complete. This exception expires on 2025-06-30 when the migration 
is scheduled to finish.
```

**Example 3: Third-Party Code**

```
Standard: code-complexity
Violation: Function exceeds complexity threshold

Rationale: This is generated code from a third-party code generator 
that we cannot modify. The generated code is correct and tested by 
the third party. We cannot refactor generated code as it would be 
overwritten on the next generation.
```

### Poor Examples (Avoid These)

❌ "This is too hard to fix"

- Doesn't explain why it's hard
- Doesn't provide business context

❌ "I'll fix it later"

- Vague timeline
- No commitment

❌ "Everyone else does this"

- Doesn't justify the exception
- Doesn't explain the violation

## Checking Request Status

### Via CLI

Check the status of your exception request:

```bash
wst exception status --request-id <request-id>
```

**Output**:

```
Request ID: exc-req-12345
Status: Pending
Standard: naming-conventions
File: src/legacy/old-api.ts
Scope: single-file
Duration: permanent
Rationale: Legacy API handler that cannot be refactored...
Created: 2025-01-15 10:30:00 UTC
```

### Via API

Get request details:

```bash
curl http://localhost:3000/api/exceptions/requests/<request-id>
```

**Response**:

```json
{
  "id": "exc-req-12345",
  "status": "pending",
  "standard_id": "naming-conventions",
  "violation_location": {
    "file": "src/legacy/old-api.ts",
    "line": 42,
    "column": 0
  },
  "scope": "single-file",
  "duration": "permanent",
  "rationale": "Legacy API handler that cannot be refactored...",
  "created_at": "2025-01-15T10:30:00Z",
  "updated_at": "2025-01-15T10:30:00Z"
}
```

## Request Status Values

- **Pending**: Waiting for administrator review
- **Approved**: Exception has been approved and is now active
- **Rejected**: Exception was rejected; see rejection reason
- **Modification Requested**: Administrator requested changes; resubmit with modifications

## What Happens After You Request

1. **Validation**: Your request is validated for completeness
2. **Routing**: Your request is routed to workspace administrators
3. **Review**: Administrators review your request and rationale
4. **Decision**: Administrators approve, reject, or request modifications
5. **Notification**: You receive notification of the decision
6. **Activation**: If approved, the exception becomes active immediately

## Responding to Modification Requests

If an administrator requests modifications:

1. Review the feedback provided
2. Update your rationale or scope as requested
3. Resubmit your request with the same request ID

```bash
wst exception request \
  --request-id exc-req-12345 \
  --rationale "Updated rationale addressing administrator feedback..."
```

## Exception Enforcement

Once your exception is approved:

- The violation will no longer block code generation
- The exception applies only to the specified scope
- The exception remains active until it expires (if time-limited)
- Your exception usage is logged for audit purposes

### Example: Exception in Action

**Before Exception**:

```
$ wst validate
Error: naming-conventions violation in src/legacy/old-api.ts:42
  Function 'get_user_data' uses snake_case instead of camelCase
  Suggestion: Rename to 'getUserData'
```

**After Exception Approved**:

```
$ wst validate
✓ Validation passed
  Note: 1 violation allowed by exception (naming-conventions in src/legacy/old-api.ts)
```

## Best Practices

1. **Be Specific**: Include exact file paths and line numbers
2. **Provide Context**: Explain the business or technical reason
3. **Set Realistic Duration**: Use time-limited exceptions for temporary issues
4. **Document Decisions**: Keep your rationale clear for future reference
5. **Review Regularly**: Check if exceptions can be removed as code improves

## Troubleshooting

### Request Rejected

If your request is rejected:

1. Review the rejection reason provided by the administrator
2. Address the concerns raised
3. Resubmit with an updated rationale

### Request Pending Too Long

If your request is pending for more than 24 hours:

1. Check the request status
2. Contact your workspace administrator
3. Provide additional context if needed

### Exception Not Applied

If your exception was approved but violations are still blocked:

1. Verify the exception scope matches your violation location
2. Check if the exception has expired
3. Verify the standard ID matches exactly
4. Contact your workspace administrator

## Related Documentation

- [Administrator Guide](./standards-exception-admin-guide.md) — For administrators managing exceptions
- [Reporting Guide](./standards-exception-reporting-guide.md) — For viewing exception reports
- [API Reference](./api-reference.md#exceptions) — Complete API documentation
- [CLI Reference](./cli-commands.md#exception) — Complete CLI documentation

---

**Last Updated**: November 20, 2025
