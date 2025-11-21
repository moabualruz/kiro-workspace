# Standards Exception Management — Example Workflows

## Overview

This document provides real-world examples of exception workflows, from request through approval and enforcement.

## Example 1: Legacy System Integration

### Scenario

Alice is working on integrating a payment gateway that requires snake_case function names for webhook callbacks. The workspace standard requires camelCase naming. The external system cannot be changed, and refactoring would break the integration.

### Step 1: Developer Encounters Violation

Alice runs validation and encounters a naming convention violation:

```bash
$ wst validate
Error: naming-conventions violation in src/integrations/payment-gateway.ts:42
  Function 'get_payment_status' uses snake_case instead of camelCase
  Suggestion: Rename to 'getPaymentStatus'
```

### Step 2: Developer Requests Exception

Alice requests an exception with a clear rationale:

```bash
wst exception request \
  --standard naming-conventions \
  --file src/integrations/payment-gateway.ts \
  --scope single-file \
  --duration permanent \
  --rationale "This file integrates with the Stripe payment gateway, which requires snake_case function names for webhook callbacks. The external system cannot be modified, and refactoring would break the integration. This exception is permanent as the external system constraint is permanent."
```

**Output**:

```
Exception request created successfully
Request ID: exc-req-12345
Status: Pending
Developer: alice@example.com
Standard: naming-conventions
File: src/integrations/payment-gateway.ts
Scope: single-file
Duration: permanent
Created: 2025-01-15 10:30:00 UTC

Next steps:
1. Wait for administrator review
2. Check status with: wst exception status --request-id exc-req-12345
3. You will be notified when the request is reviewed
```

### Step 3: Administrator Reviews Request

Admin reviews the pending requests:

```bash
wst exception admin pending
```

**Output**:

```
Pending Exception Requests (1 total)

1. Request ID: exc-req-12345
   Developer: alice@example.com
   Standard: naming-conventions
   File: src/integrations/payment-gateway.ts
   Scope: single-file
   Duration: permanent
   Rationale: This file integrates with the Stripe payment gateway, which requires snake_case function names for webhook callbacks...
   Created: 2025-01-15 10:30:00 UTC
```

Admin evaluates the request:

- **Legitimacy**: ✓ External system constraint is valid
- **Scope**: ✓ Single file is appropriate
- **Duration**: ✓ Permanent is justified
- **Alternatives**: ✗ No alternatives (external system requirement)
- **Risk**: ✓ Low risk (isolated to single file)

### Step 4: Administrator Approves Exception

Admin approves the exception:

```bash
wst exception admin approve \
  --request-id exc-req-12345 \
  --notes "Approved: External payment gateway requires snake_case naming for webhooks. Constraint is permanent and cannot be changed."
```

**Output**:

```
Exception approved successfully
Exception ID: exc-12345
Request ID: exc-req-12345
Status: active
Developer: alice@example.com
Standard: naming-conventions
Scope: single-file
Duration: permanent
Approver: admin@example.com
Approval Timestamp: 2025-01-15 14:30:00 UTC
Approval Notes: Approved: External payment gateway requires snake_case naming for webhooks...

Developer alice@example.com has been notified of the approval.
```

### Step 5: Exception Prevents Blocking During Validation

Alice runs validation again:

```bash
$ wst validate
✓ Validation passed
  Note: 1 violation allowed by exception (naming-conventions in src/integrations/payment-gateway.ts)
```

The violation is no longer blocking because the exception is active.

### Step 6: Exception Usage is Logged

The exception usage is logged for audit purposes:

```bash
wst exception admin history --exception-id exc-12345
```

**Output**:

```
Exception History: exc-12345

1. 2025-01-15 10:30:00 UTC - Request Created
   Developer: alice@example.com
   Standard: naming-conventions
   File: src/integrations/payment-gateway.ts
   Rationale: This file integrates with the Stripe payment gateway...

2. 2025-01-15 14:30:00 UTC - Request Approved
   Approver: admin@example.com
   Notes: Approved: External payment gateway requires snake_case naming...

3. 2025-01-15 14:30:01 UTC - Exception Activated
   Status: active
   Scope: single-file
   Duration: permanent

4. 2025-01-15 14:30:15 UTC - Exception Applied
   Violation: naming-conventions in src/integrations/payment-gateway.ts:42
   Function: get_payment_status
```

---

## Example 2: Temporary Migration Workaround

### Scenario

Bob is migrating code from callback-based error handling to async/await. During the migration, some functions temporarily lack proper error handling. He requests a time-limited exception that expires when the migration is complete.

### Step 1: Developer Encounters Violation

Bob runs validation and encounters an error-handling violation:

```bash
$ wst validate
Error: error-handling violation in src/services/user-migration.ts:156
  Async function 'fetchUserData' lacks error handling
  Suggestion: Add try-catch block
```

