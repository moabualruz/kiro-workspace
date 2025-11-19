# M4-5: Standards Exception Management — Design Document

## Overview

Standards Exception Management enables developers to request exceptions to standards violations with administrator approval, providing controlled governance while maintaining flexibility for legitimate use cases. This feature bridges the gap between strict standards enforcement and real-world development needs where exceptions are sometimes necessary.

**Key Objectives**:

- Allow developers to request exceptions to standards violations
- Enable administrators to review and approve/reject exception requests
- Track approved exceptions and enforce them during code validation
- Maintain complete audit trail of all exception requests and decisions
- Provide reporting on exception usage patterns for policy review

## Architecture

### Exception Management Flow

```
Developer Encounters Violation
    ↓
Request Exception (with rationale, scope, duration)
    ↓
Validation (complete and well-formed)
    ↓
Route to Administrator
    ↓
Administrator Reviews
    ├─ Approve → Record Exception
    ├─ Reject → Notify Developer
    └─ Request Modifications → Developer Revises
    ↓
Active Exception
    ↓
During Code Validation
    ├─ Exception Applies → Allow Violation
    └─ Exception Doesn't Apply → Enforce Standard
    ↓
Log Exception Usage
    ↓
Report on Exception Patterns
```

### Components

1. **Exception Request Handler**: Process and validate exception requests
2. **Exception Approval Workflow**: Route requests to administrators and manage approvals
3. **Exception Registry**: Store and manage active exceptions
4. **Exception Matcher**: Match violations to active exceptions during validation
5. **Exception Auditor**: Log exception usage and decisions
6. **Exception Reporter**: Generate reports on exception patterns

## Components and Interfaces

### 1. Exception Request Handler

**Purpose**: Process developer exception requests and validate completeness

**Responsibilities**:

- Accept exception requests from developers
- Validate request completeness (rationale, scope, duration)
- Validate scope and duration values
- Create exception request records
- Route to administrator workflow

**Interface**:

```rust
pub trait ExceptionRequestHandler {
    async fn create_request(&self, request: CreateExceptionRequest) -> Result<ExceptionRequest>;
    async fn validate_request(&self, request: &CreateExceptionRequest) -> Result<()>;
    fn validate_rationale(&self, rationale: &str) -> Result<()>;
    fn validate_scope(&self, scope: &ExceptionScope) -> Result<()>;
    fn validate_duration(&self, duration: &ExceptionDuration) -> Result<()>;
}

pub struct CreateExceptionRequest {
    pub developer_id: String,
    pub standard_id: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
}
```

### 2. Exception Approval Workflow

**Purpose**: Route requests to administrators and manage approval decisions

**Responsibilities**:

- Route exception requests to workspace administrators
- Provide dashboard for administrators to review requests
- Support approval, rejection, and modification request actions
- Notify developers of decisions
- Transition exceptions to active state upon approval

**Interface**:

```rust
pub trait ExceptionApprovalWorkflow {
    async fn route_to_admin(&self, request: &ExceptionRequest) -> Result<()>;
    async fn get_pending_requests(&self, admin_id: &str) -> Result<Vec<ExceptionRequest>>;
    async fn approve_exception(&self, request_id: &str, approver_id: &str, notes: Option<String>) -> Result<ApprovedExceptionRecord>;
    async fn reject_exception(&self, request_id: &str, approver_id: &str, reason: String) -> Result<()>;
    async fn request_modifications(&self, request_id: &str, approver_id: &str, feedback: String) -> Result<()>;
    async fn notify_developer(&self, request_id: &str, decision: ApprovalDecision) -> Result<()>;
}

pub enum ApprovalDecision {
    Approved,
    Rejected(String),
    ModificationRequested(String),
}
```

### 3. Exception Registry

**Purpose**: Store and manage active exceptions

**Responsibilities**:

- Store approved exceptions with all metadata
- Track exception lifecycle (active, expired, revoked)
- Support querying exceptions by various criteria
- Manage exception expiration
- Support exception revocation by administrators

**Interface**:

```rust
pub trait ExceptionRegistry {
    async fn register_exception(&self, record: &ApprovedExceptionRecord) -> Result<()>;
    async fn get_active_exceptions(&self, workspace_id: &str) -> Result<Vec<ApprovedExceptionRecord>>;
    async fn find_matching_exceptions(&self, violation: &StandardViolation) -> Result<Vec<ApprovedExceptionRecord>>;
    async fn query_exceptions(&self, query: ExceptionQuery) -> Result<Vec<ApprovedExceptionRecord>>;
    async fn expire_exception(&self, exception_id: &str) -> Result<()>;
    async fn revoke_exception(&self, exception_id: &str, reason: String) -> Result<()>;
    async fn check_expiration(&self) -> Result<()>;
}

pub struct ExceptionQuery {
    pub developer_id: Option<String>,
    pub standard_id: Option<String>,
    pub project_id: Option<String>,
    pub status: Option<ExceptionStatus>,
    pub date_range: Option<DateRange>,
}
```

