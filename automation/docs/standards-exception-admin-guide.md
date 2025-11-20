# Standards Exception Management — Administrator Guide

## Overview

This guide explains how to review, approve, and manage standards exceptions as a workspace administrator. Exception management is critical for maintaining governance while allowing flexibility for legitimate use cases.

## Administrator Responsibilities

As a workspace administrator, you are responsible for:

1. **Reviewing** exception requests from developers
2. **Approving** or **rejecting** requests based on merit
3. **Requesting modifications** when requests need clarification
4. **Monitoring** exception usage patterns
5. **Revoking** exceptions when they are no longer needed
6. **Maintaining** governance and standards compliance

## Accessing the Administrator Dashboard

### Via CLI

View pending exception requests:

```bash
wst exception admin pending
```

**Output**:

```
Pending Exception Requests (5 total)

1. Request ID: exc-req-12345
   Developer: alice@example.com
   Standard: naming-conventions
   File: src/legacy/old-api.ts
   Scope: single-file
   Duration: permanent
   Rationale: Legacy API handler that cannot be refactored due to external dependencies
   Created: 2025-01-15 10:30:00 UTC
   
2. Request ID: exc-req-12346
   Developer: bob@example.com
   Standard: error-handling
   File: src/services/payment.ts
   Scope: project
   Duration: time-limited (expires 2025-06-30)
   Rationale: Temporary workaround during migration to async/await
   Created: 2025-01-15 11:45:00 UTC

[... more requests ...]
```

### Via API

Get pending requests:

```bash
curl http://localhost:3000/api/exceptions/admin/pending \
  -H "Authorization: Bearer <admin-token>"
```

**Response**:

```json
{
  "total": 5,
  "requests": [
    {
      "id": "exc-req-12345",
      "developer_id": "alice@example.com",
      "standard_id": "naming-conventions",
      "standard_name": "Naming Conventions",
      "violation_location": {
        "file": "src/legacy/old-api.ts",
        "line": 42,
        "column": 0
      },
      "scope": "single-file",
      "duration": "permanent",
      "rationale": "Legacy API handler that cannot be refactored due to external dependencies",
      "created_at": "2025-01-15T10:30:00Z"
    }
  ]
}
```

## Reviewing Exception Requests

### Evaluation Criteria

When reviewing an exception request, consider:

1. **Legitimacy**: Is the reason valid and well-documented?
2. **Scope**: Is the scope appropriate for the violation?
3. **Duration**: Is the duration reasonable?
4. **Alternatives**: Could the violation be fixed instead?
5. **Precedent**: Does this align with previous decisions?
6. **Risk**: What's the risk of allowing this exception?

### Questions to Ask

- **Is this a one-time issue or a pattern?** If it's a pattern, consider updating the standard instead.
- **Can this be fixed?** If yes, request the developer to fix it instead.
- **Is the scope too broad?** If yes, request a narrower scope.
- **Is the duration appropriate?** If it's permanent, is that justified?
- **Does this indicate a standards issue?** If yes, consider updating the standard.

## Approving Exceptions

### Via CLI

Approve an exception request:

```bash
wst exception admin approve \
  --request-id exc-req-12345 \
  --notes "Approved: Legacy system integration requires snake_case naming"
```

**Options**:

- `--request-id`: The request ID to approve (required)
- `--notes`: Optional notes explaining the approval decision

### Via API

Approve an exception:

```bash
curl -X POST http://localhost:3000/api/exceptions/admin/approve/exc-req-12345 \
  -H "Authorization: Bearer <admin-token>" \
  -H "Content-Type: application/json" \
  -d '{
    "notes": "Approved: Legacy system integration requires snake_case naming"
  }'
```

**Response**:

```json
{
  "id": "exc-12345",
  "request_id": "exc-req-12345",
  "status": "active",
  "developer_id": "alice@example.com",
  "standard_id": "naming-conventions",
  "scope": "single-file",
  "duration": "permanent",
  "approver_id": "admin@example.com",
  "approval_timestamp": "2025-01-15T14:30:00Z",
  "approval_notes": "Approved: Legacy system integration requires snake_case naming"
}
```

### What Happens After Approval