### Step 2: Developer Requests Time-Limited Exception

Bob requests a time-limited exception:

```bash
wst exception request \
  --standard error-handling \
  --file src/services/user-migration.ts \
  --scope project \
  --duration time-limited \
  --expires 2025-06-30 \
  --rationale "This project is undergoing migration from callback-based to async/await error handling. Error handling will be added as part of the migration. The migration is scheduled to complete by 2025-06-30. This exception is time-limited to that date."
```

**Output**:

```
Exception request created successfully
Request ID: exc-req-12346
Status: Pending
Developer: bob@example.com
Standard: error-handling
Project: services/user-migration
Scope: project
Duration: time-limited (expires 2025-06-30)
Created: 2025-01-15 11:45:00 UTC
```

### Step 3: Administrator Reviews and Approves

Admin reviews the request:

- **Legitimacy**: ✓ Migration is a valid reason
- **Scope**: ✓ Project scope is appropriate
- **Duration**: ✓ Time-limited with clear end date
- **Alternatives**: ✓ Temporary workaround with plan to fix
- **Risk**: ✓ Low risk (temporary and scoped)

Admin approves:

```bash
wst exception admin approve \
  --request-id exc-req-12346 \
  --notes "Approved: Temporary exception for async/await migration. Expires 2025-06-30."
```

### Step 4: Exception is Active

Bob can now validate without errors:

```bash
$ wst validate
✓ Validation passed
  Note: 5 violations allowed by exception (error-handling in services/user-migration)
```

### Step 5: Exception Automatically Expires

On 2025-06-30, the exception automatically expires:

```bash
wst exception admin list --status expired
```

**Output**:

```
Expired Exceptions (1 total)

1. Exception ID: exc-12346
   Developer: bob@example.com
   Standard: error-handling
   Project: services/user-migration
   Expired: 2025-06-30 00:00:00 UTC
   Duration: 167 days
```

### Step 6: Violations are Blocked Again

After expiration, validation fails again:

```bash
$ wst validate
Error: error-handling violation in src/services/user-migration.ts:156
  Async function 'fetchUserData' lacks error handling
  Suggestion: Add try-catch block
```

Bob must either:

- Fix the error handling (preferred)
- Request a new exception with updated timeline

---

## Example 3: Request Modification Workflow

### Scenario

Charlie requests an exception for code-complexity violations in an entire project. The administrator thinks the scope is too broad and requests modifications.

### Step 1: Developer Requests Exception

Charlie requests an exception:

```bash
wst exception request \
  --standard code-complexity \
  --scope project \
  --project tools/cli \
  --duration permanent \
  --rationale "The CLI tool has complex command routing logic that is necessary for the feature set."
```

### Step 2: Administrator Requests Modifications

Admin reviews and decides the scope is too broad:

```bash
wst exception admin modify \
  --request-id exc-req-12347 \
  --feedback "The scope is too broad. Please narrow to specific files that have legitimate complexity reasons. For example, if only the command router is complex, request an exception for just that file. This helps maintain standards for the rest of the project."
```

**Output**:

```
Modification request sent to developer
Request ID: exc-req-12347
Status: modification_requested
Feedback: The scope is too broad. Please narrow to specific files...

Developer charlie@example.com has been notified.
```

### Step 3: Developer Resubmits with Modifications

Charlie reviews the feedback and resubmits with a narrower scope:

```bash
wst exception request \
  --request-id exc-req-12347 \
  --scope single-file \
  --file tools/cli/src/commands/router.ts \
  --rationale "The command router in this file has complex logic necessary to handle the variety of CLI commands and options. The complexity is justified by the feature requirements."
```

**Output**:

```
Exception request updated successfully
Request ID: exc-req-12347
Status: Pending
Developer: charlie@example.com
Standard: code-complexity
File: tools/cli/src/commands/router.ts
Scope: single-file
Duration: permanent
Updated: 2025-01-15 16:00:00 UTC
```

### Step 4: Administrator Approves Modified Request

Admin reviews the modified request:

```bash
wst exception admin approve \
  --request-id exc-req-12347 \
  --notes "Approved: Command router complexity is justified by feature requirements."
```

**Output**:

```
Exception approved successfully
Exception ID: exc-12347
Request ID: exc-req-12347
Status: active
Developer: charlie@example.com
Standard: code-complexity
File: tools/cli/src/commands/router.ts
Scope: single-file
Duration: permanent
```

---

## Example 4: Exception Revocation

### Scenario

Diana requested an exception for a security violation in a third-party library. The library has been updated and no longer has the vulnerability. The administrator revokes the exception.

### Step 1: Exception is Active

Diana's exception is currently active:

```bash
wst exception admin list --status active
```