### 4. Exception Matcher

**Purpose**: Match violations to active exceptions during validation

**Responsibilities**:

- Check if a violation has an active exception
- Match based on scope (file, project, workspace)
- Verify exception is still valid (not expired)
- Return matching exception details

**Interface**:

```rust
pub trait ExceptionMatcher {
    async fn find_exception_for_violation(&self, violation: &StandardViolation, workspace_id: &str) -> Result<Option<ApprovedExceptionRecord>>;
    fn matches_scope(&self, exception: &ApprovedExceptionRecord, violation: &StandardViolation) -> bool;
    fn is_active(&self, exception: &ApprovedExceptionRecord) -> bool;
    fn is_expired(&self, exception: &ApprovedExceptionRecord) -> bool;
}
```

### 5. Exception Auditor

**Purpose**: Log exception usage and decisions

**Responsibilities**:

- Log exception request creation
- Log approval/rejection decisions
- Log exception usage during validation
- Maintain complete audit trail
- Support audit log queries

**Interface**:

```rust
pub trait ExceptionAuditor {
    async fn log_request_created(&self, request: &ExceptionRequest) -> Result<()>;
    async fn log_request_approved(&self, request_id: &str, approver_id: &str) -> Result<()>;
    async fn log_request_rejected(&self, request_id: &str, approver_id: &str, reason: &str) -> Result<()>;
    async fn log_exception_applied(&self, exception_id: &str, violation: &StandardViolation) -> Result<()>;
    async fn log_exception_expired(&self, exception_id: &str) -> Result<()>;
    async fn query_audit_log(&self, query: AuditLogQuery) -> Result<Vec<AuditLogEntry>>;
}
```

### 6. Exception Reporter

**Purpose**: Generate reports on exception patterns

**Responsibilities**:

- Aggregate exception usage data
- Identify frequently excepted standards
- Calculate approval rates and metrics
- Support filtering by date range, standard, project
- Generate actionable insights

**Interface**:

```rust
pub trait ExceptionReporter {
    async fn generate_usage_report(&self, query: ReportQuery) -> Result<ExceptionUsageReport>;
    async fn get_frequently_excepted_standards(&self, workspace_id: &str, limit: usize) -> Result<Vec<StandardExceptionStats>>;
    async fn get_approval_metrics(&self, workspace_id: &str, date_range: DateRange) -> Result<ApprovalMetrics>;
    async fn get_developer_exception_stats(&self, workspace_id: &str) -> Result<Vec<DeveloperExceptionStats>>;
}
```

## Data Models

### Exception Request

```rust
pub struct ExceptionRequest {
    pub id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
    pub status: RequestStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum RequestStatus {
    Pending,
    Approved,
    Rejected(String),
    ModificationRequested(String),
}

pub enum ExceptionScope {
    SingleFile(String),
    Project(String),
    Workspace,
}

pub enum ExceptionDuration {
    Permanent,
    TimeLimited {
        expires_at: DateTime<Utc>,
    },
}

pub struct CodeLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
}
```

### Approved Exception Record

```rust
pub struct ApprovedExceptionRecord {
    pub id: String,
    pub request_id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
    pub approver_id: String,
    pub approval_timestamp: DateTime<Utc>,
    pub approval_notes: Option<String>,
    pub status: ExceptionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum ExceptionStatus {
    Active,
    Expired,
    Revoked(String),
}
```

### Audit Log Entry

```rust
pub struct AuditLogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: ExceptionAuditEventType,
    pub exception_id: Option<String>,
    pub request_id: Option<String>,
    pub actor_id: String,
    pub actor_role: String,
    pub workspace_id: String,
    pub details: serde_json::Value,
    pub correlation_id: String,
}

pub enum ExceptionAuditEventType {
    RequestCreated,
    RequestApproved,
    RequestRejected,
    RequestModificationRequested,
    ExceptionApplied,
    ExceptionExpired,
    ExceptionRevoked,
}
```

### Report Models

```rust
pub struct ExceptionUsageReport {
    pub period: DateRange,
    pub total_requests: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub approval_rate: f64,
    pub by_standard: Vec<StandardExceptionStats>,
    pub by_developer: Vec<DeveloperExceptionStats>,
    pub by_project: Vec<ProjectExceptionStats>,
}

pub struct StandardExceptionStats {
    pub standard_id: String,
    pub standard_name: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub average_duration_days: f64,
}

pub struct DeveloperExceptionStats {
    pub developer_id: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub most_common_standard: String,
}

pub struct ApprovalMetrics {
    pub total_requests: usize,
    pub approved: usize,
    pub rejected: usize,
    pub pending: usize,
    pub approval_rate: f64,
    pub average_approval_time_hours: f64,
}
```