1. Exception becomes immediately active
2. Developer is notified of approval
3. Violations matching the exception are no longer blocked
4. Exception usage is logged for audit purposes
5. Exception appears in reports and dashboards

## Rejecting Exceptions

### Via CLI

Reject an exception request:

```bash
wst exception admin reject \
  --request-id exc-req-12345 \
  --reason "This violation can be fixed by refactoring. Please refactor instead of requesting an exception."
```

**Options**:

- `--request-id`: The request ID to reject (required)
- `--reason`: Reason for rejection (required)

### Via API

Reject an exception:

```bash
curl -X POST http://localhost:3000/api/exceptions/admin/reject/exc-req-12345 \
  -H "Authorization: Bearer <admin-token>" \
  -H "Content-Type: application/json" \
  -d '{
    "reason": "This violation can be fixed by refactoring. Please refactor instead of requesting an exception."
  }'
```

**Response**:

```json
{
  "id": "exc-req-12345",
  "status": "rejected",
  "rejection_reason": "This violation can be fixed by refactoring. Please refactor instead of requesting an exception.",
  "rejected_at": "2025-01-15T14:30:00Z",
  "rejected_by": "admin@example.com"
}
```

### What Happens After Rejection

1. Developer is notified of rejection with reason
2. Developer can resubmit with modifications
3. Violations continue to be blocked
4. Rejection is logged for audit purposes

## Requesting Modifications

### Via CLI

Request modifications to an exception request:

```bash
wst exception admin modify \
  --request-id exc-req-12345 \
  --feedback "Please narrow the scope to just the legacy-api.ts file instead of the entire project. Also, please provide more details about why the entire project needs this exception."
```

**Options**:

- `--request-id`: The request ID (required)
- `--feedback`: Feedback for the developer (required)

### Via API

Request modifications:

```bash
curl -X POST http://localhost:3000/api/exceptions/admin/modify/exc-req-12345 \
  -H "Authorization: Bearer <admin-token>" \
  -H "Content-Type: application/json" \
  -d '{
    "feedback": "Please narrow the scope to just the legacy-api.ts file instead of the entire project."
  }'
```

**Response**:

```json
{
  "id": "exc-req-12345",
  "status": "modification_requested",
  "feedback": "Please narrow the scope to just the legacy-api.ts file instead of the entire project.",
  "requested_at": "2025-01-15T14:30:00Z",
  "requested_by": "admin@example.com"
}
```

### What Happens After Modification Request

1. Developer is notified with feedback
2. Developer can resubmit with modifications
3. Request status changes to "modification_requested"
4. Violations continue to be blocked
5. Developer can resubmit with same request ID

## Revoking Exceptions

### Via CLI

Revoke an active exception:

```bash
wst exception admin revoke \
  --exception-id exc-12345 \
  --reason "The legacy system has been replaced. This exception is no longer needed."
```

**Options**:

- `--exception-id`: The exception ID to revoke (required)
- `--reason`: Reason for revocation (required)

### Via API

Revoke an exception:

```bash
curl -X POST http://localhost:3000/api/exceptions/admin/revoke/exc-12345 \
  -H "Authorization: Bearer <admin-token>" \
  -H "Content-Type: application/json" \
  -d '{
    "reason": "The legacy system has been replaced. This exception is no longer needed."
  }'
```

**Response**:

```json
{
  "id": "exc-12345",
  "status": "revoked",
  "revocation_reason": "The legacy system has been replaced. This exception is no longer needed.",
  "revoked_at": "2025-01-15T14:30:00Z",
  "revoked_by": "admin@example.com"
}
```

### What Happens After Revocation

1. Exception becomes immediately inactive
2. Developer is notified of revocation
3. Violations matching the exception are blocked again
4. Revocation is logged for audit purposes

## Monitoring Exception Usage

### View Active Exceptions

View all active exceptions in the workspace:

```bash
wst exception admin list --status active
```

**Output**:

```
Active Exceptions (12 total)

1. Exception ID: exc-12345
   Developer: alice@example.com
   Standard: naming-conventions
   File: src/legacy/old-api.ts
   Scope: single-file
   Duration: permanent
   Approved: 2025-01-15 14:30:00 UTC
   Approver: admin@example.com
   
2. Exception ID: exc-12346
   Developer: bob@example.com
   Standard: error-handling
   Project: integrations/payment-gateway
   Scope: project
   Duration: time-limited (expires 2025-06-30)
   Approved: 2025-01-15 11:45:00 UTC
   Approver: admin@example.com

[... more exceptions ...]
```

### View Exception History

View the complete history of an exception:

```bash
wst exception admin history --exception-id exc-12345
```

**Output**:

```
Exception History: exc-12345

1. 2025-01-15 10:30:00 UTC - Request Created
   Developer: alice@example.com
   Standard: naming-conventions
   Rationale: Legacy API handler that cannot be refactored...

2. 2025-01-15 14:30:00 UTC - Request Approved
   Approver: admin@example.com
   Notes: Approved: Legacy system integration requires snake_case naming

3. 2025-01-15 14:30:01 UTC - Exception Activated
   Status: active
```

## Exception Expiration

### Automatic Expiration

Time-limited exceptions automatically expire on their expiration date:

```bash
wst exception admin list --status expired
```

**Output**:

```
Expired Exceptions (3 total)

1. Exception ID: exc-12340
   Developer: charlie@example.com
   Standard: code-complexity
   Expired: 2025-01-10 00:00:00 UTC
   Duration: 30 days
```

### Manual Expiration

You can manually expire an exception before its scheduled expiration:

```bash
wst exception admin expire \
  --exception-id exc-12345 \
  --reason "Issue has been resolved"
```

## Best Practices for Administrators

### 1. Be Consistent

- Apply the same standards to all developers
- Document your approval/rejection criteria
- Review previous decisions for consistency

### 2. Provide Clear Feedback

- Explain why you approved or rejected
- Provide actionable feedback for modifications
- Help developers understand your reasoning

### 3. Monitor Patterns

- Look for frequently excepted standards
- Consider if standards need updating
- Identify developers who frequently request exceptions

### 4. Set Realistic Durations

- Use permanent exceptions only when justified
- Set reasonable expiration dates for temporary exceptions
- Review expiring exceptions before they expire

### 5. Communicate Standards

- Help developers understand why standards exist
- Provide guidance on when exceptions are appropriate
- Share examples of good and bad exception requests

### 6. Regular Review

- Review active exceptions monthly
- Revoke exceptions that are no longer needed
- Update standards based on exception patterns

## Approval Decision Framework

### Approve When

✓ The violation is due to external constraints (third-party systems, legacy code)
✓ The violation is temporary and has a clear end date
✓ The scope is appropriately narrow
✓ The rationale is clear and well-documented
✓ The exception aligns with workspace policies

### Reject When

✗ The violation can be easily fixed
✗ The rationale is vague or unconvincing
✗ The scope is too broad
✗ The exception would set a bad precedent
✗ The violation indicates a code quality issue

### Request Modifications When

⚠ The scope is too broad (request narrower scope)
⚠ The duration is too long (request time-limited instead of permanent)
⚠ The rationale needs clarification
⚠ The request is missing important details
⚠ The violation might be fixable (ask if they've considered alternatives)

## Troubleshooting

### Too Many Exception Requests

If you're receiving many exception requests:

1. Review your standards — are they too strict?
2. Provide guidance to developers on when exceptions are appropriate
3. Consider updating standards that are frequently excepted
4. Schedule a team discussion about standards

### Developers Ignoring Rejections

If developers keep resubmitting rejected requests:

1. Provide clear, specific feedback on why they were rejected
2. Offer to discuss the decision
3. Provide guidance on how to fix the violation instead
4. Escalate if necessary

### Expired Exceptions Still Blocking

If exceptions that should have expired are still blocking:

1. Check the exception status
2. Manually expire if needed
3. Report the issue to the system administrator
4. Check logs for expiration processing errors

## Related Documentation

- [User Guide](./standards-exception-user-guide.md) — For developers requesting exceptions
- [Reporting Guide](./standards-exception-reporting-guide.md) — For viewing exception reports
- [API Reference](./api-reference.md#exceptions) — Complete API documentation
- [CLI Reference](./cli-commands.md#exception) — Complete CLI documentation

---

**Last Updated**: November 20, 2025