**Output**:

```
Active Exceptions (1 total)

1. Exception ID: exc-12348
   Developer: diana@example.com
   Standard: security
   File: node_modules/vulnerable-lib/index.js
   Scope: single-file
   Duration: permanent
   Approved: 2024-12-01 10:00:00 UTC
   Approver: admin@example.com
```

### Step 2: Library is Updated

The vulnerable library is updated and the vulnerability is fixed.

### Step 3: Administrator Revokes Exception

Admin revokes the exception:

```bash
wst exception admin revoke \
  --exception-id exc-12348 \
  --reason "The vulnerable-lib library has been updated to version 2.0 which fixes the security vulnerability. This exception is no longer needed."
```

**Output**:

```
Exception revoked successfully
Exception ID: exc-12348
Status: revoked
Revocation Reason: The vulnerable-lib library has been updated to version 2.0...
Revoked At: 2025-01-15 17:00:00 UTC
Revoked By: admin@example.com

Developer diana@example.com has been notified of the revocation.
```

### Step 4: Violations are Blocked Again

After revocation, the security violation is blocked again:

```bash
$ wst validate
Error: security violation in node_modules/vulnerable-lib/index.js:42
  Vulnerable function 'unsafeOperation' uses deprecated API
  Suggestion: Update to vulnerable-lib 2.0 or later
```

Diana updates the library and the violation is resolved.

---

## Example 5: Analyzing Exception Patterns

### Scenario

An administrator generates reports to understand exception patterns and identify standards that might need updating.

### Step 1: Generate Usage Report

Admin generates a monthly usage report:

```bash
wst exception report usage \
  --start-date 2025-01-01 \
  --end-date 2025-01-31
```

**Output**:

```
Exception Usage Report
Period: 2025-01-01 to 2025-01-31

Summary:
  Total Requests: 24
  Approved: 18 (75%)
  Rejected: 4 (17%)
  Pending: 2 (8%)
  Approval Rate: 75%

By Standard:
  1. naming-conventions: 8 exceptions (33%)
  2. error-handling: 5 exceptions (21%)
  3. code-complexity: 4 exceptions (17%)
```

### Step 2: Identify Frequently Excepted Standards

Admin generates a frequently excepted standards report:

```bash
wst exception report frequently-excepted --limit 5
```

**Output**:

```
Frequently Excepted Standards Report

1. naming-conventions
   Exception Count: 8
   Approval Rate: 87.5%
   Average Duration: 180 days
   Reason: Legacy systems and third-party integrations
```

### Step 3: Analyze and Take Action

Admin observes that naming-conventions is frequently excepted (8 times, 33% of all exceptions) with high approval rate (87.5%). This suggests:

- The standard is legitimate (high approval rate)
- There are common use cases not covered (frequent exceptions)
- The standard might need updating

Admin decides to:

1. Review the naming-conventions standard definition
2. Analyze the exception rationales
3. Consider updating the standard to allow legitimate cases
4. Reduce future exception requests

---

## Common Patterns

### Pattern 1: External System Constraints

**Characteristics**:

- Permanent exceptions
- Single file or project scope
- Clear external reason
- High approval rate

**Example**: Payment gateway requiring snake_case naming

**Best Practice**: Approve these exceptions; they're legitimate constraints

### Pattern 2: Temporary Workarounds

**Characteristics**:

- Time-limited exceptions
- Clear end date
- Migration or refactoring reason
- High approval rate

**Example**: Temporary error handling during async/await migration

**Best Practice**: Approve with clear expiration date; follow up when expired

### Pattern 3: Generated Code

**Characteristics**:

- Permanent exceptions
- Project or file scope
- Generated code reason
- High approval rate

**Example**: Code generated by third-party tools

**Best Practice**: Approve these exceptions; generated code cannot be modified

### Pattern 4: Legacy Systems

**Characteristics**:

- Permanent exceptions
- Project scope
- Legacy system reason
- High approval rate

**Example**: Old API that cannot be refactored

**Best Practice**: Approve these exceptions; consider future refactoring

### Pattern 5: Frivolous Requests

**Characteristics**:

- Vague rationale
- Broad scope
- No clear reason
- Low approval rate

**Example**: "This is too hard to fix"

**Best Practice**: Reject these exceptions; provide guidance to developer

---

## Related Documentation

- [User Guide](./standards-exception-user-guide.md) — For developers requesting exceptions
- [Administrator Guide](./standards-exception-admin-guide.md) — For administrators managing exceptions
- [Reporting Guide](./standards-exception-reporting-guide.md) — For viewing exception reports
- [API Reference](./api-reference.md#exceptions) — Complete API documentation
- [CLI Reference](./cli-commands.md#exception) — Complete CLI documentation

---

**Last Updated**: November 20, 2025
