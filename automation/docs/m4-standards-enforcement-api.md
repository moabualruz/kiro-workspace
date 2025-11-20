# M4: Standards Enforcement — API Documentation

## Overview

The Standards Enforcement API provides a comprehensive interface for managing, validating, and enforcing coding standards across all code generation operations. This document describes all public interfaces and their usage.

## Table of Contents

1. [Core Interfaces](#core-interfaces)
2. [StandardsRegistry API](#standardsregistry-api)
3. [StandardsValidator API](#standardsvalidator-api)
4. [StandardsEnforcer API](#standardsenforcer-api)
5. [StandardsAuditor API](#standardsauditor-api)
6. [Data Models](#data-models)
7. [Error Handling](#error-handling)
8. [Configuration](#configuration)
9. [Usage Examples](#usage-examples)

---

## Core Interfaces

### StandardsEngine

The main entry point for all standards enforcement operations.

```rust
pub struct StandardsEngine {
    registry: Arc<dyn StandardsRegistry>,
    validator: Arc<dyn StandardsValidator>,
    enforcer: Arc<dyn StandardsEnforcer>,
    auditor: Arc<dyn StandardsAuditor>,
}

impl StandardsEngine {
    /// Create a new standards engine
    pub fn new(
        registry: Arc<dyn StandardsRegistry>,
        validator: Arc<dyn StandardsValidator>,
        enforcer: Arc<dyn StandardsEnforcer>,
        auditor: Arc<dyn StandardsAuditor>,
    ) -> Self

    /// Validate and enforce standards on generated code
    pub async fn enforce_standards(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> Result<EnforcementResult>

    /// Get all active standards
    pub fn get_standards(&self) -> Vec<&Standard>

    /// Get a specific standard by ID
    pub fn get_standard(&self, id: &str) -> Option<&Standard>

    /// Enable a standard
    pub async fn enable_standard(&mut self, id: &str) -> Result<()>

    /// Disable a standard
    pub async fn disable_standard(&mut self, id: &str) -> Result<()>

    /// Reload standards from configuration
    pub async fn reload_standards(&mut self) -> Result<()>
}
```

**Responsibility**: Orchestrates standards registry, validation, enforcement, and audit logging.

**Key Methods**:

- `enforce_standards()` - Validate code and apply enforcement policy
- `get_standards()` - Retrieve all active standards
- `enable_standard()` - Enable a specific standard
- `disable_standard()` - Disable a specific standard
- `reload_standards()` - Reload standards from configuration

---

## StandardsRegistry API

### StandardsRegistry Trait

Manages standards lifecycle and configuration.

```rust
pub trait StandardsRegistry: Send + Sync {
    /// Load standards from configuration file
    async fn load_standards(&mut self, config_path: &Path) -> Result<()>

    /// Reload standards from current configuration
    async fn reload_standards(&mut self) -> Result<()>

    /// Get a standard by ID
    fn get_standard(&self, id: &str) -> Option<&Standard>

    /// Get all standards
    fn get_all_standards(&self) -> Vec<&Standard>

    /// Get standards for a specific language
    fn get_standards_for_language(&self, language: &str) -> Vec<&Standard>

    /// Check if a standard is enabled
    fn is_enabled(&self, standard_id: &str) -> bool

    /// Enable a standard
    fn enable_standard(&mut self, standard_id: &str) -> Result<()>

    /// Disable a standard
    fn disable_standard(&mut self, standard_id: &str) -> Result<()>

    /// Get standard version
    fn get_version(&self, standard_id: &str) -> Option<&str>

    /// Validate standard configuration
    fn validate_standard(&self, standard: &Standard) -> Result<()>
}
```

**Responsibility**: Manages standards lifecycle, loading, and configuration.

### InMemoryRegistry Implementation

```rust
pub struct InMemoryRegistry {
    standards: HashMap<String, Standard>,
    enabled: HashSet<String>,
    config_path: Option<PathBuf>,
}

impl InMemoryRegistry {
    /// Create a new in-memory registry
    pub fn new() -> Self

    /// Create from configuration file
    pub async fn from_config(config_path: &Path) -> Result<Self>

    /// Watch for configuration changes
    pub async fn watch_for_changes(&self) -> Result<()>
}
```

### Usage Example: Registry Operations

```rust
use automation::standards::prelude::*;

// Create registry
let mut registry = InMemoryRegistry::from_config(
    Path::new(".kiro/standards.yaml")
).await?;

// Get all standards
let standards = registry.get_all_standards();
println!("Loaded {} standards", standards.len());

// Get standards for specific language
let ts_standards = registry.get_standards_for_language("typescript");
println!("TypeScript standards: {}", ts_standards.len());

// Enable/disable standards
registry.enable_standard("naming-conventions")?;
registry.disable_standard("documentation")?;

// Check if standard is enabled
if registry.is_enabled("naming-conventions") {
    println!("Naming conventions standard is active");
}

// Reload standards
registry.reload_standards().await?;
```

---

## StandardsValidator API

### StandardsValidator Trait

Validates code against standards.

```rust
pub trait StandardsValidator: Send + Sync {
    /// Validate code against all active standards
    async fn validate_code(
        &self,
        code: &str,
        language: &str,
    ) -> Result<ValidationResult>

    /// Validate code against a specific standard
    async fn validate_against_standard(
        &self,
        code: &str,
        standard: &Standard,
    ) -> Result<Vec<StandardViolation>>

    /// Validate code against a specific rule
    async fn validate_rule(
        &self,
        code: &str,
        rule: &Rule,
    ) -> Result<Vec<StandardViolation>>

    /// Get validation statistics
    fn get_statistics(&self) -> ValidationStatistics
}
```

**Responsibility**: Analyzes code and identifies violations against standards.

### ValidationResult Data Model

```rust
pub struct ValidationResult {
    pub violations: Vec<StandardViolation>,
    pub has_critical: bool,
    pub has_warnings: bool,
    pub total_violations: usize,
    pub validation_time_ms: u64,
}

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

### Usage Example: Code Validation

```rust
use automation::standards::prelude::*;

// Create validator
let validator = StandardsValidator::new(registry);

// Validate code
let result = validator.validate_code(
    r#"
    pub fn createUser(name: String) {
        // Function implementation
    }
    "#,
    "rust"
).await?;

// Check for violations
if result.has_critical {
    println!("Critical violations found!");
    for violation in &result.violations {
        if violation.severity == ViolationSeverity::Critical {
            println!("  - {}: {}", violation.standard_name, violation.message);
            if let Some(suggestion) = &violation.remediation_suggestion {
                println!("    Suggestion: {}", suggestion);
            }
        }
    }
}

// Get statistics
println!("Total violations: {}", result.total_violations);
println!("Validation time: {}ms", result.validation_time_ms);
```

---

## StandardsEnforcer API

### StandardsEnforcer Trait

Applies enforcement policies to violations.

```rust
pub trait StandardsEnforcer: Send + Sync {
    /// Enforce standards on validation result
    async fn enforce(
        &self,
        validation_result: &ValidationResult,
    ) -> Result<EnforcementResult>

    /// Determine if generation should be blocked
    fn should_block(&self, violations: &[StandardViolation]) -> bool

    /// Generate error message for violations
    fn generate_error_message(&self, violations: &[StandardViolation]) -> String

    /// Generate remediation suggestions
    fn generate_remediation_suggestions(
        &self,
        violations: &[StandardViolation],
    ) -> Vec<String>

    /// Apply auto-fix if enabled
    async fn apply_auto_fix(
        &self,
        code: &str,
        violations: &[StandardViolation],
    ) -> Result<Option<String>>
}
```

**Responsibility**: Applies enforcement policies and makes block/warn decisions.

### EnforcementResult Data Model

```rust
pub struct EnforcementResult {
    pub allowed: bool,
    pub action: EnforcementAction,
    pub message: String,
    pub suggestions: Vec<String>,
    pub violations: Vec<StandardViolation>,
}

pub enum EnforcementAction {
    Blocked,      // Generation blocked
    Warned,       // Generation allowed with warning
    Reported,     // Violations reported only
    AutoFixed,    // Violations automatically fixed
}
```

### Usage Example: Enforcement

```rust
use automation::standards::prelude::*;

// Create enforcer
let enforcer = StandardsEnforcer::new(config);

// Enforce standards
let enforcement_result = enforcer.enforce(&validation_result).await?;

if enforcement_result.allowed {
    println!("Generation allowed");
    if !enforcement_result.suggestions.is_empty() {
        println!("Suggestions:");
        for suggestion in &enforcement_result.suggestions {
            println!("  - {}", suggestion);
        }
    }
} else {
    println!("Generation blocked!");
    println!("Reason: {}", enforcement_result.message);
    for suggestion in &enforcement_result.suggestions {
        println!("  - {}", suggestion);
    }
}

// Check enforcement action
match enforcement_result.action {
    EnforcementAction::Blocked => println!("Generation blocked"),
    EnforcementAction::Warned => println!("Generation allowed with warnings"),
    EnforcementAction::Reported => println!("Violations reported"),
    EnforcementAction::AutoFixed => println!("Violations auto-fixed"),
}
```

---

## StandardsAuditor API

### StandardsAuditor Trait

Logs and tracks enforcement actions.

```rust
pub trait StandardsAuditor: Send + Sync {
    /// Log an enforcement action
    async fn log_enforcement(&self, entry: AuditLogEntry) -> Result<()>

    /// Query audit logs by standard
    async fn query_by_standard(
        &self,
        standard_id: &str,
        range: DateRange,
    ) -> Result<Vec<AuditLogEntry>>

    /// Query audit logs by severity
    async fn query_by_severity(
        &self,
        severity: ViolationSeverity,
        range: DateRange,
    ) -> Result<Vec<AuditLogEntry>>

    /// Query audit logs by project
    async fn query_by_project(
        &self,
        project_id: &str,
        range: DateRange,
    ) -> Result<Vec<AuditLogEntry>>

    /// Get compliance metrics
    async fn get_compliance_metrics(
        &self,
        range: DateRange,
    ) -> Result<ComplianceMetrics>

    /// Export audit logs
    async fn export_logs(
        &self,
        format: ExportFormat,
        output_path: &Path,
    ) -> Result<()>
}
```

**Responsibility**: Maintains audit trail of all enforcement actions.

### AuditLogEntry Data Model

```rust
pub struct AuditLogEntry {
    pub id: String,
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

pub struct ComplianceMetrics {
    pub total_enforcements: usize,
    pub blocked_count: usize,
    pub warned_count: usize,
    pub compliance_percentage: f64,
    pub violations_by_standard: HashMap<String, usize>,
    pub violations_by_severity: HashMap<ViolationSeverity, usize>,
}
```

### Usage Example: Audit Logging

```rust
use automation::standards::prelude::*;

// Create auditor
let auditor = StandardsAuditor::new(config);

// Log enforcement action
let entry = AuditLogEntry {
    id: uuid::Uuid::new_v4().to_string(),
    timestamp: Utc::now(),
    event_type: AuditEventType::StandardsEnforced,
    standard_id: "naming-conventions".to_string(),
    standard_name: "Naming Conventions".to_string(),
    violation_count: 2,
    critical_count: 1,
    warning_count: 1,
    enforcement_action: EnforcementAction::Blocked,
    user_id: Some("user-123".to_string()),
    workspace_id: "workspace-1".to_string(),
    project_id: Some("project-1".to_string()),
    generated_file: "src/services/user.service.ts".to_string(),
    violations: vec![/* violations */],
    correlation_id: "corr-123".to_string(),
};

auditor.log_enforcement(entry).await?;

// Query audit logs
let logs = auditor.query_by_standard(
    "naming-conventions",
    DateRange::last_7_days()
).await?;

println!("Found {} audit entries", logs.len());

// Get compliance metrics
let metrics = auditor.get_compliance_metrics(
    DateRange::last_30_days()
).await?;

println!("Compliance: {:.1}%", metrics.compliance_percentage);
println!("Blocked: {}", metrics.blocked_count);
println!("Warned: {}", metrics.warned_count);

// Export audit logs
auditor.export_logs(
    ExportFormat::Json,
    Path::new("audit-logs.json")
).await?;
```

---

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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct Rule {
    pub id: String,
    pub pattern: String,
    pub applies_to: Vec<String>,  // Code element types
    pub message: String,
    pub remediation_suggestion: Option<String>,
    pub rule_type: RuleType,
}

pub enum RuleType {
    Pattern,        // Regex pattern matching
    LineLength,     // Line length validation
    Indentation,    // Indentation validation
    Documentation,  // Documentation requirement
    Architecture,   // Architecture pattern
}
```

### Configuration

```rust
pub struct StandardsConfig {
    pub enforcement: EnforcementPolicy,
    pub standards: Vec<Standard>,
}

pub struct EnforcementPolicy {
    pub critical_violations: EnforcementLevel,
    pub warnings: EnforcementLevel,
    pub info_messages: EnforcementLevel,
    pub auto_fix_enabled: bool,
    pub auto_fix_standards: Vec<String>,
}

pub enum EnforcementLevel {
    Block,    // Block generation
    Warn,     // Log warning but allow
    Report,   // Report only
}
```

---

## Error Handling

### StandardsError

All standards operations return `StandardsResult<T>` which is `Result<T, StandardsError>`.

```rust
pub enum StandardsError {
    ConfigurationError(String),
    ValidationError(String),
    EnforcementError(String),
    AuditError(String),
    IOError(String),
    PatternError(String),
    NotFound(String),
    InvalidState(String),
}

impl Display for StandardsError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            StandardsError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
            StandardsError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            StandardsError::EnforcementError(msg) => write!(f, "Enforcement error: {}", msg),
            StandardsError::AuditError(msg) => write!(f, "Audit error: {}", msg),
            StandardsError::IOError(msg) => write!(f, "IO error: {}", msg),
            StandardsError::PatternError(msg) => write!(f, "Pattern error: {}", msg),
            StandardsError::NotFound(msg) => write!(f, "Not found: {}", msg),
            StandardsError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
        }
    }
}
```

### Error Handling Example

```rust
match engine.enforce_standards(code, "typescript", "src/main.ts").await {
    Ok(result) => {
        if result.allowed {
            println!("Code generation allowed");
        } else {
            println!("Code generation blocked: {}", result.message);
        }
    }
    Err(StandardsError::ConfigurationError(msg)) => {
        eprintln!("Configuration error: {}", msg);
    }
    Err(StandardsError::ValidationError(msg)) => {
        eprintln!("Validation error: {}", msg);
    }
    Err(e) => {
        eprintln!("Unexpected error: {}", e);
    }
}
```

---

## Configuration

### StandardsEngineConfig

```rust
pub struct StandardsEngineConfig {
    /// Path to standards configuration file
    pub config_path: PathBuf,

    /// Enable hot-reload of standards
    pub enable_hot_reload: bool,

    /// Hot-reload check interval
    pub hot_reload_interval: Duration,

    /// Enable audit logging
    pub enable_audit_logging: bool,

    /// Audit log storage path
    pub audit_log_path: PathBuf,

    /// Audit log retention days
    pub audit_retention_days: u32,

    /// Enable caching of validation results
    pub enable_caching: bool,

    /// Cache size (number of entries)
    pub cache_size: usize,
}

impl Default for StandardsEngineConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from(".kiro/standards.yaml"),
            enable_hot_reload: true,
            hot_reload_interval: Duration::from_secs(5),
            enable_audit_logging: true,
            audit_log_path: PathBuf::from(".kiro/audit-logs"),
            audit_retention_days: 90,
            enable_caching: true,
            cache_size: 1000,
        }
    }
}
```

### Configuration Example

```rust
let config = StandardsEngineConfig {
    config_path: PathBuf::from(".kiro/standards.yaml"),
    enable_hot_reload: true,
    hot_reload_interval: Duration::from_secs(5),
    enable_audit_logging: true,
    audit_log_path: PathBuf::from(".kiro/audit-logs"),
    audit_retention_days: 90,
    enable_caching: true,
    cache_size: 1000,
};

let engine = StandardsEngine::new(config).await?;
```

---

## Usage Examples

### Complete End-to-End Example

```rust
use automation::standards::prelude::*;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Create standards engine
    let config = StandardsEngineConfig::default();
    let mut engine = StandardsEngine::new(config).await?;

    // 2. Load standards
    engine.reload_standards().await?;

    // 3. Get active standards
    let standards = engine.get_standards();
    println!("Loaded {} standards", standards.len());

    // 4. Validate code
    let code = r#"
    pub fn createUser(name: String) {
        println!("Creating user: {}", name);
    }
    "#;

    let result = engine.enforce_standards(code, "rust", "src/main.rs").await?;

    // 5. Check enforcement result
    if result.allowed {
        println!("✓ Code generation allowed");
    } else {
        println!("✗ Code generation blocked");
        println!("Reason: {}", result.message);
        for suggestion in &result.suggestions {
            println!("  → {}", suggestion);
        }
    }

    // 6. Query audit logs
    let logs = engine.get_audit_logs(
        DateRange::last_7_days()
    ).await?;
    println!("Audit entries: {}", logs.len());

    // 7. Get compliance metrics
    let metrics = engine.get_compliance_metrics(
        DateRange::last_30_days()
    ).await?;
    println!("Compliance: {:.1}%", metrics.compliance_percentage);

    Ok(())
}
```

### Integration with Code Generation

```rust
use automation::standards::prelude::*;
use automation::generation::CodeGenerator;

async fn generate_with_standards(
    generator: &CodeGenerator,
    engine: &StandardsEngine,
    template: &str,
    context: &Context,
) -> Result<String> {
    // 1. Generate code
    let code = generator.generate(template, context).await?;

    // 2. Enforce standards
    let result = engine.enforce_standards(
        &code,
        &context.language,
        &context.output_file
    ).await?;

    // 3. Check if generation is allowed
    if !result.allowed {
        return Err(StandardsError::EnforcementError(
            result.message
        ).into());
    }

    // 4. Return generated code
    Ok(code)
}
```

### CLI Integration

```rust
use automation::standards::prelude::*;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all standards
    List,

    /// Enable a standard
    Enable { id: String },

    /// Disable a standard
    Disable { id: String },

    /// Validate code against standards
    Validate { file: String },

    /// Get compliance metrics
    Metrics { days: Option<u32> },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut engine = StandardsEngine::new(StandardsEngineConfig::default()).await?;

    match cli.command {
        Commands::List => {
            for standard in engine.get_standards() {
                println!("{}: {} ({})", 
                    standard.id, 
                    standard.name,
                    if standard.enabled { "enabled" } else { "disabled" }
                );
            }
        }
        Commands::Enable { id } => {
            engine.enable_standard(&id).await?;
            println!("Standard '{}' enabled", id);
        }
        Commands::Disable { id } => {
            engine.disable_standard(&id).await?;
            println!("Standard '{}' disabled", id);
        }
        Commands::Validate { file } => {
            let code = std::fs::read_to_string(&file)?;
            let result = engine.enforce_standards(&code, "typescript", &file).await?;
            println!("Violations: {}", result.violations.len());
        }
        Commands::Metrics { days } => {
            let range = DateRange::last_n_days(days.unwrap_or(30));
            let metrics = engine.get_compliance_metrics(range).await?;
            println!("Compliance: {:.1}%", metrics.compliance_percentage);
        }
    }

    Ok(())
}
```

---

## Summary

The Standards Enforcement API provides:

- **StandardsRegistry**: Manage standards lifecycle and configuration
- **StandardsValidator**: Validate code against standards
- **StandardsEnforcer**: Apply enforcement policies
- **StandardsAuditor**: Log and track enforcement actions
- **StandardsEngine**: Orchestrate all operations

All operations are async, error-aware, and designed for production use with comprehensive audit logging and compliance tracking.
