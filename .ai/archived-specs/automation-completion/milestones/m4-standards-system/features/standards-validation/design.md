# M4-1: Standards Validation — Design Document

## Overview

Standards Validation is a core component of the M4 Standards System that ensures all generated code conforms to configured coding standards. The system validates code immediately after generation, provides detailed violation reports with location information, suggests corrections where possible, and blocks critical violations from being committed.

The design follows a modular architecture with clear separation between validation rules, violation reporting, and correction suggestion engines. This enables extensibility for new standards and languages while maintaining performance and accuracy.

## Architecture

### High-Level Flow

```mermaid
graph TD
    A["Generated Code"] --> B["Standards Configuration Loader"]
    B --> C["Language-Specific Validators"]
    C --> C1["Syntax Validator"]
    C --> C2["Style Validator"]
    C --> C3["Complexity Validator"]
    C --> C4["Security Validator"]
    C1 --> D["Violation Aggregator"]
    C2 --> D
    C3 --> D
    C4 --> D
    D --> E["Severity Classifier"]
    E --> F["Correction Suggester"]
    F --> G["Report Generator"]
    G --> H["Violation Report"]
    H --> I{"Critical Violations?"}
    I -->|Yes| J["Block Generation"]
    I -->|No| K["Allow with Warnings"]
```

### Core Components

#### 1. Standards Configuration Manager

**Responsibility**: Load, validate, and manage standards configuration

**Key Functions**:

- Load standards from workspace configuration files
- Validate configuration syntax and references
- Provide standards lookup by language and category
- Support standards inheritance and overrides
- Cache validated configurations for performance

**Data Structure**:

```rust
pub struct StandardsConfig {
    pub version: String,
    pub standards: HashMap<String, LanguageStandards>,
    pub severity_levels: HashMap<String, SeverityLevel>,
    pub critical_rules: Vec<String>,
}

pub struct LanguageStandards {
    pub language: String,
    pub rules: Vec<StandardRule>,
    pub enabled: bool,
}

pub struct StandardRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub severity: SeverityLevel,
    pub enabled: bool,
    pub parameters: HashMap<String, String>,
}

pub enum SeverityLevel {
    Error,
    Warning,
    Info,
}
```

#### 2. Validator Engine

**Responsibility**: Execute validation rules against generated code

**Key Functions**:

- Parse code into AST or token stream
- Apply language-specific validators
- Collect violations with precise location information
- Support multiple validation strategies (static analysis, linting, complexity analysis)
- Handle language-specific syntax and semantics

**Validator Types**:

```rust
pub trait CodeValidator: Send + Sync {
    fn validate(&self, code: &str, config: &StandardRule) -> Result<Vec<Violation>>;
    fn supports_language(&self, language: &str) -> bool;
}

pub struct SyntaxValidator;
pub struct StyleValidator;
pub struct ComplexityValidator;
pub struct SecurityValidator;
```

**Violation Structure**:

```rust
pub struct Violation {
    pub rule_id: String,
    pub rule_name: String,
    pub severity: SeverityLevel,
    pub file_path: String,
    pub line_number: usize,
    pub column_number: usize,
    pub message: String,
    pub code_snippet: String,
    pub suggestion: Option<CorrectionSuggestion>,
}

pub struct CorrectionSuggestion {
    pub description: String,
    pub corrected_code: Option<String>,
    pub guidance: String,
    pub is_deterministic: bool,
}
```

#### 3. Violation Aggregator

**Responsibility**: Collect and organize violations from all validators

**Key Functions**:

- Aggregate violations from multiple validators
- Deduplicate violations
- Sort violations by severity and location
- Group violations by file and category
- Calculate violation statistics

**Output Structure**:

```rust
pub struct ViolationReport {
    pub total_violations: usize,
    pub violations_by_severity: HashMap<SeverityLevel, usize>,
    pub violations_by_file: HashMap<String, Vec<Violation>>,
    pub violations_by_rule: HashMap<String, Vec<Violation>>,
    pub has_critical_violations: bool,
    pub generated_at: DateTime<Utc>,
}
```

#### 4. Correction Suggester

**Responsibility**: Generate correction suggestions for violations

**Key Functions**:

- Analyze violation patterns
- Generate deterministic fixes (e.g., formatting, naming)
- Provide guidance for non-deterministic fixes (e.g., complexity reduction)
- Include code snippets showing corrections
- Prioritize suggestions by impact and ease of implementation

**Suggestion Types**:

```rust
pub enum SuggestionType {
    AutomaticFix(String),           // Corrected code
    GuidedFix(String),              // Guidance for manual fix
    ReferenceLink(String),          // Link to documentation
}
```

#### 5. Report Generator

**Responsibility**: Format and present violation reports

**Key Functions**:

- Generate human-readable violation reports
- Support multiple output formats (text, JSON, HTML)
- Include violation details, suggestions, and statistics
- Provide clear categorization and sorting
- Support filtering and searching

**Output Formats**:

```rust
pub enum ReportFormat {
    PlainText,
    JSON,
    HTML,
    Markdown,
}

pub struct FormattedReport {
    pub format: ReportFormat,
    pub content: String,
    pub summary: ReportSummary,
}

pub struct ReportSummary {
    pub total_violations: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub files_affected: usize,
}
```

## Components and Interfaces

### Standards Validation Service

**Primary Interface**:

```rust
pub trait StandardsValidationService {
    async fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> Result<ViolationReport>;
    
    async fn validate_with_config(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        config: &StandardsConfig,
    ) -> Result<ViolationReport>;
    
    async fn get_standards_config(&self, workspace_id: &str) -> Result<StandardsConfig>;
    
    async fn update_standards_config(
        &self,
        workspace_id: &str,
        config: StandardsConfig,
    ) -> Result<()>;
    
    async fn validate_config(&self, config: &StandardsConfig) -> Result<ConfigValidationResult>;
}
```

### Integration Points

#### 1. Code Generation Pipeline

Standards validation integrates into the code generation workflow:

```mermaid
graph TD
    A["Generate Code"] --> B["Validate Against Standards"]
    B --> C{"Critical Violations?"}
    C -->|Yes| D["Return Error"]
    C -->|No| E["Return Code + Report"]
```

#### 2. Configuration Management

Standards configuration is loaded from workspace settings:

```mermaid
graph TD
    A["Workspace Config"] --> B["Standards Section"]
    B --> C["Language-Specific Rules"]
    B --> D["Severity Mappings"]
    B --> E["Critical Rules List"]
```

#### 3. Reporting System

Violation reports are integrated with the broader reporting system:

```mermaid
graph TD
    A["Violation Report"] --> B["CLI Output"]
    A --> C["Log Files"]
    A --> D["Dashboard Display"]
    A --> E["Developer Notifications"]
```

## Data Models

### Standards Configuration Schema

```yaml
standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        parameters:
          pattern: "camelCase"
      - id: "ts-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        category: "complexity"
        severity: "error"
        parameters:
          max_complexity: "10"
  
  python:
    enabled: true
    rules:
      - id: "py-pep8"
        name: "PEP 8 Compliance"
        category: "style"
        severity: "warning"

severity_levels:
  error:
    blocks_generation: true
    color: "red"
  warning:
    blocks_generation: false
    color: "yellow"
  info:
    blocks_generation: false
    color: "blue"

critical_rules:
  - "security-*"
  - "compilation-error"
  - "type-error"
```

### Violation Report Schema

```json
{
  "report_id": "uuid",
  "generated_at": "2024-11-19T10:30:00Z",
  "code_file": "src/services/user.service.ts",
  "language": "typescript",
  "total_violations": 5,
  "violations_by_severity": {
    "error": 1,
    "warning": 3,
    "info": 1
  },
  "has_critical_violations": true,
  "violations": [
    {
      "rule_id": "ts-naming-convention",
      "rule_name": "Naming Convention",
      "severity": "warning",
      "line": 42,
      "column": 8,
      "message": "Variable name should use camelCase",
      "code_snippet": "const UserName = 'John';",
      "suggestion": {
        "description": "Rename to camelCase",
        "corrected_code": "const userName = 'John';",
        "is_deterministic": true
      }
    }
  ],
  "summary": {
    "files_affected": 1,
    "rules_violated": 3,
    "estimated_fix_time": "5 minutes"
  }
}
```

## Error Handling

### Configuration Errors

```rust
pub enum ConfigError {
    FileNotFound(String),
    InvalidFormat(String),
    MissingRequiredField(String),
    InvalidSeverityLevel(String),
    CircularDependency(String),
}
```

### Validation Errors

```rust
pub enum ValidationError {
    UnsupportedLanguage(String),
    ParsingFailed(String),
    ValidatorNotFound(String),
    InvalidCode(String),
}
```

### Recovery Strategies

1. **Configuration Errors**: Provide detailed error messages with file location and guidance
2. **Parsing Errors**: Fall back to basic syntax validation or skip validation
3. **Validator Failures**: Log error and continue with other validators
4. **Missing Standards**: Use default standards or skip validation for that language

## Testing Strategy

### Unit Tests

**Configuration Manager Tests**:

- Load valid configuration
- Reject invalid configuration
- Handle missing files
- Support configuration inheritance
- Validate severity mappings

**Validator Tests**:

- Detect naming convention violations
- Detect style violations
- Detect complexity violations
- Detect security violations
- Handle edge cases and malformed code

**Violation Aggregator Tests**:

- Aggregate violations from multiple validators
- Deduplicate violations
- Sort violations correctly
- Calculate statistics accurately

**Correction Suggester Tests**:

- Generate deterministic fixes
- Provide guidance for non-deterministic fixes
- Include relevant code snippets
- Prioritize suggestions

### Integration Tests

**End-to-End Validation**:

- Validate generated code with full configuration
- Verify violation reports are accurate
- Test blocking of critical violations
- Verify correction suggestions work

**Configuration Integration**:

- Load configuration from workspace
- Apply configuration to validation
- Update configuration and re-validate
- Handle configuration changes during validation

### Property-Based Tests

**Property 1: Validation Completeness**

- *For any* generated code and standards configuration, validation SHALL detect all violations that match the configured rules

**Property 2: Violation Accuracy**

- *For any* violation detected, the reported line and column numbers SHALL correspond to the actual violation location in the code

**Property 3: Correction Determinism**

- *For any* deterministic correction suggestion, applying the suggestion SHALL result in code that passes the violated rule

**Property 4: Configuration Validation**

- *For any* standards configuration, the system SHALL either accept it as valid or provide specific error messages for each invalid element

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Validation Completeness

For any generated code and standards configuration, the validation system SHALL detect all violations that match the configured rules and report them with accurate location information.

**Validates: Requirements F4-1-1.1, F4-1-2.1**

### Property 2: Violation Accuracy

For any violation detected, the reported file path, line number, and column number SHALL correspond to the exact location of the violation in the source code.

**Validates: Requirements F4-1-2.1, F4-1-2.2**

### Property 3: Violation Report Completeness

For any validation result, the generated report SHALL include all detected violations, categorized by severity and file, with violation count matching the actual violations found.

**Validates: Requirements F4-1-1.2, F4-1-2.3**

### Property 4: Violation Metadata Inclusion

For any violation reported, the system SHALL include the violated standard rule name, rule identifier, and description of the violation.

**Validates: Requirements F4-1-2.2**

### Property 5: Deterministic Correction Availability

For any violation with a deterministic fix, the system SHALL provide an automated correction suggestion including the corrected code snippet, transformation applied, and rationale.

**Validates: Requirements F4-1-3.1, F4-1-3.2**

### Property 6: Non-Deterministic Guidance Provision

For any violation lacking a deterministic fix, the system SHALL provide guidance on manual resolution with examples or references to the standard rule.

**Validates: Requirements F4-1-3.3**

### Property 7: Critical Violation Blocking

For any code with critical violations, the system SHALL prevent generation from completing and return a non-zero exit status, regardless of non-critical violations present.

**Validates: Requirements F4-1-4.1, F4-1-4.2**

### Property 8: Critical Violation Error Messaging

For any generation blocked due to critical violations, the system SHALL provide a clear error message indicating which violations must be resolved before generation can proceed.

**Validates: Requirements F4-1-4.2**

### Property 9: Critical Violation Resolution Round-Trip

For any code with critical violations, once all critical violations are fixed, the system SHALL allow generation to proceed on the next attempt without requiring configuration changes.

**Validates: Requirements F4-1-4.3**

### Property 10: Standards Configuration Application Consistency

For any standards configuration update, all subsequent code generation operations SHALL apply the new standards consistently without requiring system restart.

**Validates: Requirements F4-1-1.3**

### Property 11: Configuration Format Support

For any standards configuration in JSON or YAML format, the system SHALL successfully load and apply the configuration to validation operations.

**Validates: Requirements F4-1-5.1**

### Property 12: Configuration Validation Completeness

For any standards configuration, the system SHALL validate that all referenced standards are available, properly formatted, and compatible with the target language.

**Validates: Requirements F4-1-5.2**

### Property 13: Configuration Error Reporting

For any invalid standards configuration, the system SHALL report configuration errors with specific guidance for correction and references to the configuration schema.

**Validates: Requirements F4-1-5.3**

## Security Considerations

### Configuration Security

- Validate all configuration files before loading
- Prevent path traversal in file references
- Sanitize configuration values
- Audit configuration changes

### Code Analysis Security

- Avoid executing code during validation
- Use safe parsing and AST analysis
- Limit resource consumption (timeouts, memory)
- Prevent information disclosure in error messages

### Report Security

- Sanitize code snippets in reports
- Avoid exposing sensitive information
- Implement access controls for reports
- Audit report generation and access

## Performance Considerations

### Optimization Strategies

1. **Caching**: Cache parsed configurations and validator instances
2. **Parallel Validation**: Run independent validators in parallel
3. **Incremental Validation**: Only validate changed files when possible
4. **Lazy Loading**: Load validators on-demand by language
5. **Early Exit**: Stop validation on first critical violation if configured

### Performance Targets

- Single file validation: < 500ms
- Configuration loading: < 100ms
- Report generation: < 200ms
- Memory usage: < 50MB for typical workspace

## Extensibility

### Adding New Standards

1. Define new `StandardRule` in configuration
2. Implement corresponding validator
3. Register validator with validation engine
4. Add tests for new rule

### Adding New Languages

1. Create language-specific validator module
2. Implement `CodeValidator` trait
3. Register with validator factory
4. Add language to configuration schema

### Custom Validators

Support for custom validators via plugin interface:

```rust
pub trait CustomValidator: CodeValidator {
    fn plugin_name(&self) -> &str;
    fn plugin_version(&self) -> &str;
}
```

---

**Last Updated**: November 19, 2025
