# M4: Standards System — Milestone Design Document

## Overview

The M4 Standards System provides comprehensive standards validation, enforcement, configuration, compliance reporting, and exception management. This design enables workspace administrators to define, enforce, and monitor coding standards across all generated code while providing developers with controlled exception workflows.

**Strategic Value**: Addresses enterprise governance requirements (REQ-P-3) and competitive differentiation through comprehensive standards management.

## Architecture

### System Components

```
┌─────────────────────────────────────────────────────────────┐
│                    Standards System                          │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │  Standards       │  │  Standards       │                 │
│  │  Validator       │  │  Enforcer        │                 │
│  │  (M4-1)          │  │  (M4-2)          │                 │
│  └──────────────────┘  └──────────────────┘                 │
│           ↓                      ↓                            │
│  ┌──────────────────────────────────────┐                   │
│  │  Standards Configuration Manager     │                   │
│  │  (M4-3)                              │                   │
│  │  - Define standards                  │                   │
│  │  - Manage versions                   │                   │
│  │  - Create profiles                   │                   │
│  │  - Import/Export                     │                   │
│  └──────────────────────────────────────┘                   │
│           ↓                      ↓                            │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │  Compliance      │  │  Exception       │                 │
│  │  Reporter        │  │  Manager         │                 │
│  │  (M4-4)          │  │  (M4-5)          │                 │
│  └──────────────────┘  └──────────────────┘                 │
│           ↓                      ↓                            │
│  ┌──────────────────────────────────────┐                   │
│  │  Audit Logger                        │                   │
│  │  - Log all enforcement actions       │                   │
│  │  - Track exceptions                  │                   │
│  │  - Maintain compliance history       │                   │
│  └──────────────────────────────────────┘                   │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Integration Points

- **Generation Workflow**: Standards validation occurs after code generation
- **Approval Workflow**: Standards enforcement can block generation
- **Learning System**: Compliance data informs pattern extraction
- **CLI Commands**: Standards commands available in CLI
- **Audit System**: All actions logged for compliance

## Components and Interfaces

### 1. Standards Validator (M4-1)

**Purpose**: Validate generated code against configured standards

**Interface**:

```rust
pub trait StandardsValidator {
    async fn validate(
        &self,
        code: &str,
        language: &str,
        standards: &[Standard],
    ) -> Result<ValidationResult>;
}

pub struct ValidationResult {
    pub violations: Vec<Violation>,
    pub total_violations: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
}

pub struct Violation {
    pub standard_id: String,
    pub rule_id: String,
    pub severity: Severity,
    pub location: CodeLocation,
    pub message: String,
    pub suggestion: Option<String>,
}
```

**Responsibilities**:

- Parse code and extract violations
- Match violations against configured standards
- Categorize violations by severity
- Generate correction suggestions
- Report violations with location and context

---

### 2. Standards Enforcer (M4-2)

**Purpose**: Enforce standards during code generation

**Interface**:

```rust
pub trait StandardsEnforcer {
    async fn enforce(
        &self,
        code: &str,
        language: &str,
        project: &str,
    ) -> Result<EnforcementResult>;
}

pub struct EnforcementResult {
    pub allowed: bool,
    pub violations: Vec<Violation>,
    pub blocked_reason: Option<String>,
    pub remediation_steps: Vec<String>,
}
```

**Responsibilities**:

- Check if code passes standards validation
- Block generation on critical violations
- Allow generation on non-critical violations
- Log enforcement actions
- Provide remediation guidance

---

### 3. Standards Configuration Manager (M4-3)

**Purpose**: Manage standards definitions, versions, and profiles

**Interface**:

```rust
pub trait StandardsConfigManager {
    async fn define_standard(&self, standard: StandardDefinition) -> Result<String>;
    async fn get_standard(&self, id: &str) -> Result<Standard>;
    async fn list_standards(&self) -> Result<Vec<Standard>>;
    async fn update_standard(&self, id: &str, updates: StandardUpdate) -> Result<()>;
    async fn version_standard(&self, id: &str) -> Result<String>;
    async fn create_profile(&self, profile: StandardProfile) -> Result<String>;
    async fn import_standards(&self, source: &str) -> Result<Vec<String>>;
    async fn export_standards(&self, ids: &[String]) -> Result<String>;
}

