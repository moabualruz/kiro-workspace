# M4-5: Standards Exception Management — Design Document

## Overview

Standards Exception Management provides a controlled workflow for developers to request exceptions to standards violations with administrator approval. This component enables flexible governance by allowing legitimate exceptions while maintaining audit trails and preventing abuse.

## Architecture

### Exception Workflow

```
Request Exception → Validate → Route to Admin → Review → Approve/Reject
        ↓              ↓            ↓              ↓           ↓
   Developer      Check Scope   Notification   Dashboard   Enforce/Log
   Provides       Validate      Queue          Decision    Track Usage
   Rationale      Duration      Pending        Notify Dev  Report
```

### Components

1. **Request Handler**: Accept and validate exception requests
2. **Approval Router**: Route requests to administrators
3. **Approval Manager**: Handle approval/rejection workflow
4. **Scope Enforcer**: Enforce exception scope during validation
5. **Usage Tracker**: Track exception usage and expiration
6. **Exception Reporter**: Report exception usage patterns

## Components and Interfaces

### Exception Request Handling

```rust
pub trait ExceptionManager {
    async fn request_exception(&self, request: ExceptionRequest) -> Result<String>;
    async fn list_pending_exceptions(&self) -> Result<Vec<PendingException>>;
    async fn approve_exception(&self, id: &str, approver: &str, rationale: &str) -> Result<()>;
    async fn reject_exception(&self, id: &str, reason: &str) -> Result<()>;
    async fn check_exception(&self, violation: &Violation) -> Result<bool>;
    async fn list_active_exceptions(&self) -> Result<Vec<ActiveException>>;
    async fn report_exception_usage(&self) -> Result<ExceptionUsageReport>;
}

pub struct ExceptionRequest {
    pub developer: String,
    pub standard_id: String,
    pub rule_id: String,
    pub file: String,
    pub line: usize,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
    pub requested_at: DateTime<Utc>,
}

pub struct PendingException {
    pub id: String,
    pub request: ExceptionRequest,
    pub status: ExceptionStatus,
    pub days_pending: usize,
}

pub struct ActiveException {
    pub id: String,
    pub request: ExceptionRequest,
    pub approved_by: String,
    pub approved_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub status: ExceptionStatus,
}

pub enum ExceptionScope {
    File(PathBuf),
    Project(String),
    Workspace,
}

pub enum ExceptionDuration {
    Permanent,
    TimeLimited(DateTime<Utc>),
}

pub enum ExceptionStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
    Revoked,
}
```

### Approval Workflow

```rust
pub struct ApprovalWorkflow {
    pub exception_id: String,
    pub request: ExceptionRequest,
    pub pending_since: DateTime<Utc>,
    pub assigned_to: Option<String>,
    pub status: ApprovalStatus,
}

pub enum ApprovalStatus {
    Pending,
    UnderReview,
    Approved,
    Rejected,
    NeedsMoreInfo,
}

pub struct ApprovalDecision {
    pub exception_id: String,
    pub decision: ApprovalStatus,
    pub approver: String,
    pub rationale: String,
    pub decided_at: DateTime<Utc>,
}
```

### Scope Enforcement

```rust
pub struct ScopeEnforcer {
    pub exception: ActiveException,
}

impl ScopeEnforcer {
    pub fn applies_to(&self, violation: &Violation) -> bool {
        match &self.exception.request.scope {
            ExceptionScope::File(path) => violation.location.file == path.to_string_lossy(),
            ExceptionScope::Project(project) => violation.project == project,
            ExceptionScope::Workspace => true,
        }
    }
    
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.exception.expires_at {
            Utc::now() > expires_at
        } else {
            false
        }
    }
}
```

### Usage Tracking

```rust
pub struct ExceptionUsageRecord {
    pub exception_id: String,
    pub usage_count: usize,
    pub last_used: DateTime<Utc>,
    pub violations_excepted: Vec<String>,
}

pub struct ExceptionUsageReport {
    pub total_exceptions: usize,
    pub active_exceptions: usize,
    pub expired_exceptions: usize,
    pub usage_by_standard: HashMap<String, usize>,
    pub usage_by_developer: HashMap<String, usize>,
    pub approval_rate: f32,
    pub average_duration: Duration,
}
```

## Data Models

### Exception Storage

```rust
pub struct Exception {
    pub id: String,
    pub request: ExceptionRequest,
    pub status: ExceptionStatus,
    pub approval: Option<ApprovalDecision>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub usage_count: usize,
    pub last_used: Option<DateTime<Utc>>,
}

pub struct ExceptionHistory {
    pub exception_id: String,
    pub events: Vec<ExceptionEvent>,
}

pub enum ExceptionEvent {
    Requested(DateTime<Utc>),
    Approved(DateTime<Utc>, String), // timestamp, approver
    Rejected(DateTime<Utc>, String), // timestamp, reason
    Used(DateTime<Utc>),
    Expired(DateTime<Utc>),
    Revoked(DateTime<Utc>, String), // timestamp, reason
}
```

### Notification

```rust
pub struct ExceptionNotification {
    pub id: String,
    pub recipient: String,
    pub exception_id: String,
    pub event_type: NotificationEventType,
    pub message: String,
    pub created_at: DateTime<Utc>,
    pub read: bool,
}

pub enum NotificationEventType {
    RequestReceived,
    RequestApproved,
    RequestRejected,
    ExceptionExpiring,
    ExceptionExpired,
}
```

## Error Handling

### Request Validation Errors

- **Invalid Scope**: Report invalid exception scope
- **Invalid Duration**: Report invalid duration (e.g., past date)
- **Missing Rationale**: Report missing or empty rationale
- **Duplicate Request**: Report if exception already exists for same violation

### Approval Errors

- **Not Found**: Report when exception not found
- **Invalid Status**: Report invalid status transitions
- **Permission Denied**: Report insufficient permissions
- **Already Decided**: Report when trying to decide already-decided exception

### Enforcement Errors

- **Scope Mismatch**: Report when exception doesn't apply to violation
- **Expired Exception**: Report when exception has expired
- **Revoked Exception**: Report when exception has been revoked

## Testing Strategy

### Unit Tests

- **Request Validation**: Validate exception requests
- **Approval Workflow**: Test approval/rejection logic
- **Scope Matching**: Test scope enforcement
- **Expiration**: Test exception expiration
- **Usage Tracking**: Track exception usage

### Integration Tests

- **End-to-End Request**: Request → approve → enforce
- **Approval Workflow**: Request → review → approve/reject → notify
- **Scope Enforcement**: Create exception → validate violation → check scope
- **Expiration**: Create time-limited exception → wait → verify expiration

### Property-Based Tests

- **Scope Consistency**: Exception always applies to same scope
- **Expiration Monotonicity**: Expired exceptions never become active
- **Approval Idempotence**: Approving twice produces same result
- **Usage Tracking Accuracy**: Usage count always matches actual usage

---

**Last Updated**: November 19, 2025
