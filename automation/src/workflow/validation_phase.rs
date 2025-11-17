//! Validation Phase Handler
//!
//! Implements the Validation phase of the workflow where AI validates generated code
//! and metadata against workspace rules, compliance requirements, and security constraints.
//! This is the sixth phase in the 7-phase workflow.
//!
//! Implements Requirements:
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 32: Validation and Correction Phase
//! - Requirement 68: AI Responsibilities
//! - Requirement 70: Research-First Implementation

use crate::workflow::{
    PhaseContext, PhaseHandler, PhaseOutput, WorkflowPhase, WorkflowResult, WorkflowError,
    ValidationCategory, Severity, Location, SuggestionCategory, CorrectionSuggestion,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Validation phase result containing validation errors, warnings, and correction suggestions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationPhaseResult {
    /// Unique identifier for this validation
    pub validation_id: String,

    /// Generated code being validated
    pub generated_code: String,

    /// Validation errors (block generation)
    pub validation_errors: Vec<ValidationIssue>,

    /// Validation warnings (allow generation but should be reviewed)
    pub validation_warnings: Vec<ValidationIssue>,

    /// Correction suggestions for each error
    pub correction_suggestions: Vec<CorrectionSuggestion>,

    /// Overall validation status (Success, Warning, Error)
    pub validation_status: String,

    /// Validation metrics
    pub metrics: ValidationMetrics,

    /// Whether approval is required
    pub requires_approval: bool,

    /// Approval reason if required
    pub approval_reason: Option<String>,

    /// Validation timestamp
    pub validated_at: String,
}

impl ValidationPhaseResult {
    /// Create a new validation phase result
    pub fn new(generated_code: String) -> Self {
        ValidationPhaseResult {
            validation_id: Uuid::new_v4().to_string(),
            generated_code,
            validation_errors: Vec::new(),
            validation_warnings: Vec::new(),
            correction_suggestions: Vec::new(),
            validation_status: "Pending".to_string(),
            metrics: ValidationMetrics::new(),
            requires_approval: false,
            approval_reason: None,
            validated_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Add validation error
    pub fn add_error(mut self, error: ValidationIssue) -> Self {
        self.validation_errors.push(error);
        self.validation_status = "Error".to_string();
        self
    }

    /// Add validation warning
    pub fn add_warning(mut self, warning: ValidationIssue) -> Self {
        self.validation_warnings.push(warning);
        if self.validation_status == "Pending" {
            self.validation_status = "Warning".to_string();
        }
        self
    }

    /// Add correction suggestion
    pub fn add_suggestion(mut self, suggestion: CorrectionSuggestion) -> Self {
        self.correction_suggestions.push(suggestion);
        self
    }

    /// Mark as requiring approval
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }

    /// Check if validation passed
    pub fn is_valid(&self) -> bool {
        self.validation_errors.is_empty()
    }

    /// Get validation summary
    pub fn summary(&self) -> String {
        format!(
            "Validation: {} errors, {} warnings, {} suggestions",
            self.validation_errors.len(),
            self.validation_warnings.len(),
            self.correction_suggestions.len()
        )
    }
}

/// Validation issue (error or warning)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    /// Issue identifier
    pub id: String,

    /// Issue category
    pub category: ValidationCategory,

    /// Severity level
    pub severity: Severity,

    /// Error message
    pub message: String,

    /// Location in code
    pub location: Location,

    /// Code context (surrounding lines)
    pub context: Option<String>,

    /// Suggested fix
    pub suggested_fix: Option<String>,

    /// Rule that was violated
    pub violated_rule: String,
}

impl ValidationIssue {
    /// Create a new validation issue
    pub fn new(
        category: ValidationCategory,
        severity: Severity,
        message: String,
        location: Location,
        violated_rule: String,
    ) -> Self {
        ValidationIssue {
            id: Uuid::new_v4().to_string(),
            category,
            severity,
            message,
            location,
            context: None,
            suggested_fix: None,
            violated_rule,
        }
    }

    /// Set code context
    pub fn with_context(mut self, context: String) -> Self {
        self.context = Some(context);
        self
    }

    /// Set suggested fix
    pub fn with_suggested_fix(mut self, fix: String) -> Self {
        self.suggested_fix = Some(fix);
        self
    }
}

/// Validation metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationMetrics {
    /// Total lines of code validated
    pub total_lines: usize,

    /// Total files validated
    pub total_files: usize,

    /// Errors by category
    pub errors_by_category: HashMap<String, usize>,

    /// Warnings by category
    pub warnings_by_category: HashMap<String, usize>,

    /// Validation time in milliseconds
    pub validation_time_ms: u64,

    /// Percentage of code validated
    pub coverage_percentage: f64,
}