pub struct StandardDefinition {
    pub name: String,
    pub description: String,
    pub category: StandardCategory,
    pub rules: Vec<StandardRuleDefinition>,
    pub metadata: StandardMetadata,
}

pub struct StandardProfile {
    pub name: String,
    pub description: String,
    pub standards: Vec<StandardReference>,
    pub technology_stack: Vec<String>,
}
```

**Responsibilities**:

- Define custom standards
- Manage standard versions
- Create standard profiles
- Import standards from libraries
- Export standards for sharing
- Validate standard definitions

---

### 4. Compliance Reporter (M4-4)

**Purpose**: Generate compliance reports and track trends

**Interface**:

```rust
pub trait ComplianceReporter {
    async fn generate_report(&self, filters: ReportFilters) -> Result<ComplianceReport>;
    async fn get_trends(&self, project: &str, range: DateRange) -> Result<ComplianceTrends>;
    async fn list_non_compliant_projects(&self) -> Result<Vec<ProjectCompliance>>;
    async fn export_report(&self, report: &ComplianceReport, format: ExportFormat) -> Result<String>;
}

pub struct ComplianceReport {
    pub generated_at: DateTime<Utc>,
    pub generated_by: String,
    pub projects: Vec<ProjectCompliance>,
    pub violations_by_standard: HashMap<String, usize>,
    pub violations_by_severity: HashMap<Severity, usize>,
    pub overall_compliance: f32,
}

pub struct ProjectCompliance {
    pub project_id: String,
    pub compliance_percentage: f32,
    pub violation_count: usize,
    pub violations_by_severity: HashMap<Severity, usize>,
    pub last_updated: DateTime<Utc>,
}

pub struct ComplianceTrends {
    pub project_id: String,
    pub data_points: Vec<ComplianceDataPoint>,
    pub trend_direction: TrendDirection,
    pub improvement_rate: f32,
}
```

**Responsibilities**:

- Generate compliance reports
- Track compliance trends over time
- Identify non-compliant projects
- Export compliance data
- Maintain compliance history
- Provide trend analysis

---

### 5. Exception Manager (M4-5)

**Purpose**: Manage standards exceptions with approval workflow

**Interface**:

```rust
pub trait ExceptionManager {
    async fn request_exception(&self, request: ExceptionRequest) -> Result<String>;
    async fn list_pending_exceptions(&self) -> Result<Vec<PendingException>>;
    async fn approve_exception(&self, id: &str, approver: &str) -> Result<()>;
    async fn reject_exception(&self, id: &str, reason: &str) -> Result<()>;
    async fn check_exception(&self, violation: &Violation, scope: &ExceptionScope) -> Result<bool>;
    async fn list_active_exceptions(&self) -> Result<Vec<ActiveException>>;
    async fn report_exception_usage(&self) -> Result<ExceptionUsageReport>;
}

pub struct ExceptionRequest {
    pub developer: String,
    pub standard_id: String,
    pub violation_id: String,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
}

pub struct PendingException {
    pub id: String,
    pub request: ExceptionRequest,
    pub requested_at: DateTime<Utc>,
    pub status: ExceptionStatus,
}

