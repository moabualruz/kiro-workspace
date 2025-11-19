# M4-2: Standards Enforcement — Design Document

## Overview

The Standards Enforcement feature provides a comprehensive system for validating and enforcing coding standards across all code generation operations. It ensures that generated code adheres to organizational guidelines, maintains consistency, and meets quality requirements before being persisted to disk.

**Key Objectives**:

- Automatically validate all generated code against configured standards
- Block non-compliant code generation with clear error messages
- Support dynamic standard updates without system restart
- Provide comprehensive audit logging for compliance tracking
- Enable quick remediation with actionable error messages

## Architecture

### 1. Standards Engine

**Purpose**: Core engine for managing, validating, and enforcing standards

**Components**:

```
StandardsEngine
├── StandardsRegistry
│   ├── Load standards from configuration
│   ├── Manage standard lifecycle
│   └── Support hot-reload
├── StandardsValidator
│   ├── Validate code against standards
│   ├── Collect violations
│   └── Determine severity
├── StandardsEnforcer
│   ├── Apply enforcement policies
│   ├── Block/warn on violations
│   └── Generate remediation suggestions
└── StandardsAuditor
    ├── Log enforcement actions
    ├── Track compliance metrics
    └── Generate audit reports
```

**Responsibilities**:

- Load and manage standards from configuration files
- Validate generated code against all active standards
- Determine violation severity (critical, warning, info)
- Block generation on critical violations
- Log all enforcement actions with full context
- Support dynamic standard updates

### 2. Standards Configuration

**Format**: YAML-based configuration for standards

**Structure**:

```yaml
standards:
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns"
    enabled: true
    severity: critical
    rules:
      - pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to: ["variable", "function"]
        message: "Names must use camelCase"
      - pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to: ["class", "interface"]
        message: "Types must use PascalCase"
  
  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent formatting"
    enabled: true
    severity: warning
    rules:
      - max_line_length: 120
        message: "Lines must not exceed 120 characters"
      - indent_size: 2
        message: "Use 2-space indentation"
  
  - id: documentation
    name: "Documentation Requirements"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    rules:
      - requires_doc: ["public_function", "public_class"]
        message: "Public APIs must have documentation"
```

**Configuration Loading**:

- Load from `.kiro/standards.yaml` in workspace root
- Support per-project overrides in `project/.kiro/standards.yaml`
- Support language-specific standards
- Support hot-reload on configuration changes

### 3. Violation Detection and Reporting

**Violation Model**:

```rust
pub struct StandardViolation {
    pub standard_id: String,
    pub standard_name: String,
    pub rule_id: String,
    pub severity: ViolationSeverity,
    pub location: CodeLocation,
    pub message: String,
    pub remediation_suggestion: Option<String>,
    pub code_snippet: String,
}

pub enum ViolationSeverity {
    Critical,  // Blocks generation
    Warning,   // Logged but allows generation
    Info,      // Informational only
}

pub struct CodeLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub context: String,
}
```

**Violation Collection**:

- Collect all violations during validation
- Group violations by standard
- Sort by severity (critical first)
- Include code snippets for context
- Generate remediation suggestions

**Error Message Format**:

```
Standards Enforcement Failed

Critical Violations (1):
  [naming-conventions] Variable names must use camelCase
    File: src/services/user.service.ts, Line 42
    Found: UserName
    Expected: userName
    Suggestion: Rename variable to use camelCase format

Warnings (2):
  [formatting] Line exceeds maximum length of 120 characters
    File: src/services/user.service.ts, Line 45
    Length: 145 characters
    Suggestion: Break line into multiple statements

  [documentation] Public function missing documentation
    File: src/services/user.service.ts, Line 50
    Function: createUser
    Suggestion: Add JSDoc comment above function
```

### 4. Enforcement Policies

**Policy Types**:

1. **Block Policy**: Critical violations block generation
2. **Warn Policy**: Warnings logged but generation proceeds
3. **Report Policy**: Violations reported but not enforced
4. **Auto-Fix Policy**: Violations automatically corrected