## Error Handling

### Request Validation Errors

- **Missing Rationale**: Report that rationale is required
- **Invalid Scope**: Report valid scope options (file, project, workspace)
- **Invalid Duration**: Report valid duration options (permanent, time-limited)
- **Invalid Standard**: Report that standard doesn't exist
- **Duplicate Request**: Report if similar request already exists

### Approval Workflow Errors

- **Not Administrator**: Report insufficient permissions
- **Request Not Found**: Report that request doesn't exist
- **Invalid Status Transition**: Report that action is not valid for current status
- **Notification Failed**: Log error but allow approval to proceed

### Exception Matching Errors

- **Registry Unavailable**: Log error and fail-open (allow violation)
- **Expiration Check Failed**: Log error and treat as expired
- **Scope Matching Error**: Log error and treat as no match

### Audit Logging Errors

- **Log Storage Failed**: Log locally and retry asynchronously
- **Query Failed**: Return empty results and log error

## Testing Strategy

### Unit Tests

**Exception Request Handler**:

- Create valid exception request
- Reject request with missing rationale
- Reject request with invalid scope
- Reject request with invalid duration
- Validate rationale length and content
- Validate scope values
- Validate duration values

**Exception Approval Workflow**:

- Route request to administrator
- Get pending requests for administrator
- Approve exception request
- Reject exception request with reason
- Request modifications to exception
- Notify developer of approval
- Notify developer of rejection
- Transition exception to active state

**Exception Registry**:

- Register approved exception
- Query active exceptions
- Find matching exceptions for violation
- Query exceptions by developer
- Query exceptions by standard
- Query exceptions by project
- Query exceptions by status
- Expire exception
- Revoke exception
- Check expiration and update status

**Exception Matcher**:

- Find exception for violation with matching scope
- Return no exception when scope doesn't match
- Return no exception when expired
- Match file-level exceptions
- Match project-level exceptions
- Match workspace-level exceptions

**Exception Auditor**:

- Log request created
- Log request approved
- Log request rejected
- Log exception applied
- Log exception expired
- Query audit log by event type
- Query audit log by date range
- Query audit log by actor

**Exception Reporter**:

- Generate usage report
- Get frequently excepted standards
- Get approval metrics
- Get developer exception stats
- Filter report by date range
- Filter report by standard
- Filter report by project

### Property-Based Tests

**Property 1: Exception Request Completeness**

*For any* exception request, if it is created successfully, it must contain all required fields (developer_id, standard_id, rationale, scope, duration).

**Validates: Requirements F4-5-1.4**

**Property 2: Request Validation Consistency**

*For any* exception request, validation should be deterministic—the same request should always produce the same validation result.

**Validates: Requirements F4-5-1.4**

**Property 3: Scope Matching Accuracy**

*For any* approved exception and any violation, the exception should match the violation if and only if the violation location falls within the exception scope.

**Validates: Requirements F4-5-4.1, F4-5-4.2**

**Property 4: Exception Expiration**

*For any* time-limited exception, once the expiration time passes, the exception should no longer match violations.

**Validates: Requirements F4-5-3.4**

**Property 5: Approval Decision Persistence**

*For any* exception request that is approved, the approved exception record should contain all information from the original request plus approval metadata.

**Validates: Requirements F4-5-3.1**

**Property 6: Audit Trail Completeness**

*For any* exception request or approval action, an audit log entry should be created with timestamp, actor, and action details.

**Validates: Requirements F4-5-4.4**

**Property 7: Query Filter Accuracy**

*For any* exception query with filters, the returned exceptions should match all specified filter criteria.

**Validates: Requirements F4-5-3.3**

**Property 8: Report Aggregation Accuracy**

*For any* exception usage report, the aggregated counts should equal the sum of individual exception records matching the report criteria.

**Validates: Requirements F4-5-5.1**

**Property 9: Approval Rate Calculation**

*For any* approval metrics calculation, the approval rate should equal approved_count / (approved_count + rejected_count).

**Validates: Requirements F4-5-5.4**

**Property 10: Exception Status Transitions**

*For any* exception, valid status transitions are: Pending → Active (on approval) or Pending → Rejected, and Active → Expired (on expiration) or Active → Revoked (on admin action).

**Validates: Requirements F4-5-2.3**

### Integration Tests