pub struct ActiveException {
    pub id: String,
    pub standard_id: String,
    pub scope: ExceptionScope,
    pub approved_by: String,
    pub approved_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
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
```

**Responsibilities**:

- Accept exception requests from developers
- Route requests to administrators
- Track approval/rejection decisions
- Enforce exception scope
- Expire time-limited exceptions
- Report exception usage

---

### 6. Audit Logger

**Purpose**: Log all standards enforcement actions

**Interface**:

```rust
pub trait AuditLogger {
    async fn log_validation(&self, event: ValidationAuditEvent) -> Result<()>;
    async fn log_enforcement(&self, event: EnforcementAuditEvent) -> Result<()>;
    async fn log_exception(&self, event: ExceptionAuditEvent) -> Result<()>;
    async fn query_logs(&self, filters: AuditFilters) -> Result<Vec<AuditEvent>>;
}

pub struct ValidationAuditEvent {
    pub timestamp: DateTime<Utc>,
    pub project: String,
    pub file: String,
    pub violations_found: usize,
    pub critical_violations: usize,
}

pub struct EnforcementAuditEvent {
    pub timestamp: DateTime<Utc>,
    pub project: String,
    pub action: EnforcementAction,
    pub violations: Vec<Violation>,
    pub result: EnforcementResult,
}

pub struct ExceptionAuditEvent {
    pub timestamp: DateTime<Utc>,
    pub exception_id: String,
    pub action: ExceptionAction,
    pub actor: String,
    pub details: String,
}
```

**Responsibilities**:

- Log all validation events
- Log all enforcement actions
- Log all exception requests and decisions
- Maintain immutable audit trail
- Support audit log queries
- Ensure compliance with retention policies

## Data Models

### Standard

```rust
pub struct Standard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: StandardCategory,
    pub rules: Vec<StandardRule>,
    pub version: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: StandardMetadata,
}

pub struct StandardRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub pattern: String,
    pub severity: Severity,
    pub auto_fixable: bool,
    pub fix_template: Option<String>,
}

pub enum StandardCategory {
    Naming,
    Formatting,
    Architecture,
    Security,
    Performance,
    Testing,
}

pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

pub struct StandardMetadata {
    pub author: String,
    pub license: String,
    pub tags: Vec<String>,
    pub documentation_url: Option<String>,
}
```

### Violation

```rust
pub struct Violation {
    pub id: String,
    pub standard_id: String,
    pub rule_id: String,
    pub severity: Severity,
    pub location: CodeLocation,
    pub message: String,
    pub suggestion: Option<String>,
    pub exception_id: Option<String>,
}

pub struct CodeLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub context: String,
}
```

### Exception

```rust
pub struct Exception {
    pub id: String,
    pub request: ExceptionRequest,
    pub status: ExceptionStatus,
    pub approved_by: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

pub enum ExceptionStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}
```

## Error Handling

### Validation Errors

- **Invalid Standard Definition**: Report schema validation errors with guidance
- **Missing Standards**: Provide clear error when standards are not found
- **Parsing Errors**: Report code parsing errors with context

### Enforcement Errors

- **Critical Violations**: Block generation with clear error message
- **Configuration Errors**: Report configuration issues with remediation steps
- **System Errors**: Log system errors and provide fallback behavior

### Exception Errors

- **Invalid Exception Request**: Validate request completeness
- **Approval Errors**: Handle approval workflow failures
- **Scope Errors**: Validate exception scope is valid

## Testing Strategy

### Unit Tests

- **Validator**: Test violation detection for each rule type
- **Enforcer**: Test blocking logic and severity handling
- **Config Manager**: Test standard definition validation
- **Reporter**: Test report generation and filtering
- **Exception Manager**: Test request/approval workflow
- **Audit Logger**: Test event logging and querying

### Integration Tests

- **End-to-End Validation**: Generate code → validate → report violations
- **End-to-End Enforcement**: Generate code → enforce → block/allow
- **Exception Workflow**: Request → approve → enforce exception
- **Compliance Reporting**: Generate violations → create report → export

### Property-Based Tests

- **Validation Consistency**: Same code always produces same violations
- **Enforcement Idempotence**: Enforcing twice produces same result
- **Exception Scope**: Exceptions only apply to their scope
- **Audit Trail Immutability**: Audit logs cannot be modified

---

**Last Updated**: November 19, 2025
