# M4-1: Standards Validation — API Reference

## Overview

This document provides complete API reference for the Standards Validation system. Use this reference to integrate standards validation into your code, implement custom validators, and query validation results programmatically.

## Table of Contents

1. [Core Interfaces](#core-interfaces)
2. [Configuration Manager API](#configuration-manager-api)
3. [Validator Engine API](#validator-engine-api)
4. [Violation Aggregator API](#violation-aggregator-api)
5. [Correction Suggester API](#correction-suggester-api)
6. [Report Generator API](#report-generator-api)
7. [Data Models](#data-models)
8. [Error Handling](#error-handling)
9. [Integration Patterns](#integration-patterns)
10. [Usage Examples](#usage-examples)

---

## Core Interfaces

### StandardsValidationService

Primary interface for standards validation operations.

```rust
pub trait StandardsValidationService {
    /// Validate code against configured standards
    async fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> Result<ViolationReport>;
    
    /// Validate code with custom configuration
    async fn validate_with_config(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        config: &StandardsConfig,
    ) -> Result<ViolationReport>;
    
    /// Get standards configuration for workspace
    async fn get_standards_config(&self, workspace_id: &str) -> Result<StandardsConfig>;
    
    /// Update standards configuration
    async fn update_standards_config(
        &self,
        workspace_id: &str,
        config: StandardsConfig,
    ) -> Result<()>;
    
    /// Validate configuration file
    async fn validate_config(&self, config: &StandardsConfig) -> Result<ConfigValidationResult>;
}
```

### CodeValidator

Trait for implementing language-specific validators.

```rust
pub trait CodeValidator: Send + Sync {
    /// Validate code against a specific rule
    fn validate(&self, code: &str, rule: &StandardRule) -> Result<Vec<Violation>>;
    
    /// Check if validator supports language
    fn supports_language(&self, language: &str) -> bool;
    
    /// Get validator name
    fn name(&self) -> &str;
    
    /// Get validator version
    fn version(&self) -> &str;
}
```

---

## Configuration Manager API

### Load Configuration

```rust
pub struct ConfigurationManager;

impl ConfigurationManager {
    /// Load configuration from file
    pub async fn load_from_file(path: &str) -> Result<StandardsConfig> {
        // Load and parse configuration file
    }
    
    /// Load configuration from YAML string
    pub fn load_from_yaml(yaml: &str) -> Result<StandardsConfig> {
        // Parse YAML configuration
    }
    
    /// Load configuration from JSON string
    pub fn load_from_json(json: &str) -> Result<StandardsConfig> {
        // Parse JSON configuration
    }
    
    /// Validate configuration
    pub fn validate(config: &StandardsConfig) -> Result<ConfigValidationResult> {
        // Validate configuration syntax and references
    }
    
    /// Get standards for language
    pub fn get_language_standards(
        config: &StandardsConfig,
        language: &str,
    ) -> Result<LanguageStandards> {
        // Get standards for specific language
    }
    
    /// Get rule by ID
    pub fn get_rule(config: &StandardsConfig, rule_id: &str) -> Result<StandardRule> {
        // Get specific rule from configuration
    }
}
```

### Usage Example

```rust
// Load configuration from file
let config = ConfigurationManager::load_from_file(".kiro/standards.yaml").await?;

// Validate configuration
let validation_result = ConfigurationManager::validate(&config)?;
if !validation_result.is_valid {
    eprintln!("Configuration errors: {:?}", validation_result.errors);
}

// Get standards for TypeScript
let ts_standards = ConfigurationManager::get_language_standards(&config, "typescript")?;

// Get specific rule
let rule = ConfigurationManager::get_rule(&config, "ts-naming-convention")?;
```

---

## Validator Engine API

### Validate Code

```rust
pub struct ValidatorEngine;

impl ValidatorEngine {
    /// Create new validator engine
    pub fn new(config: StandardsConfig) -> Result<Self> {
        // Initialize validator engine with configuration
    }
    
    /// Validate code
    pub async fn validate(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        // Validate code against all configured rules
    }
    
    /// Validate with specific rules
    pub async fn validate_with_rules(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        rule_ids: &[&str],
    ) -> Result<Vec<Violation>> {
        // Validate code against specific rules
    }
    
    /// Register custom validator
    pub fn register_validator(&mut self, validator: Box<dyn CodeValidator>) {
        // Register custom validator implementation
    }
    
    /// Get registered validators
    pub fn get_validators(&self, language: &str) -> Vec<&dyn CodeValidator> {
        // Get validators for language
    }
}
```

### Usage Example

```rust
// Create validator engine
let engine = ValidatorEngine::new(config)?;

// Validate code
let violations = engine.validate(
    "const UserName = 'John';",
    "typescript",
    "src/main.ts"
).await?;

// Validate with specific rules
let violations = engine.validate_with_rules(
    code,
    "typescript",
    "src/main.ts",
    &["ts-naming-convention", "ts-line-length"]
).await?;

// Register custom validator
let custom_validator = Box::new(MyCustomValidator);
engine.register_validator(custom_validator);
```

---

## Violation Aggregator API

### Aggregate Violations

```rust
pub struct ViolationAggregator;

impl ViolationAggregator {
    /// Aggregate violations from multiple validators
    pub fn aggregate(violations: Vec<Violation>) -> ViolationReport {
        // Aggregate and organize violations
    }
    
    /// Deduplicate violations
    pub fn deduplicate(violations: &mut Vec<Violation>) {
        // Remove duplicate violations
    }
    
    /// Sort violations
    pub fn sort(violations: &mut Vec<Violation>) {
        // Sort by severity and location
    }
    
    /// Group violations by file
    pub fn group_by_file(violations: &[Violation]) -> HashMap<String, Vec<Violation>> {
        // Group violations by file path
    }
    
    /// Group violations by rule
    pub fn group_by_rule(violations: &[Violation]) -> HashMap<String, Vec<Violation>> {
        // Group violations by rule ID
    }
    
    /// Calculate statistics
    pub fn calculate_stats(violations: &[Violation]) -> ViolationStats {
        // Calculate violation statistics
    }
}
```

### Usage Example

```rust
// Aggregate violations
let report = ViolationAggregator::aggregate(violations);

// Group by file
let by_file = ViolationAggregator::group_by_file(&violations);
for (file, file_violations) in by_file {
    println!("File: {}", file);
    for violation in file_violations {
        println!("  - {}: {}", violation.rule_id, violation.message);
    }
}

// Calculate statistics
let stats = ViolationAggregator::calculate_stats(&violations);
println!("Total violations: {}", stats.total);
println!("Errors: {}", stats.errors);
println!("Warnings: {}", stats.warnings);
```

---

## Correction Suggester API

### Generate Suggestions

```rust
pub struct CorrectionSuggester;

impl CorrectionSuggester {
    /// Generate correction suggestion for violation
    pub fn suggest(violation: &Violation) -> Option<CorrectionSuggestion> {
        // Generate correction suggestion
    }
    
    /// Generate deterministic fix
    pub fn suggest_fix(violation: &Violation) -> Option<String> {
        // Generate automatic fix if possible
    }
    
    /// Generate guidance for manual fix
    pub fn suggest_guidance(violation: &Violation) -> Option<String> {
        // Generate guidance for manual fix
    }
    
    /// Apply correction to code
    pub fn apply_correction(
        code: &str,
        violation: &Violation,
        suggestion: &CorrectionSuggestion,
    ) -> Result<String> {
        // Apply correction to code
    }
    
    /// Validate correction
    pub fn validate_correction(
        original_code: &str,
        corrected_code: &str,
        violation: &Violation,
    ) -> Result<bool> {
        // Validate that correction fixes violation
    }
}
```

### Usage Example

```rust
// Generate suggestion
if let Some(suggestion) = CorrectionSuggester::suggest(&violation) {
    println!("Suggestion: {}", suggestion.description);
    if let Some(corrected) = &suggestion.corrected_code {
        println!("Corrected code: {}", corrected);
    }
}

// Apply correction
let corrected_code = CorrectionSuggester::apply_correction(
    code,
    &violation,
    &suggestion
)?;

// Validate correction
let is_valid = CorrectionSuggester::validate_correction(
    code,
    &corrected_code,
    &violation
)?;
```

---

## Report Generator API

### Generate Reports

```rust
pub struct ReportGenerator;

impl ReportGenerator {
    /// Generate text report
    pub fn generate_text(report: &ViolationReport) -> String {
        // Generate human-readable text report
    }
    
    /// Generate JSON report
    pub fn generate_json(report: &ViolationReport) -> Result<String> {
        // Generate JSON report
    }
    
    /// Generate HTML report
    pub fn generate_html(report: &ViolationReport) -> Result<String> {
        // Generate HTML report
    }
    
    /// Generate Markdown report
    pub fn generate_markdown(report: &ViolationReport) -> String {
        // Generate Markdown report
    }
    
    /// Save report to file
    pub async fn save_report(
        report: &ViolationReport,
        format: ReportFormat,
        path: &str,
    ) -> Result<()> {
        // Save report to file
    }
}
```

### Usage Example

```rust
// Generate text report
let text_report = ReportGenerator::generate_text(&report);
println!("{}", text_report);

// Generate JSON report
let json_report = ReportGenerator::generate_json(&report)?;
println!("{}", json_report);

// Save HTML report
ReportGenerator::save_report(&report, ReportFormat::Html, "report.html").await?;

// Generate Markdown report
let md_report = ReportGenerator::generate_markdown(&report);
println!("{}", md_report);
```

---

## Data Models

### StandardsConfig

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

### Violation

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

### ViolationReport

```rust
pub struct ViolationReport {
    pub report_id: String,
    pub generated_at: DateTime<Utc>,
    pub file_path: String,
    pub language: String,
    pub total_violations: usize,
    pub violations_by_severity: HashMap<SeverityLevel, usize>,
    pub violations_by_file: HashMap<String, Vec<Violation>>,
    pub violations_by_rule: HashMap<String, Vec<Violation>>,
    pub has_critical_violations: bool,
    pub violations: Vec<Violation>,
}
```

---

## Error Handling

### Error Types

```rust
pub enum StandardsValidationError {
    ConfigurationError(String),
    ValidationError(String),
    ParsingError(String),
    SuggestionError(String),
    ReportError(String),
    IoError(String),
}

pub enum ConfigError {
    FileNotFound(String),
    InvalidFormat(String),
    MissingRequiredField(String),
    InvalidSeverityLevel(String),
    CircularDependency(String),
}

pub enum ValidationError {
    UnsupportedLanguage(String),
    ParsingFailed(String),
    ValidatorNotFound(String),
    InvalidCode(String),
    TimeoutError,
}
```

### Error Handling Example

```rust
match validate_code(code, "typescript", "src/main.ts").await {
    Ok(report) => {
        println!("Validation complete: {} violations", report.total_violations);
    }
    Err(StandardsValidationError::ConfigurationError(msg)) => {
        eprintln!("Configuration error: {}", msg);
    }
    Err(StandardsValidationError::ValidationError(msg)) => {
        eprintln!("Validation error: {}", msg);
    }
    Err(e) => {
        eprintln!("Error: {:?}", e);
    }
}
```

---

## Integration Patterns

### Integrate with Code Generation

```rust
// After generating code
let generated_code = generate_code(template, context)?;

// Validate generated code
let report = validation_service.validate_code(
    &generated_code,
    "typescript",
    "src/generated/api.ts"
).await?;

// Check for critical violations
if report.has_critical_violations {
    return Err("Critical violations found".into());
}

// Return code with report
Ok((generated_code, report))
```

### Integrate with CI/CD

```rust
// In CI/CD pipeline
let violations = validate_code(code, language, file_path).await?;

// Check exit code
if violations.iter().any(|v| v.severity == SeverityLevel::Error) {
    std::process::exit(2);  // Exit with error code
} else if !violations.is_empty() {
    std::process::exit(1);  // Exit with warning code
} else {
    std::process::exit(0);  // Exit with success
}
```

### Integrate with IDE

```rust
// In IDE extension
let violations = validate_code(code, language, file_path).await?;

// Show violations in editor
for violation in violations {
    show_diagnostic(
        violation.file_path,
        violation.line_number,
        violation.column_number,
        violation.message,
        violation.severity
    );
}
```

---

## Usage Examples

### Basic Validation

```rust
use standards_validation::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = ConfigurationManager::load_from_file(".kiro/standards.yaml").await?;
    
    // Create validation service
    let service = StandardsValidationService::new(config)?;
    
    // Validate code
    let report = service.validate_code(
        "const UserName = 'John';",
        "typescript",
        "src/main.ts"
    ).await?;
    
    // Print results
    println!("Total violations: {}", report.total_violations);
    for violation in &report.violations {
        println!("  - {}: {}", violation.rule_id, violation.message);
    }
    
    Ok(())
}
```

### Custom Validator

```rust
use standards_validation::*;

struct MyCustomValidator;

impl CodeValidator for MyCustomValidator {
    fn validate(&self, code: &str, rule: &StandardRule) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();
        
        // Custom validation logic
        if code.contains("TODO") {
            violations.push(Violation {
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                severity: rule.severity.clone(),
                file_path: "unknown".to_string(),
                line_number: 1,
                column_number: 1,
                message: "TODO comment found".to_string(),
                code_snippet: "TODO".to_string(),
                suggestion: None,
            });
        }
        
        Ok(violations)
    }
    
    fn supports_language(&self, language: &str) -> bool {
        language == "typescript"
    }
    
    fn name(&self) -> &str {
        "MyCustomValidator"
    }
    
    fn version(&self) -> &str {
        "1.0.0"
    }
}
```

### Generate Report

```rust
use standards_validation::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Validate code
    let report = validate_code(code, "typescript", "src/main.ts").await?;
    
    // Generate HTML report
    let html = ReportGenerator::generate_html(&report)?;
    
    // Save to file
    std::fs::write("report.html", html)?;
    
    Ok(())
}
```

---

## See Also

- [Configuration Examples](m4-standards-validation-configuration-examples.md)
- [CLI Commands](m4-standards-validation-cli-commands.md)
- [Best Practices](m4-standards-validation-best-practices.md)
- [Troubleshooting](m4-standards-validation-troubleshooting.md)

---

**Last Updated**: November 20, 2024
