# Standards Exception Management — Developer Guide

## Overview

This guide explains how to work with standards exceptions as a developer. When you encounter a standards violation that you cannot or should not fix, you can request an exception to allow the violation temporarily or permanently.

## When to Request an Exception

### Good Reasons to Request an Exception

✓ **External Constraints**: The violation is due to third-party systems or external dependencies

- Example: A third-party API uses snake_case naming, so your integration code must match

✓ **Legacy Code**: The violation is in legacy code that cannot be refactored

- Example: An old module that's scheduled for deprecation

✓ **Temporary Workaround**: The violation is a temporary workaround during a migration

- Example: Using deprecated APIs during a framework upgrade

✓ **Business Requirements**: The violation is required by business logic

- Example: A specific naming convention required by a partner integration

### Bad Reasons to Request an Exception

✗ **Laziness**: You don't want to fix the violation
✗ **Lack of Knowledge**: You don't know how to fix the violation
✗ **Time Pressure**: You're in a hurry and don't want to fix it now
✗ **Disagreement**: You disagree with the standard

**If you disagree with a standard**, discuss it with your team or administrator instead of requesting an exception.

## Understanding Exception Scope

When requesting an exception, you must specify its scope. The scope determines where the exception applies.

### Single File Scope

**Use when**: The violation applies to only one file

**Example**:

```
Standard: naming-conventions
Violation: Variable uses snake_case instead of camelCase
File: src/legacy/old-api-handler.ts
Scope: Single File
```

**Effect**: The exception only applies to `src/legacy/old-api-handler.ts`. Other files must still comply with the standard.

**When to use**:

- Legacy files that cannot be refactored
- Files with external dependencies
- Files that are scheduled for deprecation

### Project Scope

**Use when**: The violation applies to an entire project

**Example**:

```
Standard: naming-conventions
Violation: Project uses snake_case for API responses
Project: integrations/payment-gateway
Scope: Project
```

**Effect**: The exception applies to all files in the `integrations/payment-gateway` project.

**When to use**:

- Third-party integrations with different conventions
- Separate projects with different standards
- Temporary projects during migration

### Workspace Scope

**Use when**: The violation applies across the entire workspace

**Example**:

```
Standard: error-handling
Violation: Using old error handling pattern
Scope: Workspace
Duration: Time-Limited (expires 2025-06-30)
```

**Effect**: The exception applies to all files in all projects.

**When to use**:

- Temporary exceptions during major refactoring
- Workspace-wide migrations
- Temporary workarounds affecting all projects

**⚠️ Warning**: Workspace-scope exceptions are powerful but should be used sparingly. They affect all developers and all projects.

## Understanding Exception Duration

When requesting an exception, you must specify its duration. The duration determines how long the exception remains active.

### Permanent Duration

**Use when**: The exception should remain indefinitely

**Example**:

```
Standard: naming-conventions
Violation: Legacy API requires snake_case
Duration: Permanent
```

**Effect**: The exception never expires and remains active indefinitely.

**When to use**:

- Legacy systems that will never be refactored
- External integrations with fixed conventions
- Permanent workarounds

**⚠️ Warning**: Permanent exceptions should be rare. Most exceptions should be time-limited.

### Time-Limited Duration

**Use when**: The exception should expire after a specific date

**Example**:

```
Standard: error-handling
Violation: Using old error handling during migration
Duration: Time-Limited
Expires: 2025-06-30
```

**Effect**: The exception automatically expires on the specified date. After expiration, violations are blocked again.

**When to use**:

- Temporary workarounds during migration
- Temporary exceptions during refactoring
- Exceptions with a known end date

**Best Practice**: Always use time-limited exceptions unless there's a strong reason for permanent.

## Requesting an Exception

### Via CLI

Use the `wst exception request` command to request an exception:

```bash
wst exception request \
  --standard naming-conventions \
  --scope file \
  --file src/legacy/old-api.ts \
  --duration permanent \
  --rationale "Legacy API handler that cannot be refactored due to external dependencies"
```

**Command Options**:

- `--standard` (required): The standard ID (e.g., `naming-conventions`)
- `--scope` (required): Exception scope (`file`, `project`, or `workspace`)
- `--file` (required for file scope): Path to the file
- `--project` (required for project scope): Project name
- `--duration` (required): Duration type (`permanent` or `time-limited`)
- `--expires` (required for time-limited): Expiration date (YYYY-MM-DD format)
- `--rationale` (required): Reason for the exception
- `--notes` (optional): Additional notes