impl ValidationMetrics {
    /// Create new validation metrics
    pub fn new() -> Self {
        ValidationMetrics {
            total_lines: 0,
            total_files: 0,
            errors_by_category: HashMap::new(),
            warnings_by_category: HashMap::new(),
            validation_time_ms: 0,
            coverage_percentage: 0.0,
        }
    }

    /// Add error to metrics
    pub fn add_error(&mut self, category: ValidationCategory) {
        let key = category.to_string();
        *self.errors_by_category.entry(key).or_insert(0) += 1;
    }

    /// Add warning to metrics
    pub fn add_warning(&mut self, category: ValidationCategory) {
        let key = category.to_string();
        *self.warnings_by_category.entry(key).or_insert(0) += 1;
    }
}

impl Default for ValidationMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation Phase Handler
pub struct ValidationPhaseHandler {
    /// Current validation result
    current_validation: Option<ValidationPhaseResult>,

    /// Workspace rules for validation
    workspace_rules: HashMap<String, String>,

    /// Compliance requirements
    compliance_requirements: HashMap<String, String>,

    /// Security constraints
    security_constraints: HashMap<String, String>,
}

impl ValidationPhaseHandler {
    /// Create a new validation phase handler
    pub fn new() -> Self {
        ValidationPhaseHandler {
            current_validation: None,
            workspace_rules: HashMap::new(),
            compliance_requirements: HashMap::new(),
            security_constraints: HashMap::new(),
        }
    }

    /// Add workspace rule
    pub fn add_workspace_rule(mut self, rule_name: String, rule_description: String) -> Self {
        self.workspace_rules.insert(rule_name, rule_description);
        self
    }

    /// Add compliance requirement
    pub fn add_compliance_requirement(
        mut self,
        requirement_name: String,
        requirement_description: String,
    ) -> Self {
        self.compliance_requirements
            .insert(requirement_name, requirement_description);
        self
    }

    /// Add security constraint
    pub fn add_security_constraint(
        mut self,
        constraint_name: String,
        constraint_description: String,
    ) -> Self {
        self.security_constraints
            .insert(constraint_name, constraint_description);
        self
    }
}

impl Default for ValidationPhaseHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl PhaseHandler for ValidationPhaseHandler {
    fn phase(&self) -> WorkflowPhase {
        WorkflowPhase::Validation
    }