- End-to-end exception request workflow (create → approve → use)
- Exception request with rejection and developer notification
- Exception request with modification request and resubmission
- Multiple exceptions for same standard
- Exception scope matching with file, project, and workspace levels
- Exception expiration and automatic status update
- Exception usage during code validation
- Audit log creation and querying
- Report generation with various filters
- Administrator dashboard with pending requests

## Security Considerations

**Access Control**:

- Only developers can create exception requests
- Only workspace administrators can approve/reject exceptions
- Only administrators can revoke exceptions
- Audit logs accessible to administrators and auditors

**Data Protection**:

- Exception requests may contain code locations (PII consideration)
- Audit logs may contain developer information
- Implement log retention policies
- Support log encryption at rest

**Compliance**:

- Complete audit trail for compliance verification
- Support for compliance reporting
- Exception decisions traceable to approver
- Rationale recorded for all exceptions

## Performance Considerations

**Exception Matching Performance**:

- Cache active exceptions in memory
- Index exceptions by standard_id and scope
- Lazy load exception details
- Target: < 10ms exception matching per violation

**Query Performance**:

- Index audit logs by timestamp and event_type
- Support efficient filtering by developer, standard, project
- Batch audit log writes
- Target: < 100ms for typical queries

**Report Generation Performance**:

- Aggregate data efficiently
- Support incremental report generation
- Cache frequently accessed reports
- Target: < 1s for typical reports

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Exception Request Validation

*For any* exception request, if it lacks required fields (rationale, scope, or duration), the system should reject it before routing to administrator.

**Validates: Requirements F4-5-1.4**

### Property 2: Exception Routing

*For any* valid exception request, the system should route it to the workspace administrator for review.

**Validates: Requirements F4-5-2.1**

### Property 3: Pending Request Visibility

*For any* pending exception request, it should appear in the administrator's dashboard with all required information (developer, standard, rationale, scope).

**Validates: Requirements F4-5-2.2**

### Property 4: Approval Decision Options

*For any* exception request under review, the administrator should be able to approve, reject, or request modifications.

**Validates: Requirements F4-5-2.3**

### Property 5: Developer Notification

*For any* exception request that is approved or rejected, the developer should be notified with the decision and rationale.

**Validates: Requirements F4-5-2.4**

### Property 6: Exception Recording

*For any* approved exception, the system should record it with approval timestamp, approver, duration, and scope.

**Validates: Requirements F4-5-3.1**

### Property 7: Exception History

*For any* exception, the system should maintain a complete history of all state changes (created, approved, rejected, expired).

**Validates: Requirements F4-5-3.2**

### Property 8: Exception Querying

*For any* exception query with filters (developer, standard, project, status), the system should return only exceptions matching all filters.

**Validates: Requirements F4-5-3.3**

### Property 9: Exception Expiration

*For any* time-limited exception, once the expiration time passes, the system should automatically transition it to expired status.

**Validates: Requirements F4-5-3.4**

### Property 10: Exception Matching

*For any* code validation, the system should check if an active exception applies to each violation.

**Validates: Requirements F4-5-4.1**

### Property 11: Exception Enforcement

*For any* violation with an active exception, the system should allow the violation without blocking generation.

**Validates: Requirements F4-5-4.2**

### Property 12: Standard Enforcement

*For any* violation without an active exception, the system should enforce the standard violation as normal.

**Validates: Requirements F4-5-4.3**

### Property 13: Exception Usage Logging

*For any* exception applied during validation, the system should log the usage with timestamp, exception_id, and violation details.

**Validates: Requirements F4-5-4.4**

### Property 14: Usage Report Generation

*For any* exception usage report, it should include exception counts grouped by standard, developer, and project.

**Validates: Requirements F4-5-5.1**

### Property 15: Frequently Excepted Standards

*For any* exception usage report, frequently excepted standards should be identified and ranked by exception count.

**Validates: Requirements F4-5-5.2**

### Property 16: Report Filtering

*For any* exception usage report with filters (date range, standard, project), the system should return only data matching all filters.

**Validates: Requirements F4-5-5.3**

### Property 17: Approval Metrics

*For any* exception usage report, it should include approval rate (approved / (approved + rejected)) and average approval duration.

**Validates: Requirements F4-5-5.4**

## Related Components

- **Standards Enforcement** (M4-2): Validates code and checks for exceptions
- **Standards Configuration** (M4-3): Manages standard definitions
- **Standards Compliance Reporting** (M4-4): Includes exception data in reports
- **Workflow Engine**: Orchestrates approval workflow
- **Notification System**: Notifies developers of decisions
- **Audit System**: Stores and queries audit logs

---

**Last Updated**: November 19, 2025