**Example with Time-Limited Duration**:

```bash
wst exception request \
  --standard error-handling \
  --scope workspace \
  --duration time-limited \
  --expires 2025-06-30 \
  --rationale "Temporary workaround during async/await migration"
```

### Via API

Request an exception programmatically:

```rust
let request = ExceptionRequest {
    developer: "alice@example.com".to_string(),
    standard_id: "naming-conventions".to_string(),
    violation_id: "violation-12345".to_string(),
    rationale: "Legacy API handler that cannot be refactored due to external dependencies".to_string(),
    scope: ExceptionScope::File(PathBuf::from("src/legacy/old-api.ts")),
    duration: ExceptionDuration::Permanent,
};

let exception_id = exception_manager.request_exception(request).await?;
println!("Exception requested: {}", exception_id);
```

### Via Web UI

If your workspace has a web UI:

1. Navigate to Standards → Exceptions
2. Click "Request Exception"
3. Fill in the form:
   - Select standard
   - Choose scope (file, project, workspace)
   - Enter file/project name (if applicable)
   - Choose duration (permanent or time-limited)
   - Enter expiration date (if time-limited)
   - Enter rationale
4. Click "Submit"

## Tracking Your Exception Request

### Check Request Status

View the status of your exception request:

```bash
wst exception status --request-id exc-req-12345
```

**Output**:

```
Exception Request Status

Request ID: exc-req-12345
Standard: naming-conventions
File: src/legacy/old-api.ts
Scope: single-file
Duration: permanent
Status: pending
Created: 2025-01-15 10:30:00 UTC
Requested by: alice@example.com

Waiting for approval from: admin@example.com
```

### List Your Requests

View all your exception requests:

```bash
wst exception list --developer alice@example.com
```

**Output**:

```
Your Exception Requests (3 total)

1. Request ID: exc-req-12345
   Standard: naming-conventions
   Status: pending
   Created: 2025-01-15 10:30:00 UTC

2. Request ID: exc-req-12346
   Standard: error-handling
   Status: approved
   Created: 2025-01-14 14:20:00 UTC
   Approved: 2025-01-14 16:45:00 UTC

3. Request ID: exc-req-12347
   Standard: documentation
   Status: rejected
   Created: 2025-01-13 09:15:00 UTC
   Rejection Reason: This violation can be fixed by adding JSDoc comments
```

### Receive Notifications

When your exception request is reviewed:

1. **Approved**: You'll receive a notification that your exception was approved
2. **Rejected**: You'll receive a notification with the rejection reason
3. **Modification Requested**: You'll receive feedback on how to modify your request

## Responding to Feedback

### If Your Request is Rejected

If your request is rejected:

1. Read the rejection reason carefully
2. Consider the feedback
3. Decide whether to:
   - **Fix the violation**: Address the underlying issue instead
   - **Resubmit**: Modify your request and resubmit
   - **Discuss**: Talk to the administrator about the decision

### If Modifications are Requested

If modifications are requested:

1. Read the feedback carefully
2. Modify your request accordingly
3. Resubmit with the same request ID:

```bash
wst exception request \
  --request-id exc-req-12345 \
  --scope file \
  --file src/legacy/old-api.ts \
  --duration time-limited \
  --expires 2025-06-30 \
  --rationale "Legacy API handler that will be refactored by June 30, 2025"
```

## Working with Approved Exceptions

### Using Your Exception

Once your exception is approved:

1. The violation is no longer blocked
2. You can generate code with the violation
3. The exception is logged for audit purposes
4. The violation is tracked in compliance reports

### Monitoring Exception Expiration

If your exception is time-limited:

1. Note the expiration date
2. Plan to fix the violation before expiration
3. Request a renewal if needed before expiration
4. After expiration, violations are blocked again

### Renewing an Exception

If your time-limited exception is about to expire:

```bash
wst exception renew \
  --exception-id exc-12345 \
  --new-expires 2025-09-30 \
  --reason "Migration is taking longer than expected"
```

## Best Practices for Developers

### 1. Request Exceptions Sparingly

- Only request exceptions when necessary
- Try to fix violations first
- Use exceptions as a last resort

### 2. Provide Clear Rationale

