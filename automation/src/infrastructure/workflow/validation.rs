//! Validation and Correction Engine
//!
//! Implements multi-layer validation for generated code and metadata.
//! Provides auto-correction suggestions and validation result formatting.
//!
//! Implements Requirements:
//! - Requirement 32: Validation and Correction Phase
//! - Requirement 36: Error Handling and Failure Management
//! - Requirement 110: Workspace-Wide Quality Gates
//! - Requirement 70: Research-First Implementation

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Validation rule identifier - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidationRuleId(String);

impl ValidationRuleId {
    /// Create a new validation rule ID
    pub fn new(id: String) -> Self {
        ValidationRuleId(id)
    }
}

impl std::fmt::Display for ValidationRuleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Validation session identifier - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidationSessionId(String);

impl ValidationSessionId {
    /// Create a new validation session ID
    pub fn new(id: String) -> Self {
        ValidationSessionId(id)
    }
}

impl std::fmt::Display for ValidationSessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Suggestion identifier - newtype for type safety
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SuggestionId(String);

impl SuggestionId {
    /// Create a new suggestion ID
    pub fn new(id: String) -> Self {
        SuggestionId(id)
    }
}

impl std::fmt::Display for SuggestionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for SuggestionId {
    fn from(id: String) -> Self {
        SuggestionId(id)
    }
}

impl From<&str> for SuggestionId {
    fn from(id: &str) -> Self {
        SuggestionId(id.to_string())
    }
}

/// Validation category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationCategory {
    /// Syntax validation (parsing, compilation)
    Syntax,
    /// Schema validation (metadata structure)
    Schema,
    /// Governance rules validation
    Governance,
    /// Compliance validation
    Compliance,
    /// Security validation
    Security,
    /// Quality standards validation
    Quality,
}

impl std::fmt::Display for ValidationCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationCategory::Syntax => write!(f, "Syntax"),
            ValidationCategory::Schema => write!(f, "Schema"),
            ValidationCategory::Governance => write!(f, "Governance"),
            ValidationCategory::Compliance => write!(f, "Compliance"),
            ValidationCategory::Security => write!(f, "Security"),
            ValidationCategory::Quality => write!(f, "Quality"),
        }
    }
}

/// Severity level for validation issues
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// Informational message
    Info,
    /// Warning - generation allowed but should be reviewed
    Warning,
    /// Error - generation blocked
    Error,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Info => write!(f, "Info"),
            Severity::Warning => write!(f, "Warning"),
            Severity::Error => write!(f, "Error"),
        }
    }
}

/// Location in a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    /// File path
    pub file: String,
    /// Line number (1-indexed)
    pub line: Option<usize>,
    /// Column number (1-indexed)
    pub column: Option<usize>,
}

impl Location {
    /// Create a new location
    pub fn new(file: String) -> Self {
        Location {
            file,
            line: None,
            column: None,
        }
    }

    /// Create a location with line and column
    pub fn with_position(file: String, line: usize, column: usize) -> Self {
        Location {
            file,
            line: Some(line),
            column: Some(column),
        }
    }
}

/// Suggestion category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuggestionCategory {
    /// Syntax error fix
    SyntaxFix,
    /// Type error fix
    TypeFix,
    /// Reference/import fix
    ReferenceFix,
    /// Pattern/style fix
    PatternFix,
    /// Style/formatting fix
    StyleFix,
}

impl std::fmt::Display for SuggestionCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SuggestionCategory::SyntaxFix => write!(f, "Syntax Fix"),
            SuggestionCategory::TypeFix => write!(f, "Type Fix"),
            SuggestionCategory::ReferenceFix => write!(f, "Reference Fix"),
            SuggestionCategory::PatternFix => write!(f, "Pattern Fix"),
            SuggestionCategory::StyleFix => write!(f, "Style Fix"),
        }
    }
}

/// Auto-correction suggestion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionSuggestion {
    /// Unique suggestion identifier
    pub id: String,
    /// Suggestion title
    pub title: String,
    /// Detailed description
    pub description: String,
    /// The fix to apply (None if manual fix required)
    pub fix: Option<String>,
    /// Confidence score (0.0-1.0)
    pub confidence: f32,
    /// Whether this fix can be applied automatically
    pub is_auto_applicable: bool,
    /// Category of suggestion
    pub category: SuggestionCategory,
}

impl CorrectionSuggestion {
    /// Create a new correction suggestion
    pub fn new(
        id: String,
        title: String,
        description: String,
        category: SuggestionCategory,
    ) -> Self {
        CorrectionSuggestion {
            id,
            title,
            description,
            fix: None,
            confidence: 0.5,
            is_auto_applicable: false,
            category,
        }
    }

    /// Set the fix
    pub fn with_fix(mut self, fix: String) -> Self {
        self.fix = Some(fix);
        self
    }

