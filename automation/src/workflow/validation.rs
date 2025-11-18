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

/// Validation rule identifier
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
    pub auto_applicable: bool,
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
            auto_applicable: false,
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
        self.auto_applicable = true;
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
        if !self.errors.is_empty() {
            self.status = ValidationStatus::Error;
        } else if !self.warnings.is_empty() {
            self.status = ValidationStatus::Warning;
        } else {
            self.status = ValidationStatus::Success;
        }
    }

    /// Check if validation passed (no errors)
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// Get all issues (errors + warnings) sorted by severity
    pub fn all_issues(&self) -> Vec<String> {
        let mut issues = Vec::new();

        // Add errors first (highest severity)
        for error in &self.errors {
            issues.push(format!(
                "[{}] {}: {}",
                error.severity, error.code, error.message
            ));
        }

        // Add warnings
        for warning in &self.warnings {
            issues.push(format!("[Warning] {}: {}", warning.code, warning.message));
        }

        issues
    }

    /// Get auto-applicable suggestions
    pub fn auto_applicable_suggestions(&self) -> Vec<&CorrectionSuggestion> {
        self.suggestions
            .iter()
            .filter(|s| s.auto_applicable && s.confidence > 0.8)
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
    pub auto_fixable: bool,
    /// Rule version
    pub version: String,
    /// Whether rule is enabled
    pub enabled: bool,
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
            auto_fixable: false,
            version: "1.0.0".to_string(),
            enabled: true,
        }
    }

    /// Mark rule as auto-fixable
    pub fn auto_fixable(mut self) -> Self {
        self.auto_fixable = true;
        self
    }

    /// Set rule version
    pub fn with_version(mut self, version: String) -> Self {
        self.version = version;
        self
    }

    /// Disable rule
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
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
        self.rules.values().filter(|r| r.enabled).collect()
    }

    /// Get rules by category
    pub fn rules_by_category(&self, category: ValidationCategory) -> Vec<&ValidationRule> {
        self.rules
            .values()
            .filter(|r| r.category == category && r.enabled)
            .collect()
    }

    /// Get rules by severity
    pub fn rules_by_severity(&self, severity: Severity) -> Vec<&ValidationRule> {
        self.rules
            .values()
            .filter(|r| r.severity == severity && r.enabled)
            .collect()
    }

    /// Total number of rules
    pub fn total_rules(&self) -> usize {
        self.rules.len()
    }

    /// Number of enabled rules
    pub fn enabled_count(&self) -> usize {
        self.rules.values().filter(|r| r.enabled).count()
    }
}

impl Default for ValidationRuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_rule_id() {
        let id = ValidationRuleId::new("rule-001".to_string());
        assert_eq!(id.to_string(), "rule-001");
    }

    #[test]
    fn test_location_creation() {
        let loc = Location::new("main.rs".to_string());
        assert_eq!(loc.file, "main.rs");
        assert_eq!(loc.line, None);
        assert_eq!(loc.column, None);

        let loc_with_pos = Location::with_position("main.rs".to_string(), 10, 5);
        assert_eq!(loc_with_pos.line, Some(10));
        assert_eq!(loc_with_pos.column, Some(5));
    }

    #[test]
    fn test_correction_suggestion() {
        let suggestion = CorrectionSuggestion::new(
            "sugg-001".to_string(),
            "Add semicolon".to_string(),
            "Missing semicolon at end of statement".to_string(),
            SuggestionCategory::SyntaxFix,
        )
        .with_fix("let x = 5;".to_string())
        .with_confidence(0.95)
        .auto_applicable();

        assert_eq!(suggestion.title, "Add semicolon");
        assert_eq!(suggestion.confidence, 0.95);
        assert!(suggestion.auto_applicable);
        assert_eq!(suggestion.fix, Some("let x = 5;".to_string()));
    }

    #[test]
    fn test_validation_error() {
        let error = ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Syntax error".to_string(),
        )
        .with_location(Location::with_position("main.rs".to_string(), 10, 5));

        assert_eq!(error.code, "E001");
        assert_eq!(error.severity, Severity::Error);
        assert!(error.location.is_some());
    }

    #[test]
    fn test_validation_result_status_update() {
        let result = ValidationResult::success("1.0.0".to_string());
        assert_eq!(result.status, ValidationStatus::Success);

        let result = result.add_warning(ValidationWarning::new(
            "W001".to_string(),
            "Warning message".to_string(),
        ));
        assert_eq!(result.status, ValidationStatus::Warning);

        let result = result.add_error(ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Error message".to_string(),
        ));
        assert_eq!(result.status, ValidationStatus::Error);
    }

    #[test]
    fn test_validation_result_is_valid() {
        let result = ValidationResult::success("1.0.0".to_string());
        assert!(result.is_valid());

        let result = result.add_warning(ValidationWarning::new(
            "W001".to_string(),
            "Warning".to_string(),
        ));
        assert!(result.is_valid()); // Warnings don't make it invalid

        let result = result.add_error(ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Error".to_string(),
        ));
        assert!(!result.is_valid()); // Errors make it invalid
    }

    #[test]
    fn test_validation_rule_registry() {
        let mut registry = ValidationRuleRegistry::new();

        let rule1 = ValidationRule::new(
            ValidationRuleId::new("rule-001".to_string()),
            "Syntax Check".to_string(),
            ValidationCategory::Syntax,
            Severity::Error,
            "Check syntax".to_string(),
        );

        let rule2 = ValidationRule::new(
            ValidationRuleId::new("rule-002".to_string()),
            "Style Check".to_string(),
            ValidationCategory::Quality,
            Severity::Warning,
            "Check style".to_string(),
        );

        registry.register(rule1);
        registry.register(rule2);

        assert_eq!(registry.total_rules(), 2);
        assert_eq!(registry.enabled_count(), 2);

        let syntax_rules = registry.rules_by_category(ValidationCategory::Syntax);
        assert_eq!(syntax_rules.len(), 1);

        let error_rules = registry.rules_by_severity(Severity::Error);
        assert_eq!(error_rules.len(), 1);
    }

    #[test]
    fn test_auto_applicable_suggestions() {
        let mut result = ValidationResult::success("1.0.0".to_string());

        let sugg1 = CorrectionSuggestion::new(
            "sugg-001".to_string(),
            "Fix 1".to_string(),
            "Description".to_string(),
            SuggestionCategory::SyntaxFix,
        )
        .with_confidence(0.95)
        .auto_applicable();

        let sugg2 = CorrectionSuggestion::new(
            "sugg-002".to_string(),
            "Fix 2".to_string(),
            "Description".to_string(),
            SuggestionCategory::PatternFix,
        )
        .with_confidence(0.5);

        result = result.add_suggestion(sugg1).add_suggestion(sugg2);

        let auto_applicable = result.auto_applicable_suggestions();
        assert_eq!(auto_applicable.len(), 1);
    }
}