- Explain why the violation exists
- Explain why it cannot be fixed
- Provide context for the administrator

**Good Rationale**:
> "This file integrates with a third-party payment API that uses snake_case naming conventions. We cannot change the API's naming, so our integration code must match their conventions."

**Bad Rationale**:
> "I don't want to fix this"

### 3. Use Appropriate Scope

- Use the narrowest scope possible
- File scope for single files
- Project scope for entire projects
- Workspace scope only when necessary

### 4. Use Time-Limited Duration

- Use permanent only when justified
- Set realistic expiration dates
- Plan to fix violations before expiration
- Request renewal if needed

### 5. Document Your Exceptions

- Keep track of your exceptions
- Document why each exception exists
- Plan for fixing violations
- Review exceptions regularly

### 6. Communicate with Your Team

- Discuss exceptions with your team
- Share the rationale
- Coordinate on fixes
- Help others understand standards

### 7. Fix Violations When Possible

- Try to fix violations instead of requesting exceptions
- Use exceptions only when fixing is not possible
- Plan to fix violations before exception expiration
- Improve code quality over time

## Common Exception Scenarios

### Scenario 1: Legacy Code Integration

**Situation**: You're integrating with a legacy system that uses snake_case naming.

**Solution**:

```bash
wst exception request \
  --standard naming-conventions \
  --scope file \
  --file src/integrations/legacy-system.ts \
  --duration permanent \
  --rationale "Integration with legacy system that uses snake_case naming. Cannot change external API."
```

**Best Practice**: Use file scope and permanent duration since the external API won't change.

### Scenario 2: Temporary Migration Workaround

**Situation**: You're migrating from old error handling to new error handling, and need a temporary workaround.

**Solution**:

```bash
wst exception request \
  --standard error-handling \
  --scope project \
  --project services/auth \
  --duration time-limited \
  --expires 2025-06-30 \
  --rationale "Temporary workaround during migration from callback-based to async/await error handling. Will be fixed by June 30."
```

**Best Practice**: Use project scope and time-limited duration with a specific end date.

### Scenario 3: Deprecated Code Scheduled for Removal

**Situation**: You have deprecated code that will be removed soon, but it still has violations.

**Solution**:

```bash
wst exception request \
  --standard documentation \
  --scope file \
  --file src/deprecated/old-module.ts \
  --duration time-limited \
  --expires 2025-03-31 \
  --rationale "Deprecated module scheduled for removal on March 31, 2025. Not worth fixing documentation."
```

**Best Practice**: Use file scope and time-limited duration matching the removal date.

### Scenario 4: Third-Party Library Integration

**Situation**: You're integrating with a third-party library that doesn't follow your standards.

**Solution**:

```bash
wst exception request \
  --standard code-complexity \
  --scope project \
  --project integrations/analytics-sdk \
  --duration permanent \
  --rationale "Integration with third-party analytics SDK. Code complexity violations are in SDK wrapper code that mirrors SDK structure."
```

**Best Practice**: Use project scope and permanent duration since the third-party library won't change.

## Troubleshooting

### My Request is Pending

If your request is pending:

1. Check the status: `wst exception status --request-id exc-req-12345`
2. Wait for administrator review
3. Check for notifications
4. Contact administrator if it's been too long

### My Request was Rejected

If your request was rejected:

1. Read the rejection reason
2. Consider the feedback
3. Decide whether to fix the violation or resubmit
4. Contact administrator if you disagree

### My Exception Expired

If your exception expired:

1. Violations are now blocked again
2. Fix the violations or request a renewal
3. Request renewal: `wst exception renew --exception-id exc-12345`
4. Contact administrator if you need help

### I Can't Find My Request

If you can't find your request:

1. List all your requests: `wst exception list --developer your-email`
2. Search by standard: `wst exception list --standard naming-conventions`
3. Check the request ID
4. Contact administrator for help

## Related Documentation

- [Administrator Guide](./standards-exception-admin-guide.md) — For administrators managing exceptions
- [User Guide](./standards-exception-user-guide.md) — General exception management guide
- [Reporting Guide](./standards-exception-reporting-guide.md) — For viewing exception reports
- [Examples](./standards-exception-examples.md) — Example exception workflows
- [API Reference](./api-reference.md#exceptions) — Complete API documentation
- [CLI Reference](./cli-commands.md#exception) — Complete CLI documentation

---

**Last Updated**: November 20, 2025