    /// Set confidence score
    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }

    /// Mark as auto-applicable
    pub fn auto_applicable(mut self) -> Self {
        self.is_auto_applicable = true;
        self
    }
}

/// Validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Error code
    pub code: String,
    /// Severity level
    pub severity: Severity,
    /// Error message
    pub message: String,
    /// Location in file (if applicable)
    pub location: Option<Location>,
    /// Suggested correction
    pub suggestion: Option<CorrectionSuggestion>,
}

impl ValidationError {
    /// Create a new validation error
    pub fn new(code: String, severity: Severity, message: String) -> Self {
        ValidationError {
            code,
            severity,
            message,
            location: None,
            suggestion: None,
        }
    }

    /// Set location
    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Set suggestion
    pub fn with_suggestion(mut self, suggestion: CorrectionSuggestion) -> Self {
        self.suggestion = Some(suggestion);
        self
    }
}

/// Validation warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    /// Warning code
    pub code: String,
    /// Warning message
    pub message: String,
    /// Location in file (if applicable)
    pub location: Option<Location>,
    /// Suggested correction
    pub suggestion: Option<CorrectionSuggestion>,
}

impl ValidationWarning {
    /// Create a new validation warning
    pub fn new(code: String, message: String) -> Self {
        ValidationWarning {
            code,
            message,
            location: None,
            suggestion: None,
        }
    }

    /// Set location
    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Set suggestion
    pub fn with_suggestion(mut self, suggestion: CorrectionSuggestion) -> Self {
        self.suggestion = Some(suggestion);
        self
    }
}

/// Validation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationStatus {
    /// All validations passed
    Success,
    /// Validations passed with warnings
    Warning,
    /// Validation failed with errors
    Error,
}

impl std::fmt::Display for ValidationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationStatus::Success => write!(f, "Success"),
            ValidationStatus::Warning => write!(f, "Warning"),
            ValidationStatus::Error => write!(f, "Error"),
        }
    }
}

/// Validation metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationMetadata {
    /// Duration of validation in milliseconds
    pub duration_ms: u64,
    /// Validator version
    pub validator_version: String,
    /// Timestamp of validation
    pub timestamp: DateTime<Utc>,
    /// Number of validators run
    pub validators_run: usize,
    /// Validation categories checked
    pub categories_checked: Vec<ValidationCategory>,
}

impl ValidationMetadata {
    /// Create new validation metadata
    pub fn new(validator_version: String) -> Self {
        ValidationMetadata {
            duration_ms: 0,
            validator_version,
            timestamp: Utc::now(),
            validators_run: 0,
            categories_checked: Vec::new(),
        }
    }

    /// Set duration
    pub fn with_duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Add category checked
    pub fn add_category(mut self, category: ValidationCategory) -> Self {
        if !self.categories_checked.contains(&category) {
            self.categories_checked.push(category);
        }
        self
    }

    /// Set validators run count
    pub fn with_validators_run(mut self, count: usize) -> Self {
        self.validators_run = count;
        self
    }
}

/// Complete validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Overall validation status
    pub status: ValidationStatus,
    /// Validation errors
    pub errors: Vec<ValidationError>,
    /// Validation warnings
    pub warnings: Vec<ValidationWarning>,
    /// Correction suggestions
    pub suggestions: Vec<CorrectionSuggestion>,
    /// Validation metadata
    pub metadata: ValidationMetadata,
}

impl ValidationResult {
    /// Create a new successful validation result
    pub fn success(validator_version: String) -> Self {
        ValidationResult {
            status: ValidationStatus::Success,
            errors: Vec::new(),
            warnings: Vec::new(),
            suggestions: Vec::new(),
            metadata: ValidationMetadata::new(validator_version),
        }
    }

    /// Add an error
    pub fn add_error(mut self, error: ValidationError) -> Self {
        self.errors.push(error);
        self.update_status();
        self
    }

    /// Add multiple errors
    pub fn add_errors(mut self, errors: Vec<ValidationError>) -> Self {
        self.errors.extend(errors);
        self.update_status();
        self
    }

    /// Add a warning
    pub fn add_warning(mut self, warning: ValidationWarning) -> Self {
        self.warnings.push(warning);
        self.update_status();
        self
    }

    /// Add multiple warnings
    pub fn add_warnings(mut self, warnings: Vec<ValidationWarning>) -> Self {
        self.warnings.extend(warnings);
        self.update_status();
        self
    }