**Policy Configuration**:

```yaml
enforcement:
  critical_violations: block  # block | warn | report
  warnings: warn              # block | warn | report
  info_messages: report       # block | warn | report
  auto_fix_enabled: false     # Enable automatic corrections
  auto_fix_standards:         # Standards that can be auto-fixed
    - formatting
    - naming-conventions
```

**Enforcement Flow**:

```
Code Generated
    ↓
Validate Against Standards
    ↓
Collect Violations
    ↓
Determine Severity
    ↓
Apply Enforcement Policy
    ├─ Critical + Block → Reject Generation
    ├─ Critical + Warn → Log & Continue
    ├─ Warning + Block → Reject Generation
    ├─ Warning + Warn → Log & Continue
    └─ Info → Log & Continue
    ↓
Return Result (Success/Failure)
```

### 5. Audit Logging

**Audit Log Entry**:

```rust
pub struct AuditLogEntry {
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_count: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub enforcement_action: EnforcementAction,
    pub user_id: Option<String>,
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub generated_file: String,
    pub violations: Vec<StandardViolation>,
    pub correlation_id: String,
}

pub enum AuditEventType {
    StandardsEnforced,
    ViolationDetected,
    GenerationBlocked,
    GenerationApproved,
    StandardsUpdated,
}

pub enum EnforcementAction {
    Blocked,
    Warned,
    Reported,
    AutoFixed,
}
```

**Audit Log Storage**:

- Store in structured format (JSON)
- Include full violation details
- Include code snippets for context
- Support querying by standard, date range, severity
- Retention policy: 90 days by default

**Audit Log Queries**:

```rust
pub trait AuditLogger {
    async fn log_enforcement(&self, entry: AuditLogEntry) -> Result<()>;
    async fn query_by_standard(&self, standard_id: &str, range: DateRange) -> Result<Vec<AuditLogEntry>>;
    async fn query_by_severity(&self, severity: ViolationSeverity, range: DateRange) -> Result<Vec<AuditLogEntry>>;
    async fn query_by_project(&self, project_id: &str, range: DateRange) -> Result<Vec<AuditLogEntry>>;
    async fn get_compliance_metrics(&self, range: DateRange) -> Result<ComplianceMetrics>;
}
```

### 6. Dynamic Standard Updates

**Update Mechanism**:

1. **Configuration Change Detection**:
   - Watch for changes to standards configuration files
   - Detect file modifications
   - Trigger reload on change

2. **Hot Reload Process**:
   - Parse new configuration
   - Validate configuration syntax
   - Validate standard definitions
   - Swap active standards registry
   - Log configuration change

3. **Backward Compatibility**:
   - Previously generated code not affected
   - New standards apply only to future generation
   - Support standard versioning

**Configuration Validation**:

```rust
pub trait StandardsValidator {
    fn validate_configuration(&self, config: &StandardsConfig) -> Result<(), ValidationError>;
    fn validate_standard(&self, standard: &Standard) -> Result<(), ValidationError>;
    fn validate_rule(&self, rule: &Rule) -> Result<(), ValidationError>;
}
```

### 7. Integration Points

**Integration with Code Generation**:

```
Code Generator
    ↓
Generate Code
    ↓
Standards Enforcement
    ├─ Validate
    ├─ Collect Violations
    ├─ Apply Policy
    └─ Log Audit Entry
    ↓
Return Result
    ├─ Success → Write to Disk
    └─ Failure → Return Error
```

**Integration with Workflow Engine**:

- Standards enforcement as a workflow phase
- Support for conditional enforcement based on workflow context
- Integration with approval workflows
- Support for standards override with approval

## Components and Interfaces

### 1. StandardsRegistry

**Purpose**: Manage standards lifecycle and configuration

**Interface**:

```rust
pub trait StandardsRegistry {
    async fn load_standards(&mut self, config_path: &Path) -> Result<()>;
    async fn reload_standards(&mut self) -> Result<()>;
    fn get_standard(&self, id: &str) -> Option<&Standard>;
    fn get_all_standards(&self) -> Vec<&Standard>;
    fn is_enabled(&self, standard_id: &str) -> bool;
    fn enable_standard(&mut self, standard_id: &str) -> Result<()>;
    fn disable_standard(&mut self, standard_id: &str) -> Result<()>;
}
```

