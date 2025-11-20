# M4: Standards System — Complete API Reference

## Overview

This document provides a comprehensive API reference for the M4 Standards System. It covers all interfaces, data models, and integration patterns for standards validation, enforcement, configuration management, compliance reporting, and exception management.

## Table of Contents

1. [Core Interfaces](#core-interfaces)
2. [Standards Validation API](#standards-validation-api)
3. [Standards Enforcement API](#standards-enforcement-api)
4. [Standards Configuration API](#standards-configuration-api)
5. [Compliance Reporting API](#compliance-reporting-api)
6. [Exception Management API](#exception-management-api)
7. [Audit Logging API](#audit-logging-api)
8. [Data Models](#data-models)
9. [Error Handling](#error-handling)
10. [Integration Patterns](#integration-patterns)
11. [Usage Examples](#usage-examples)

---

## Core Interfaces

### StandardsValidator

Validates code against configured standards.

```rust
pub trait StandardsValidator {
    async fn validate(
        &self,
        code: &str,
        language: &str,
        standards: &[Standard],
    ) -> Result<ValidationResult>;
    
    async fn validate_file(
        &self,
        file_path: &str,
        language: &str,
    ) -> Result<ValidationResult>;
}
```

**Methods**:

- `validate()`: Validate code string against standards
- `validate_file()`: Validate file against standards

**Returns**: `ValidationResult` containing violations and statistics

---

### StandardsEnforcer

Enforces standards during code generation.

```rust
pub trait StandardsEnforcer {
    async fn enforce(
        &self,
        code: &str,
        language: &str,
        project: &str,
    ) -> Result<EnforcementResult>;
    
    async fn check_exception(
        &self,
        violation: &Violation,
        scope: &ExceptionScope,
    ) -> Result<bool>;
}
```

**Methods**:

- `enforce()`: Enforce standards and return enforcement result
- `check_exception()`: Check if violation has active exception

**Returns**: `EnforcementResult` with enforcement decision

---

### StandardsConfigManager

Manages standards definitions and configurations.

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
```

**Methods**:

- `define_standard()`: Create new standard
- `get_standard()`: Retrieve standard by ID
- `list_standards()`: List all standards
- `update_standard()`: Update standard definition
- `version_standard()`: Create new version of standard
- `create_profile()`: Create standard profile
- `import_standards()`: Import standards from source
- `export_standards()`: Export standards to format

---

### ComplianceReporter

Generates compliance reports and tracks trends.

```rust
pub trait ComplianceReporter {
    async fn generate_report(&self, filters: ReportFilters) -> Result<ComplianceReport>;
    async fn get_trends(&self, project: &str, range: DateRange) -> Result<ComplianceTrends>;
    async fn list_non_compliant_projects(&self) -> Result<Vec<ProjectCompliance>>;
    async fn export_report(&self, report: &ComplianceReport, format: ExportFormat) -> Result<String>;
}
```

**Methods**:

- `generate_report()`: Generate compliance report
- `get_trends()`: Get compliance trends over time
- `list_non_compliant_projects()`: List projects below compliance threshold
- `export_report()`: Export report in specified format

---

### ExceptionManager

Manages standards exceptions with approval workflow.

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
```

**Methods**:

- `request_exception()`: Request new exception
- `list_pending_exceptions()`: List pending requests
- `approve_exception()`: Approve exception request
- `reject_exception()`: Reject exception request
- `check_exception()`: Check if violation has exception
- `list_active_exceptions()`: List active exceptions
- `report_exception_usage()`: Generate exception usage report

---

### AuditLogger

Logs all standards enforcement actions.

```rust
pub trait AuditLogger {
    async fn log_validation(&self, event: ValidationAuditEvent) -> Result<()>;
    async fn log_enforcement(&self, event: EnforcementAuditEvent) -> Result<()>;
    async fn log_exception(&self, event: ExceptionAuditEvent) -> Result<()>;
    async fn query_logs(&self, filters: AuditFilters) -> Result<Vec<AuditEvent>>;
}
```

**Methods**:

- `log_validation()`: Log validation event
- `log_enforcement()`: Log enforcement action
- `log_exception()`: Log exception action
- `query_logs()`: Query audit logs with filters

---

## Standards Validation API

### StandardsValidationService

High-level service for standards validation.

```rust
pub struct StandardsValidationService {
    validator: Box<dyn StandardsValidator>,
    config_manager: Box<dyn StandardsConfigManager>,
    audit_logger: Box<dyn AuditLogger>,
}

impl StandardsValidationService {
    pub async fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> Result<ValidationResult>;
    
    pub async fn validate_file(&self, file_path: &str) -> Result<ValidationResult>;
    
    pub async fn get_standards_config(&self, workspace_id: &str) -> Result<StandardsConfig>;
    
    pub async fn update_standards_config(
        &self,
        workspace_id: &str,
        config: StandardsConfig,
    ) -> Result<()>;
}
```

**Usage Example**:

```rust
let service = StandardsValidationService::new(config).await?;

// Validate code
let result = service.validate_code(
    "const userName = 'John';",
    "typescript",
    "src/main.ts"
).await?;

// Check violations
for violation in &result.violations {
    println!("Violation: {} at line {}", violation.message, violation.location.line);
}

// Get statistics
println!("Total violations: {}", result.total_violations);
println!("Critical violations: {}", result.critical_count);
```

---

## Standards Enforcement API

### StandardsEnforcementService

High-level service for standards enforcement.

```rust
pub struct StandardsEnforcementService {
    enforcer: Box<dyn StandardsEnforcer>,
    exception_manager: Box<dyn ExceptionManager>,
    audit_logger: Box<dyn AuditLogger>,
}

impl StandardsEnforcementService {
    pub async fn enforce_standards(
        &self,
        code: &str,
        language: &str,
        project: &str,
    ) -> Result<EnforcementResult>;
    
    pub async fn should_block_generation(
        &self,
        violations: &[Violation],
        project: &str,
    ) -> Result<bool>;
}
```

**Usage Example**:

```rust
let service = StandardsEnforcementService::new(config).await?;

// Enforce standards
let result = service.enforce_standards(
    generated_code,
    "typescript",
    "my-project"
).await?;

if !result.allowed {
    eprintln!("Generation blocked: {}", result.blocked_reason.unwrap());
    for step in &result.remediation_steps {
        eprintln!("  - {}", step);
    }
    return Err("Standards enforcement failed".into());
}

println!("Code generation allowed");
```

---

## Standards Configuration API

### StandardsConfigManager

Manages standards definitions and configurations.

```rust
pub struct StandardsConfig {
    pub standards: Vec<Standard>,
    pub profiles: Vec<StandardProfile>,
    pub enforcement_policy: EnforcementPolicy,
    pub metadata: ConfigMetadata,
}

pub struct Standard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: StandardCategory,
    pub rules: Vec<StandardRule>,
    pub version: String,
    pub enabled: bool,
}

pub struct StandardRule {
    pub id: String,
    pub name: String,
    pub pattern: String,
    pub severity: Severity,
    pub auto_fixable: bool,
    pub fix_template: Option<String>,
}

pub struct StandardProfile {
    pub name: String,
    pub description: String,
    pub standards: Vec<StandardReference>,
    pub technology_stack: Vec<String>,
}
```

**Usage Example**:

```rust
let manager = StandardsConfigManager::new(config).await?;

// Define new standard
let standard = StandardDefinition {
    name: "Naming Conventions".to_string(),
    description: "Enforce consistent naming patterns".to_string(),
    category: StandardCategory::Naming,
    rules: vec![
        StandardRuleDefinition {
            id: "camel-case-variables".to_string(),
            pattern: "^[a-z][a-zA-Z0-9]*$".to_string(),
            severity: Severity::Error,
            // ...
        }
    ],
    metadata: StandardMetadata {
        author: "team@example.com".to_string(),
        license: "MIT".to_string(),
        tags: vec!["naming".to_string()],
        documentation_url: Some("https://example.com/standards".to_string()),
    },
};

let standard_id = manager.define_standard(standard).await?;
println!("Standard created: {}", standard_id);

// Create profile
let profile = StandardProfile {
    name: "TypeScript Best Practices".to_string(),
    description: "Standards for TypeScript projects".to_string(),
    standards: vec![
        StandardReference {
            id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
        }
    ],
    technology_stack: vec!["typescript".to_string()],
};

let profile_id = manager.create_profile(profile).await?;
println!("Profile created: {}", profile_id);
```

---

## Compliance Reporting API

### ComplianceReportingService

High-level service for compliance reporting.

```rust
pub struct ComplianceReportingService {
    reporter: Box<dyn ComplianceReporter>,
    audit_logger: Box<dyn AuditLogger>,
}

impl ComplianceReportingService {
    pub async fn generate_report(
        &self,
        filters: ReportFilters,
    ) -> Result<ComplianceReport>;
    
    pub async fn export_report(
        &self,
        report: &ComplianceReport,
        format: ExportFormat,
    ) -> Result<String>;
    
    pub async fn get_compliance_metrics(
        &self,
        range: DateRange,
    ) -> Result<ComplianceMetrics>;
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
```

**Usage Example**:

```rust
let service = ComplianceReportingService::new(config).await?;

// Generate report
let report = service.generate_report(ReportFilters {
    projects: None,
    standards: None,
    severity: Some(Severity::Error),
    date_range: Some(DateRange::last_30_days()),
}).await?;

// Export to HTML
let html = service.export_report(&report, ExportFormat::Html).await?;
std::fs::write("compliance-report.html", html)?;

// Get metrics
let metrics = service.get_compliance_metrics(DateRange::last_30_days()).await?;
println!("Overall compliance: {:.1}%", metrics.overall_compliance);
println!("Trend: {:?}", metrics.trend_direction);
```

---

## Exception Management API

### ExceptionManagementService

High-level service for exception management.

```rust
pub struct ExceptionManagementService {
    manager: Box<dyn ExceptionManager>,
    audit_logger: Box<dyn AuditLogger>,
}

impl ExceptionManagementService {
    pub async fn request_exception(
        &self,
        request: ExceptionRequest,
    ) -> Result<String>;
    
    pub async fn approve_exception(
        &self,
        id: &str,
        approver: &str,
        notes: Option<String>,
    ) -> Result<()>;
    
    pub async fn reject_exception(
        &self,
        id: &str,
        reason: String,
    ) -> Result<()>;
    
    pub async fn check_exception(
        &self,
        violation: &Violation,
        scope: &ExceptionScope,
    ) -> Result<bool>;
}

pub struct ExceptionRequest {
    pub developer: String,
    pub standard_id: String,
    pub violation_id: String,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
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

**Usage Example**:

```rust
let service = ExceptionManagementService::new(config).await?;

// Request exception
let request = ExceptionRequest {
    developer: "alice@example.com".to_string(),
    standard_id: "naming-conventions".to_string(),
    violation_id: "violation-12345".to_string(),
    rationale: "Legacy API handler that cannot be refactored".to_string(),
    scope: ExceptionScope::File(PathBuf::from("src/legacy/old-api.ts")),
    duration: ExceptionDuration::Permanent,
};

let request_id = service.request_exception(request).await?;
println!("Exception requested: {}", request_id);

// Approve exception (admin)
service.approve_exception(
    &request_id,
    "admin@example.com",
    Some("Approved: Legacy system integration".to_string()),
).await?;

// Check exception
let has_exception = service.check_exception(
    &violation,
    &ExceptionScope::File(PathBuf::from("src/legacy/old-api.ts")),
).await?;

if has_exception {
    println!("Violation is covered by active exception");
}
```

---

## Audit Logging API

### AuditLoggingService

High-level service for audit logging.

```rust
pub struct AuditLoggingService {
    logger: Box<dyn AuditLogger>,
}

impl AuditLoggingService {
    pub async fn log_validation(&self, event: ValidationAuditEvent) -> Result<()>;
    pub async fn log_enforcement(&self, event: EnforcementAuditEvent) -> Result<()>;
    pub async fn log_exception(&self, event: ExceptionAuditEvent) -> Result<()>;
    
    pub async fn query_logs(
        &self,
        filters: AuditFilters,
    ) -> Result<Vec<AuditEvent>>;
    
    pub async fn export_logs(
        &self,
        filters: AuditFilters,
        format: ExportFormat,
    ) -> Result<String>;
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

**Usage Example**:

```rust
let service = AuditLoggingService::new(config).await?;

// Log validation event
service.log_validation(ValidationAuditEvent {
    timestamp: Utc::now(),
    project: "my-project".to_string(),
    file: "src/main.ts".to_string(),
    violations_found: 5,
    critical_violations: 1,
}).await?;

// Query logs
let logs = service.query_logs(AuditFilters {
    project: Some("my-project".to_string()),
    standard: Some("naming-conventions".to_string()),
    date_range: Some(DateRange::last_7_days()),
    ..Default::default()
}).await?;

for log in logs {
    println!("Event: {:?} at {}", log.event_type, log.timestamp);
}

// Export logs
let csv = service.export_logs(
    AuditFilters::default(),
    ExportFormat::Csv,
).await?;
std::fs::write("audit-logs.csv", csv)?;
```

---

## Data Models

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

pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}
```

### ValidationResult

```rust
pub struct ValidationResult {
    pub violations: Vec<Violation>,
    pub total_violations: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
}
```

### EnforcementResult

```rust
pub struct EnforcementResult {
    pub allowed: bool,
    pub violations: Vec<Violation>,
    pub blocked_reason: Option<String>,
    pub remediation_steps: Vec<String>,
}
```

---

## Error Handling

### StandardsError

```rust
pub enum StandardsError {
    ValidationError(String),
    ConfigurationError(String),
    EnforcementError(String),
    ExceptionError(String),
    AuditError(String),
    NotFound(String),
    Unauthorized(String),
    InternalError(String),
}

impl std::fmt::Display for StandardsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            StandardsError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            StandardsError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
            StandardsError::EnforcementError(msg) => write!(f, "Enforcement error: {}", msg),
            StandardsError::ExceptionError(msg) => write!(f, "Exception error: {}", msg),
            StandardsError::AuditError(msg) => write!(f, "Audit error: {}", msg),
            StandardsError::NotFound(msg) => write!(f, "Not found: {}", msg),
            StandardsError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
            StandardsError::InternalError(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}
```

---

## Integration Patterns

### Integration with Code Generation

```rust
// In code generation workflow
async fn generate_code(spec: &CodeSpec) -> Result<String> {
    // Generate code
    let code = generate_code_impl(spec).await?;
    
    // Validate against standards
    let validation_result = validation_service.validate_code(
        &code,
        &spec.language,
        &spec.file_path,
    ).await?;
    
    // Enforce standards
    let enforcement_result = enforcement_service.enforce_standards(
        &code,
        &spec.language,
        &spec.project,
    ).await?;
    
    if !enforcement_result.allowed {
        return Err(format!("Standards enforcement failed: {}", 
            enforcement_result.blocked_reason.unwrap()));
    }
    
    Ok(code)
}
```

### Integration with CLI

```rust
// In CLI command handler
async fn handle_validate_command(args: ValidateArgs) -> Result<()> {
    let service = StandardsValidationService::new(config).await?;
    
    let result = service.validate_file(&args.file_path).await?;
    
    // Print violations
    for violation in &result.violations {
        println!("{}:{}:{}: {} [{}]",
            violation.location.file,
            violation.location.line,
            violation.location.column,
            violation.message,
            violation.severity);
        
        if let Some(suggestion) = &violation.suggestion {
            println!("  Suggestion: {}", suggestion);
        }
    }
    
    // Print summary
    println!("\nTotal violations: {}", result.total_violations);
    println!("Critical: {}, Errors: {}, Warnings: {}, Info: {}",
        result.critical_count,
        result.error_count,
        result.warning_count,
        result.info_count);
    
    Ok(())
}
```

---

## Usage Examples

### Complete Validation Example

```rust
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize service
    let config = StandardsConfig::load(".kiro/standards.yaml").await?;
    let service = StandardsValidationService::new(config).await?;
    
    // Validate code
    let code = r#"
        const userName = "John";
        function getUserName() {
            return userName;
        }
    "#;
    
    let result = service.validate_code(code, "typescript", "src/main.ts").await?;
    
    // Process violations
    if result.total_violations > 0 {
        println!("Found {} violations:", result.total_violations);
        
        for violation in &result.violations {
            println!("\n[{}] {}", violation.severity, violation.message);
            println!("  Location: {}:{}", violation.location.line, violation.location.column);
            
            if let Some(suggestion) = &violation.suggestion {
                println!("  Suggestion: {}", suggestion);
            }
        }
    } else {
        println!("No violations found!");
    }
    
    Ok(())
}
```

### Complete Exception Management Example

```rust
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize service
    let service = ExceptionManagementService::new(config).await?;
    
    // Request exception
    let request = ExceptionRequest {
        developer: "alice@example.com".to_string(),
        standard_id: "naming-conventions".to_string(),
        violation_id: "violation-12345".to_string(),
        rationale: "Legacy API handler".to_string(),
        scope: ExceptionScope::File(PathBuf::from("src/legacy.ts")),
        duration: ExceptionDuration::Permanent,
    };
    
    let request_id = service.request_exception(request).await?;
    println!("Exception requested: {}", request_id);
    
    // List pending exceptions (admin)
    let pending = service.list_pending_exceptions().await?;
    for exc in pending {
        println!("Pending: {} from {}", exc.id, exc.request.developer);
    }
    
    // Approve exception (admin)
    service.approve_exception(
        &request_id,
        "admin@example.com",
        Some("Approved".to_string()),
    ).await?;
    
    // Check exception
    let has_exception = service.check_exception(
        &violation,
        &ExceptionScope::File(PathBuf::from("src/legacy.ts")),
    ).await?;
    
    println!("Exception active: {}", has_exception);
    
    Ok(())
}
```

---

## Related Documentation

- [Standards Validation API](./m4-standards-validation-api.md)
- [Standards Enforcement API](./m4-standards-enforcement-api.md)
- [Compliance Reporting Guide](./m4-standards-compliance-reporting.md)
- [Exception Management Guide](./standards-exception-admin-guide.md)
- [CLI Commands](./m4-standards-validation-cli-commands.md)

---

**Last Updated**: November 20, 2025