    /// Add a suggestion
    pub fn add_suggestion(mut self, suggestion: CorrectionSuggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// Add multiple suggestions
    pub fn add_suggestions(mut self, suggestions: Vec<CorrectionSuggestion>) -> Self {
        self.suggestions.extend(suggestions);
        self
    }

    /// Set duration
    pub fn with_duration(mut self, duration_ms: u64) -> Self {
        self.metadata = self.metadata.with_duration(duration_ms);
        self
    }

    /// Add category checked
    pub fn add_category_checked(mut self, category: ValidationCategory) -> Self {
        self.metadata = self.metadata.add_category(category);
        self
    }

    /// Set validators run count
    pub fn with_validators_run(mut self, count: usize) -> Self {
        self.metadata = self.metadata.with_validators_run(count);
        self
    }

    /// Update status based on errors and warnings
    fn update_status(&mut self) {
        self.status = match (self.errors.is_empty(), self.warnings.is_empty()) {
            (false, _) => ValidationStatus::Error,
            (true, false) => ValidationStatus::Warning,
            (true, true) => ValidationStatus::Success,
        };
    }

    /// Check if validation passed (no errors)
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// Get all issues (errors + warnings) sorted by severity
    pub fn all_issues(&self) -> Vec<String> {
        // Add errors first (highest severity)
        let mut issues: Vec<String> = self.errors
            .iter()
            .map(|error| {
                format!(
                    "[{}] {}: {}",
                    error.severity, error.code, error.message
                )
            })
            .collect();

        // Add warnings
        issues.extend(
            self.warnings
                .iter()
                .map(|warning| format!("[Warning] {}: {}", warning.code, warning.message))
        );

        issues
    }

    /// Get auto-applicable suggestions
    pub fn auto_applicable_suggestions(&self) -> Vec<&CorrectionSuggestion> {
        self.suggestions
            .iter()
            .filter(|s| s.is_auto_applicable && s.confidence > 0.8)
            .collect()
    }

    /// Get high-confidence suggestions
    pub fn high_confidence_suggestions(&self) -> Vec<&CorrectionSuggestion> {
        self.suggestions
            .iter()
            .filter(|s| s.confidence > 0.8)
            .collect()
    }
}

/// Validation rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    /// Rule identifier
    pub id: ValidationRuleId,
    /// Rule name
    pub name: String,
    /// Rule category
    pub category: ValidationCategory,
    /// Severity level
    pub severity: Severity,
    /// Rule description
    pub description: String,
    /// Whether this rule can auto-fix issues
    pub is_auto_fixable: bool,
    /// Rule version
    pub version: String,
    /// Whether rule is enabled
    pub is_enabled: bool,
}

impl ValidationRule {
    /// Create a new validation rule
    pub fn new(
        id: ValidationRuleId,
        name: String,
        category: ValidationCategory,
        severity: Severity,
        description: String,
    ) -> Self {
        ValidationRule {
            id,
            name,
            category,
            severity,
            description,
            is_auto_fixable: false,
            version: "1.0.0".to_string(),
            is_enabled: true,
        }
    }

    /// Mark rule as auto-fixable
    pub fn auto_fixable(mut self) -> Self {
        self.is_auto_fixable = true;
        self
    }

    /// Set rule version
    pub fn with_version(mut self, version: String) -> Self {
        self.version = version;
        self
    }

    /// Disable rule
    pub fn disabled(mut self) -> Self {
        self.is_enabled = false;
        self
    }
}

/// Validation rule registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRuleRegistry {
    /// Rules by ID
    rules: HashMap<ValidationRuleId, ValidationRule>,
}

impl ValidationRuleRegistry {
    /// Create a new validation rule registry
    pub fn new() -> Self {
        ValidationRuleRegistry {
            rules: HashMap::new(),
        }
    }

    /// Register a validation rule
    pub fn register(&mut self, rule: ValidationRule) {
        self.rules.insert(rule.id.clone(), rule);
    }

    /// Get a rule by ID
    pub fn get(&self, id: &ValidationRuleId) -> Option<&ValidationRule> {
        self.rules.get(id)
    }

    /// Get all enabled rules
    pub fn enabled_rules(&self) -> Vec<&ValidationRule> {
        self.rules.values().filter(|r| r.is_enabled).collect()
    }

    /// Get rules by category
    pub fn rules_by_category(&self, category: ValidationCategory) -> Vec<&ValidationRule> {
        self.rules
            .values()
            .filter(|r| r.category == category && r.is_enabled)
            .collect()
    }

    /// Get rules by severity
    pub fn rules_by_severity(&self, severity: Severity) -> Vec<&ValidationRule> {
        self.rules
            .values()
            .filter(|r| r.severity == severity && r.is_enabled)
            .collect()
    }

    /// Total number of rules
    pub fn total_rules(&self) -> usize {
        self.rules.len()
    }

    /// Number of enabled rules
    pub fn enabled_count(&self) -> usize {
        self.rules.values().filter(|r| r.is_enabled).count()
    }
}

impl Default for ValidationRuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}