### 2. StandardsValidator

**Purpose**: Validate code against standards

**Interface**:

```rust
pub trait StandardsValidator {
    async fn validate_code(&self, code: &str, language: &str) -> Result<ValidationResult>;
    fn validate_against_standard(&self, code: &str, standard: &Standard) -> Result<Vec<StandardViolation>>;
    fn validate_rule(&self, code: &str, rule: &Rule) -> Result<Vec<StandardViolation>>;
}

pub struct ValidationResult {
    pub violations: Vec<StandardViolation>,
    pub has_critical: bool,
    pub has_warnings: bool,
    pub total_violations: usize,
}
```

### 3. StandardsEnforcer

**Purpose**: Apply enforcement policies and make decisions

**Interface**:

```rust
pub trait StandardsEnforcer {
    async fn enforce(&self, validation_result: &ValidationResult) -> Result<EnforcementResult>;
    fn should_block(&self, violations: &[StandardViolation]) -> bool;
    fn generate_error_message(&self, violations: &[StandardViolation]) -> String;
    fn generate_remediation_suggestions(&self, violations: &[StandardViolation]) -> Vec<String>;
}

pub struct EnforcementResult {
    pub allowed: bool,
    pub action: EnforcementAction,
    pub message: String,
    pub suggestions: Vec<String>,
}
```

### 4. StandardsAuditor

**Purpose**: Log and track enforcement actions

**Interface**:

```rust
pub trait StandardsAuditor {
    async fn log_enforcement(&self, entry: AuditLogEntry) -> Result<()>;
    async fn query_by_standard(&self, standard_id: &str, range: DateRange) -> Result<Vec<AuditLogEntry>>;
    async fn query_by_severity(&self, severity: ViolationSeverity, range: DateRange) -> Result<Vec<AuditLogEntry>>;
    async fn get_compliance_metrics(&self, range: DateRange) -> Result<ComplianceMetrics>;
}
```

## Data Models

### Standard

```rust
pub struct Standard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub severity: ViolationSeverity,
    pub applies_to: Vec<String>,  // Languages/frameworks
    pub rules: Vec<Rule>,
    pub version: String,
}

pub struct Rule {
    pub id: String,
    pub pattern: String,
    pub applies_to: Vec<String>,  // Code element types
    pub message: String,
    pub remediation_suggestion: Option<String>,
}
```

### Violation

```rust
pub struct StandardViolation {
    pub standard_id: String,
    pub standard_name: String,
    pub rule_id: String,
    pub severity: ViolationSeverity,
    pub location: CodeLocation,
    pub message: String,
    pub remediation_suggestion: Option<String>,
    pub code_snippet: String,
}

pub struct CodeLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub context: String,
}
```

## Error Handling

**Error Types**:

```rust
pub enum StandardsError {
    ConfigurationError(String),
    ValidationError(String),
    EnforcementError(String),
    AuditError(String),
    IOError(String),
}
```

**Error Recovery**:

- Configuration errors: Log and use previous configuration
- Validation errors: Report to user with details
- Enforcement errors: Log and allow generation (fail-open)
- Audit errors: Log locally and retry

## Testing Strategy

### Unit Tests

**StandardsRegistry Tests**:

- Load valid configuration
- Load invalid configuration (error handling)
- Reload configuration
- Enable/disable standards
- Query standards

**StandardsValidator Tests**:

- Validate code against single standard
- Validate code against multiple standards
- Detect naming violations
- Detect formatting violations
- Detect documentation violations
- Handle language-specific rules

**StandardsEnforcer Tests**:

- Block on critical violations
- Warn on non-critical violations
- Generate appropriate error messages
- Generate remediation suggestions
- Apply enforcement policies

**StandardsAuditor Tests**:

- Log enforcement actions
- Query by standard
- Query by severity
- Query by date range
- Calculate compliance metrics

### Property-Based Tests

**Property 1: Violation Consistency**

*For any* generated code and any set of standards, validating the same code multiple times should produce the same violations.

**Property 2: Enforcement Determinism**

*For any* set of violations and enforcement policy, the enforcement decision should be deterministic and reproducible.

**Property 3: Audit Trail Completeness**

*For any* enforcement action, the audit log should contain all relevant information needed to reconstruct the enforcement decision.

**Property 4: Configuration Hot-Reload**

*For any* configuration change, standards should be updated without affecting previously generated code or in-flight generation operations.

### Integration Tests

- End-to-end code generation with standards enforcement
- Standards enforcement with multiple standards
- Dynamic standard updates during generation
- Audit logging and querying
- Error handling and recovery

## Security Considerations

**Access Control**:

- Only workspace administrators can configure standards
- Audit logs accessible to administrators and auditors
- Standards configuration versioned and tracked

**Data Protection**:

- Audit logs may contain code snippets (PII consideration)
- Implement log retention policies
- Support log encryption at rest

**Compliance**:

- Audit trail for compliance verification
- Support for compliance reporting
- Integration with compliance frameworks

## Performance Considerations

**Validation Performance**:

- Cache compiled standards patterns
- Parallel validation of independent rules
- Incremental validation for large files
- Target: < 100ms validation per file

**Audit Logging Performance**:

- Asynchronous audit logging
- Batch audit log writes
- Efficient log storage and querying
- Target: < 10ms logging overhead

**Memory Usage**:

- Lazy load standards
- Stream large files during validation
- Efficient violation collection
- Target: < 50MB memory for standards engine

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

**Property 1: Standards Application Consistency**

*For any* configured standards and any generated code, the standards should be applied to all subsequent generation operations consistently.

**Validates: Requirements F4-2-1.1**

**Property 2: Validation Before Return**

*For any* generated code, the system should validate the code against all active standards before returning it to the user.

**Validates: Requirements F4-2-1.2**

**Property 3: Critical Violation Blocking**

*For any* generated code that violates critical standards, the system should block generation and report violations before code is written to disk.

**Validates: Requirements F4-2-1.3**

**Property 4: Dynamic Standard Application**

*For any* standard update, the system should apply updated standards to all subsequent generation operations without affecting previously generated code.

**Validates: Requirements F4-2-2.1, F4-2-2.2**

**Property 5: Standard Removal Enforcement**

*For any* removed standard, the system should stop enforcing that standard for future generation operations.

**Validates: Requirements F4-2-2.3**

**Property 6: Audit Log Completeness**

*For any* enforcement action, the audit log should contain timestamp, standard name, violation details, and resolution status.

**Validates: Requirements F4-2-3.1**

**Property 7: Blocking Action Logging**

*For any* code generation blocked due to standard violations, the audit log should contain the blocking action with specific violations that caused the block.

**Validates: Requirements F4-2-3.2**

**Property 8: Audit Log Filtering**

*For any* audit log query with filters (standard, date range, severity), the system should return only logs matching all specified filters.

**Validates: Requirements F4-2-3.3**

**Property 9: Error Message Content**

*For any* enforcement failure, the error message should include the standard name, violation description, and location in generated code.

**Validates: Requirements F4-2-4.1**

**Property 10: Remediation Suggestions**

*For any* enforcement failure, the error message should provide remediation steps or suggestions for resolving the violation.

**Validates: Requirements F4-2-4.2**

**Property 11: Multi-Violation Reporting**

*For any* code with multiple standard violations, all violations should be reported in a single error message organized by severity (critical first, then warnings, then info).

**Validates: Requirements F4-2-4.3**

## Related Components

- **Standards Validation** (M4-1): Validates code against standards
- **Code Generation Engine**: Generates code that is validated
- **Workflow Engine**: Orchestrates generation and enforcement
- **Audit System**: Stores and queries audit logs
- **Configuration Management**: Manages standards configuration

---

**Last Updated**: November 19, 2025