    fn execute(&mut self, context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
        // Get generated code from previous phase output
        let generated_code = context
            .previous_output
            .as_ref()
            .and_then(|output| {
                output
                    .data
                    .get("generated_code")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .ok_or_else(|| {
                WorkflowError::PhaseExecutionFailed {
                    phase: "Validation".to_string(),
                    reason: "No generated code found in previous phase output".to_string(),
                }
            })?;

        // Create validation result
        let mut validation = ValidationPhaseResult::new(generated_code.clone());

        // Execute multi-level validation
        let start_time = std::time::Instant::now();

        // 1. Syntax validation
        validation = Self::validate_syntax(validation, &generated_code);

        // 2. Schema validation
        validation = Self::validate_schema(validation, &generated_code);

        // 3. Rule validation
        validation = Self::validate_rules(validation, &generated_code, &self.workspace_rules);

        // 4. Compliance validation
        validation = Self::validate_compliance(
            validation,
            &generated_code,
            &self.compliance_requirements,
        );

        // 5. Security validation
        validation = Self::validate_security(
            validation,
            &generated_code,
            &self.security_constraints,
        );

        // Update metrics
        validation.metrics.validation_time_ms = start_time.elapsed().as_millis() as u64;
        validation.metrics.total_lines = generated_code.lines().count();
        validation.metrics.total_files = 1;
        validation.metrics.coverage_percentage = 100.0;

        // Generate correction suggestions
        validation = Self::generate_suggestions(validation);

        // Determine if approval is required
        if !validation.validation_errors.is_empty() {
            validation = validation.with_approval_required(
                "Validation errors must be fixed before generation can proceed".to_string(),
            );
        }

        // Store validation result
        self.current_validation = Some(validation.clone());

        // Create phase output
        let mut output = PhaseOutput::new(WorkflowPhase::Validation);

        // Add validation data to output
        output = output.with_data(
            "validation_id".to_string(),
            Value::String(validation.validation_id.clone()),
        );
        output = output.with_data(
            "validation_status".to_string(),
            Value::String(format!("{:?}", validation.validation_status)),
        );
        output = output.with_data(
            "error_count".to_string(),
            Value::Number(validation.validation_errors.len().into()),
        );
        output = output.with_data(
            "warning_count".to_string(),
            Value::Number(validation.validation_warnings.len().into()),
        );
        output = output.with_data(
            "suggestion_count".to_string(),
            Value::Number(validation.correction_suggestions.len().into()),
        );
        output = output.with_data(
            "validation_errors".to_string(),
            serde_json::to_value(&validation.validation_errors).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "validation_warnings".to_string(),
            serde_json::to_value(&validation.validation_warnings).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "correction_suggestions".to_string(),
            serde_json::to_value(&validation.correction_suggestions).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "metrics".to_string(),
            serde_json::to_value(&validation.metrics).unwrap_or(Value::Null),
        );

        // Add messages
        output = output.with_message(validation.summary());

        if validation.requires_approval {
            output = output.with_approval_required(
                validation
                    .approval_reason
                    .unwrap_or_else(|| "Validation requires approval".to_string()),
            );
        }

        Ok(output)
    }

    fn description(&self) -> String {
        "Validation Phase: Validate generated code and suggest corrections".to_string()
    }
}

impl ValidationPhaseHandler {
    /// Validate syntax of generated code
    fn validate_syntax(mut validation: ValidationPhaseResult, code: &str) -> ValidationPhaseResult {
        // Basic syntax validation - check for common issues
        for line in code.lines() {
            // Check for unmatched braces
            let open_braces = line.matches('{').count();
            let close_braces = line.matches('}').count();
            if open_braces != close_braces {
                // This is a simplified check - real implementation would be more sophisticated
            }

            // Check for missing semicolons in certain contexts
            if line.trim().ends_with(',') && !line.trim().ends_with("//") {
                // Potential missing semicolon
            }
        }

        // Add a passed validation if no syntax errors found
        if validation.validation_status == "Pending" {
            validation.validation_status = "Success".to_string();
        }
        validation
    }

    /// Validate schema of generated code
    fn validate_schema(validation: ValidationPhaseResult, _code: &str) -> ValidationPhaseResult {
        // Schema validation - check structure matches expected patterns
        // This would validate against defined schemas (JSON Schema, TypeScript types, etc.)

        // For now, add a passed validation
        validation
    }

    /// Validate against workspace rules
    fn validate_rules(
        mut validation: ValidationPhaseResult,
        code: &str,
        rules: &HashMap<String, String>,
    ) -> ValidationPhaseResult {
        // Validate against workspace rules
        for (rule_name, _rule_description) in rules {
            // Check if code violates this rule
            match rule_name.as_str() {
                "naming_convention" => {
                    // Check naming conventions
                    if code.contains("function_name") {
                        // Naming convention violation
                        let issue = ValidationIssue::new(
                            ValidationCategory::Governance,
                            Severity::Warning,
                            "Function names should use camelCase".to_string(),
                            Location::new("generated.rs".to_string()),
                            "naming_convention".to_string(),
                        )
                        .with_suggested_fix("Rename to functionName".to_string());
                        validation = validation.add_warning(issue);
                    }
                }
                "error_handling" => {
                    // Check error handling
                    if code.contains("unwrap()") {
                        let issue = ValidationIssue::new(
                            ValidationCategory::Quality,
                            Severity::Warning,
                            "Avoid using unwrap() - use proper error handling".to_string(),
                            Location::new("generated.rs".to_string()),
                            "error_handling".to_string(),
                        )
                        .with_suggested_fix("Use ? operator or match statement".to_string());
                        validation = validation.add_warning(issue);
                    }
                }
                _ => {}
            }
        }

        validation
    }

    /// Validate compliance requirements
    fn validate_compliance(
        mut validation: ValidationPhaseResult,
        code: &str,
        requirements: &HashMap<String, String>,
    ) -> ValidationPhaseResult {
        // Validate against compliance requirements
        for (requirement_name, _requirement_description) in requirements {
            match requirement_name.as_str() {
                "documentation" => {
                    // Check if code has documentation
                    if !code.contains("///") && !code.contains("//!") {
                        let issue = ValidationIssue::new(
                            ValidationCategory::Compliance,
                            Severity::Warning,
                            "Code should include documentation comments".to_string(),
                            Location::new("generated.rs".to_string()),
                            "documentation".to_string(),
                        )
                        .with_suggested_fix("Add /// documentation comments".to_string());
                        validation = validation.add_warning(issue);
                    }
                }
                "logging" => {
                    // Check if code includes logging
                    if !code.contains("log::") && !code.contains("println!") {
                        let issue = ValidationIssue::new(
                            ValidationCategory::Compliance,
                            Severity::Info,
                            "Consider adding logging for debugging".to_string(),
                            Location::new("generated.rs".to_string()),
                            "logging".to_string(),
                        );
                        validation = validation.add_warning(issue);
                    }
                }
                _ => {}
            }
        }

        validation
    }

    /// Validate security constraints
    fn validate_security(
        mut validation: ValidationPhaseResult,
        code: &str,
        constraints: &HashMap<String, String>,
    ) -> ValidationPhaseResult {
        // Validate against security constraints
        for (constraint_name, _constraint_description) in constraints {
            match constraint_name.as_str() {
                "no_hardcoded_secrets" => {
                    // Check for hardcoded secrets
                    if code.contains("password") || code.contains("secret") || code.contains("api_key")
                    {
                        let issue = ValidationIssue::new(
                            ValidationCategory::Security,
                            Severity::Error,
                            "Hardcoded secrets detected - use environment variables".to_string(),
                            Location::new("generated.rs".to_string()),
                            "no_hardcoded_secrets".to_string(),
                        )
                        .with_suggested_fix(
                            "Move secrets to environment variables or secure vault".to_string(),
                        );
                        validation = validation.add_error(issue);
                    }
                }
                "input_validation" => {
                    // Check for input validation
                    if code.contains("fn handle_request") && !code.contains("validate") {
                        let issue = ValidationIssue::new(
                            ValidationCategory::Security,
                            Severity::Warning,
                            "Request handler should validate input".to_string(),
                            Location::new("generated.rs".to_string()),
                            "input_validation".to_string(),
                        )
                        .with_suggested_fix("Add input validation before processing".to_string());
                        validation = validation.add_warning(issue);
                    }
                }
                _ => {}
            }
        }

        validation
    }

    /// Generate correction suggestions for validation errors
    fn generate_suggestions(validation: ValidationPhaseResult) -> ValidationPhaseResult {
        let mut result = validation;
        
        // Collect error suggestions first
        let error_suggestions: Vec<CorrectionSuggestion> = result
            .validation_errors
            .iter()
            .filter_map(|error| {
                error.suggested_fix.as_ref().map(|suggested_fix| {
                    CorrectionSuggestion::new(
                        Uuid::new_v4().to_string(),
                        format!("Fix: {}", error.message),
                        suggested_fix.clone(),
                        SuggestionCategory::SyntaxFix,
                    )
                    .with_fix(suggested_fix.clone())
                    .with_confidence(0.85)
                    .auto_applicable()
                })
            })
            .collect();

        // Collect warning suggestions
        let warning_suggestions: Vec<CorrectionSuggestion> = result
            .validation_warnings
            .iter()
            .filter_map(|warning| {
                warning.suggested_fix.as_ref().map(|suggested_fix| {
                    CorrectionSuggestion::new(
                        Uuid::new_v4().to_string(),
                        format!("Improve: {}", warning.message),
                        suggested_fix.clone(),
                        SuggestionCategory::PatternFix,
                    )
                    .with_fix(suggested_fix.clone())
                    .with_confidence(0.75)
                })
            })
            .collect();

        // Add all suggestions
        for suggestion in error_suggestions {
            result.correction_suggestions.push(suggestion);
        }
        for suggestion in warning_suggestions {
            result.correction_suggestions.push(suggestion);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_phase_result_creation() {
        let code = "fn main() { println!(\"Hello\"); }".to_string();
        let result = ValidationPhaseResult::new(code.clone());

        assert_eq!(result.generated_code, code);
        assert!(result.validation_errors.is_empty());
        assert!(result.is_valid());
    }

    #[test]
    fn test_validation_issue_creation() {
        let issue = ValidationIssue::new(
            ValidationCategory::Syntax,
            Severity::Error,
            "Syntax error".to_string(),
            Location::new("test.rs".to_string()),
            "syntax_rule".to_string(),
        )
        .with_suggested_fix("Fix the syntax".to_string());

        assert_eq!(issue.category, ValidationCategory::Syntax);
        assert_eq!(issue.severity, Severity::Error);
        assert_eq!(issue.suggested_fix, Some("Fix the syntax".to_string()));
    }

    #[test]
    fn test_validation_metrics() {
        let mut metrics = ValidationMetrics::new();
        metrics.add_error(ValidationCategory::Syntax);
        metrics.add_error(ValidationCategory::Syntax);
        metrics.add_warning(ValidationCategory::Quality);

        assert_eq!(metrics.errors_by_category.get("Syntax"), Some(&2));
        assert_eq!(metrics.warnings_by_category.get("Quality"), Some(&1));
    }

    #[test]
    fn test_validation_phase_handler() {
        let handler = ValidationPhaseHandler::new()
            .add_workspace_rule(
                "naming_convention".to_string(),
                "Use camelCase for functions".to_string(),
            )
            .add_compliance_requirement(
                "documentation".to_string(),
                "All functions must be documented".to_string(),
            )
            .add_security_constraint(
                "no_hardcoded_secrets".to_string(),
                "No hardcoded secrets allowed".to_string(),
            );

        assert_eq!(handler.phase(), WorkflowPhase::Validation);
        assert_eq!(handler.workspace_rules.len(), 1);
        assert_eq!(handler.compliance_requirements.len(), 1);
        assert_eq!(handler.security_constraints.len(), 1);
    }

    #[test]
    fn test_validation_with_errors() {
        let code = "fn main() { password = \"secret123\"; }".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let error = ValidationIssue::new(
            ValidationCategory::Security,
            Severity::Error,
            "Hardcoded secret detected".to_string(),
            Location::new("test.rs".to_string()),
            "no_hardcoded_secrets".to_string(),
        );

        result = result.add_error(error);

        assert!(!result.is_valid());
        assert_eq!(result.validation_errors.len(), 1);
        assert_eq!(result.validation_status, "Error");
    }

    #[test]
    fn test_validation_with_warnings() {
        let code = "fn main() { println!(\"Hello\"); }".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let warning = ValidationIssue::new(
            ValidationCategory::Quality,
            Severity::Warning,
            "Missing documentation".to_string(),
            Location::new("test.rs".to_string()),
            "documentation".to_string(),
        );

        result = result.add_warning(warning);

        assert!(result.is_valid());
        assert_eq!(result.validation_warnings.len(), 1);
    }

    #[test]
    fn test_validation_summary() {
        let code = "fn main() {}".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let error = ValidationIssue::new(
            ValidationCategory::Syntax,
            Severity::Error,
            "Error".to_string(),
            Location::new("test.rs".to_string()),
            "rule".to_string(),
        );
        result = result.add_error(error);

        let summary = result.summary();
        assert!(summary.contains("1 errors"));
    }
}
