//! Validation Engine Implementation
//!
//! Implements the multi-layer validation engine that orchestrates
//! syntax, schema, governance, compliance, security, and quality validations.

use super::validation::*;
use std::collections::HashMap;
use std::time::Instant;

/// Trait for implementing custom validators
pub trait Validator: Send + Sync {
    /// Validate input and return validation result
    fn validate(&self, input: &str, context: &ValidationContext) -> ValidationResult;

    /// Get validator name
    fn name(&self) -> &str;

    /// Get validator category
    fn category(&self) -> ValidationCategory;
}

/// Project name - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectName(String);

impl ProjectName {
    /// Create a new project name
    pub fn new(name: impl Into<String>) -> Self {
        ProjectName(name.into())
    }

    /// Get the project name as a string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProjectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// File path - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FilePath(String);

impl FilePath {
    /// Create a new file path
    pub fn new(path: impl Into<String>) -> Self {
        FilePath(path.into())
    }

    /// Get the file path as a string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FilePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Language identifier - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Language(String);

impl Language {
    /// Create a new language identifier
    pub fn new(lang: impl Into<String>) -> Self {
        Language(lang.into())
    }

    /// Get the language as a string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Context for validation operations
#[derive(Debug, Clone)]
pub struct ValidationContext {
    /// Project name
    pub project_name: ProjectName,
    /// File being validated
    pub file_path: FilePath,
    /// Language/framework context
    pub language: Language,
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl ValidationContext {
    /// Create a new validation context
    pub fn new(
        project_name: impl Into<String>,
        file_path: impl Into<String>,
        language: impl Into<String>,
    ) -> Self {
        ValidationContext {
            project_name: ProjectName::new(project_name),
            file_path: FilePath::new(file_path),
            language: Language::new(language),
            metadata: HashMap::new(),
        }
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

/// Multi-layer validation engine
pub struct ValidationEngine {
    /// Registered validators
    validators: HashMap<ValidationRuleId, Box<dyn Validator>>,
    /// Validation rule registry
    rule_registry: ValidationRuleRegistry,
    /// Engine version
    version: String,
}

impl ValidationEngine {
    /// Create a new validation engine
    pub fn new(version: String) -> Self {
        ValidationEngine {
            validators: HashMap::new(),
            rule_registry: ValidationRuleRegistry::new(),
            version,
        }
    }

    /// Register a validator
    pub fn register_validator(&mut self, rule_id: ValidationRuleId, validator: Box<dyn Validator>) {
        self.validators.insert(rule_id, validator);
    }

    /// Register a validation rule
    pub fn register_rule(&mut self, rule: ValidationRule) {
        self.rule_registry.register(rule);
    }

    /// Validate input using all registered validators
    pub fn validate(&self, input: &str, context: &ValidationContext) -> ValidationResult {
        let start = Instant::now();
        let mut result = ValidationResult::success(self.version.clone());

        let enabled_rules = self.rule_registry.enabled_rules();
        let mut validators_run = 0;

        for rule in enabled_rules {
            if let Some(validator) = self.validators.get(&rule.id) {
                validators_run += 1;
                let validation_result = validator.validate(input, context);

                // Merge results
                result = result
                    .add_errors(&validation_result.errors)
                    .add_warnings(&validation_result.warnings)
                    .add_suggestions(&validation_result.suggestions)
                    .add_category_checked(rule.category);
            }
        }

        let duration = start.elapsed().as_millis() as u64;
        result
            .with_duration(duration)
            .with_validators_run(validators_run)
    }

    /// Validate with specific categories only
    pub fn validate_categories(
        &self,
        input: &str,
        context: &ValidationContext,
        categories: &[ValidationCategory],
    ) -> ValidationResult {
        let start = Instant::now();
        let mut result = ValidationResult::success(self.version.clone());

        let mut validators_run = 0;

        for category in categories {
            let rules = self.rule_registry.rules_by_category(*category);
            for rule in rules {
                if let Some(validator) = self.validators.get(&rule.id) {
                    validators_run += 1;
                    let validation_result = validator.validate(input, context);

                    result = result
                        .add_errors(&validation_result.errors)
                        .add_warnings(&validation_result.warnings)
                        .add_suggestions(&validation_result.suggestions)
                        .add_category_checked(*category);
                }
            }
        }

        let duration = start.elapsed().as_millis() as u64;
        result
            .with_duration(duration)
            .with_validators_run(validators_run)
    }

    /// Get all registered validators
    pub fn validators(&self) -> usize {
        self.validators.len()
    }

    /// Get all registered rules
    pub fn rules(&self) -> usize {
        self.rule_registry.total_rules()
    }

    /// Get enabled rules count
    pub fn enabled_rules_count(&self) -> usize {
        self.rule_registry.enabled_count()
    }
}

/// Syntax validator implementation
pub struct SyntaxValidator {
    #[allow(dead_code)]
    language: String,
}

impl SyntaxValidator {
    /// Create a new syntax validator
    pub fn new(language: String) -> Self {
        SyntaxValidator { language }
    }
}

impl Validator for SyntaxValidator {
    fn validate(&self, input: &str, _context: &ValidationContext) -> ValidationResult {
        let mut result = ValidationResult::success("1.0.0".to_string());

        // Basic syntax checks
        if input.is_empty() {
            result = result.add_error(
                ValidationError::new(
                    "SYNTAX_001".to_string(),
                    Severity::Error,
                    "Input is empty".to_string(),
                )
                .with_suggestion(
                    CorrectionSuggestion::new(
                        "sugg-syntax-001".to_string(),
                        "Provide input".to_string(),
                        "The input cannot be empty".to_string(),
                        SuggestionCategory::Syntax,
                    )
                    .with_confidence(1.0),
                ),
            );
        }

        // Check for balanced braces
        let open_braces = input.matches('{').count();
        let close_braces = input.matches('}').count();
        if open_braces != close_braces {
            result = result.add_error(
                ValidationError::new(
                    "SYNTAX_002".to_string(),
                    Severity::Error,
                    format!(
                        "Unbalanced braces: {} open, {} close",
                        open_braces, close_braces
                    ),
                )
                .with_suggestion(
                    CorrectionSuggestion::new(
                        "sugg-syntax-002".to_string(),
                        "Balance braces".to_string(),
                        "Check for missing or extra braces".to_string(),
                        SuggestionCategory::Syntax,
                    )
                    .with_confidence(0.8),
                ),
            );
        }

        // Check for balanced brackets
        let open_brackets = input.matches('[').count();
        let close_brackets = input.matches(']').count();
        if open_brackets != close_brackets {
            result = result.add_error(
                ValidationError::new(
                    "SYNTAX_003".to_string(),
                    Severity::Error,
                    format!(
                        "Unbalanced brackets: {} open, {} close",
                        open_brackets, close_brackets
                    ),
                )
                .with_suggestion(
                    CorrectionSuggestion::new(
                        "sugg-syntax-003".to_string(),
                        "Balance brackets".to_string(),
                        "Check for missing or extra brackets".to_string(),
                        SuggestionCategory::Syntax,
                    )
                    .with_confidence(0.8),
                ),
            );
        }

        result.add_category_checked(ValidationCategory::Syntax)
    }

    fn name(&self) -> &str {
        "SyntaxValidator"
    }

    fn category(&self) -> ValidationCategory {
        ValidationCategory::Syntax
    }
}

/// Schema validator implementation
pub struct SchemaValidator;

impl SchemaValidator {
    /// Create a new schema validator
    pub fn new() -> Self {
        SchemaValidator
    }
}

impl Default for SchemaValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for SchemaValidator {
    fn validate(&self, input: &str, _context: &ValidationContext) -> ValidationResult {
        let mut result = ValidationResult::success("1.0.0".to_string());

        // Try to parse as JSON
        if let Err(e) = serde_json::from_str::<serde_json::Value>(input) {
            result = result.add_warning(
                ValidationWarning::new("SCHEMA_001".to_string(), format!("Invalid JSON: {}", e))
                    .with_suggestion(
                        CorrectionSuggestion::new(
                            "sugg-schema-001".to_string(),
                            "Fix JSON syntax".to_string(),
                            "Check JSON formatting and syntax".to_string(),
                            SuggestionCategory::Syntax,
                        )
                        .with_confidence(0.7),
                    ),
            );
        }

        result.add_category_checked(ValidationCategory::Schema)
    }

    fn name(&self) -> &str {
        "SchemaValidator"
    }

    fn category(&self) -> ValidationCategory {
        ValidationCategory::Schema
    }
}

/// Quality validator implementation
pub struct QualityValidator;

impl QualityValidator {
    /// Create a new quality validator
    pub fn new() -> Self {
        QualityValidator
    }
}

impl Default for QualityValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for QualityValidator {
    fn validate(&self, input: &str, _context: &ValidationContext) -> ValidationResult {
        let mut result = ValidationResult::success("1.0.0".to_string());

        // Check for trailing whitespace
        if input
            .lines()
            .any(|line| line.ends_with(' ') || line.ends_with('\t'))
        {
            result = result.add_warning(
                ValidationWarning::new(
                    "QUALITY_001".to_string(),
                    "Trailing whitespace detected".to_string(),
                )
                .with_suggestion(
                    CorrectionSuggestion::new(
                        "sugg-quality-001".to_string(),
                        "Remove trailing whitespace".to_string(),
                        "Trim whitespace from end of lines".to_string(),
                        SuggestionCategory::Style,
                    )
                    .with_confidence(0.95)
                    .auto_applicable(),
                ),
            );
        }

        // Check for excessive line length
        if input.lines().any(|line| line.len() > 120) {
            result = result.add_warning(
                ValidationWarning::new(
                    "QUALITY_002".to_string(),
                    "Line exceeds 120 characters".to_string(),
                )
                .with_suggestion(
                    CorrectionSuggestion::new(
                        "sugg-quality-002".to_string(),
                        "Break long lines".to_string(),
                        "Split long lines into multiple lines".to_string(),
                        SuggestionCategory::Style,
                    )
                    .with_confidence(0.7),
                ),
            );
        }

        result.add_category_checked(ValidationCategory::Quality)
    }

    fn name(&self) -> &str {
        "QualityValidator"
    }

    fn category(&self) -> ValidationCategory {
        ValidationCategory::Quality
    }
}
