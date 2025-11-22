//! Improvement Application Component
//!
//! This component applies approved improvements to boilerplates, templates, and standards.
//! It handles validation, application, and rollback of changes.

use crate::infrastructure::learning::improvement_proposals::{
    ImprovementProposalError, ImprovementProposalResult,
};
use std::collections::HashMap;

/// Result of validating changes
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether validation passed
    pub is_valid: bool,

    /// Validation errors (if any)
    pub errors: Vec<String>,

    /// Validation warnings (if any)
    pub warnings: Vec<String>,
}

impl ValidationResult {
    /// Create a successful validation result
    pub fn success() -> Self {
        Self {
            is_valid: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Create a failed validation result
    pub fn failure(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            errors,
            warnings: Vec::new(),
        }
    }

    /// Add a warning to the validation result
    pub fn with_warning(mut self, warning: String) -> Self {
        self.warnings.push(warning);
        self
    }
}

/// Result of applying an improvement
#[derive(Debug, Clone)]
pub struct ApplicationResult {
    /// Whether application was successful
    pub success: bool,

    /// Path to the modified resource
    pub resource_path: String,

    /// Number of changes applied
    pub changes_applied: usize,

    /// Error message (if any)
    pub error: Option<String>,

    /// Backup of original content (for rollback)
    pub backup: Option<String>,
}

impl ApplicationResult {
    /// Create a successful application result
    pub fn success(resource_path: String, changes_applied: usize, backup: String) -> Self {
        Self {
            success: true,
            resource_path,
            changes_applied,
            error: None,
            backup: Some(backup),
        }
    }

    /// Create a failed application result
    pub fn failure(resource_path: String, error: String) -> Self {
        Self {
            success: false,
            resource_path,
            changes_applied: 0,
            error: Some(error),
            backup: None,
        }
    }
}

/// Trait for applying improvements to resources
pub trait ImprovementApplicator: Send + Sync {
    /// Apply an approved improvement to a target resource
    ///
    /// # Arguments
    ///
    /// * `proposal_id` - ID of the proposal being applied
    /// * `target_resource` - Path to the resource to modify
    /// * `changes` - The changes to apply
    ///
    /// # Returns
    ///
    /// Result containing the application result or an error
    fn apply_improvement(
        &self,
        proposal_id: &str,
        target_resource: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ApplicationResult>;

    /// Validate changes before application
    ///
    /// # Arguments
    ///
    /// * `resource_type` - Type of resource (Boilerplate, Template, Standard)
    /// * `changes` - The changes to validate
    ///
    /// # Returns
    ///
    /// Result containing the validation result or an error
    fn validate_changes(
        &self,
        resource_type: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ValidationResult>;

    /// Rollback a previously applied improvement
    ///
    /// # Arguments
    ///
    /// * `proposal_id` - ID of the proposal to rollback
    /// * `resource_path` - Path to the resource to rollback
    /// * `backup` - Backup of the original content
    ///
    /// # Returns
    ///
    /// Result indicating success or failure
    fn rollback_improvement(
        &self,
        proposal_id: &str,
        resource_path: &str,
        backup: &str,
    ) -> ImprovementProposalResult<()>;

    /// Verify that an improvement was applied correctly
    ///
    /// # Arguments
    ///
    /// * `proposal_id` - ID of the proposal to verify
    /// * `resource_path` - Path to the resource to verify
    ///
    /// # Returns
    ///
    /// Result indicating whether the improvement is correctly applied
    fn verify_application(
        &self,
        proposal_id: &str,
        resource_path: &str,
    ) -> ImprovementProposalResult<bool>;
}

/// Default implementation of ImprovementApplicator
pub struct DefaultImprovementApplicator {
    /// In-memory storage of applied improvements for testing
    applied_improvements: std::sync::Arc<std::sync::Mutex<HashMap<String, String>>>,
}

impl DefaultImprovementApplicator {
    /// Create a new DefaultImprovementApplicator
    pub fn new() -> Self {
        Self {
            applied_improvements: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    /// Validate syntax for a specific resource type
    fn validate_syntax(&self, resource_type: &str, content: &str) -> ValidationResult {
        match resource_type.to_lowercase().as_str() {
            "rust" | "boilerplate" => self.validate_rust_syntax(content),
            "typescript" | "javascript" => self.validate_typescript_syntax(content),
            "python" => self.validate_python_syntax(content),
            "json" | "template" => self.validate_json_syntax(content),
            "yaml" | "standard" => self.validate_yaml_syntax(content),
            _ => ValidationResult::success(),
        }
    }

    /// Validate Rust syntax
    fn validate_rust_syntax(&self, content: &str) -> ValidationResult {
        let mut errors = Vec::new();

        // Check for balanced braces
        let open_braces = content.matches('{').count();
        let close_braces = content.matches('}').count();
        if open_braces != close_braces {
            errors.push(format!(
                "Unbalanced braces: {} open, {} close",
                open_braces, close_braces
            ));
        }

        // Check for balanced brackets
        let open_brackets = content.matches('[').count();
        let close_brackets = content.matches(']').count();
        if open_brackets != close_brackets {
            errors.push(format!(
                "Unbalanced brackets: {} open, {} close",
                open_brackets, close_brackets
            ));
        }

        // Check for balanced parentheses
        let open_parens = content.matches('(').count();
        let close_parens = content.matches(')').count();
        if open_parens != close_parens {
            errors.push(format!(
                "Unbalanced parentheses: {} open, {} close",
                open_parens, close_parens
            ));
        }

        if errors.is_empty() {
            ValidationResult::success()
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Validate TypeScript/JavaScript syntax
    fn validate_typescript_syntax(&self, content: &str) -> ValidationResult {
        let mut errors = Vec::new();

        // Check for balanced braces
        let open_braces = content.matches('{').count();
        let close_braces = content.matches('}').count();
        if open_braces != close_braces {
            errors.push(format!(
                "Unbalanced braces: {} open, {} close",
                open_braces, close_braces
            ));
        }

        // Check for balanced brackets
        let open_brackets = content.matches('[').count();
        let close_brackets = content.matches(']').count();
        if open_brackets != close_brackets {
            errors.push(format!(
                "Unbalanced brackets: {} open, {} close",
                open_brackets, close_brackets
            ));
        }

        // Check for balanced parentheses
        let open_parens = content.matches('(').count();
        let close_parens = content.matches(')').count();
        if open_parens != close_parens {
            errors.push(format!(
                "Unbalanced parentheses: {} open, {} close",
                open_parens, close_parens
            ));
        }

        if errors.is_empty() {
            ValidationResult::success()
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Validate Python syntax
    fn validate_python_syntax(&self, content: &str) -> ValidationResult {
        let mut errors = Vec::new();

        // Check for balanced parentheses
        let open_parens = content.matches('(').count();
        let close_parens = content.matches(')').count();
        if open_parens != close_parens {
            errors.push(format!(
                "Unbalanced parentheses: {} open, {} close",
                open_parens, close_parens
            ));
        }

        // Check for balanced brackets
        let open_brackets = content.matches('[').count();
        let close_brackets = content.matches(']').count();
        if open_brackets != close_brackets {
            errors.push(format!(
                "Unbalanced brackets: {} open, {} close",
                open_brackets, close_brackets
            ));
        }

        // Check for balanced braces
        let open_braces = content.matches('{').count();
        let close_braces = content.matches('}').count();
        if open_braces != close_braces {
            errors.push(format!(
                "Unbalanced braces: {} open, {} close",
                open_braces, close_braces
            ));
        }

        if errors.is_empty() {
            ValidationResult::success()
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Validate JSON syntax
    fn validate_json_syntax(&self, content: &str) -> ValidationResult {
        match serde_json::from_str::<serde_json::Value>(content) {
            Ok(_) => ValidationResult::success(),
            Err(e) => ValidationResult::failure(vec![format!("Invalid JSON: {}", e)]),
        }
    }

    /// Validate YAML syntax
    fn validate_yaml_syntax(&self, content: &str) -> ValidationResult {
        // Basic YAML validation - check for common issues
        let mut errors = Vec::new();

        // Check for unmatched quotes
        let single_quotes = content.matches('\'').count();
        if single_quotes % 2 != 0 {
            errors.push("Unmatched single quotes".to_string());
        }

        let double_quotes = content.matches('"').count();
        if double_quotes % 2 != 0 {
            errors.push("Unmatched double quotes".to_string());
        }

        if errors.is_empty() {
            ValidationResult::success()
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Validate schema for templates and standards
    fn validate_schema(&self, resource_type: &str, content: &str) -> ValidationResult {
        match resource_type.to_lowercase().as_str() {
            "template" => {
                // Check for required template markers
                if !content.contains("{{") || !content.contains("}}") {
                    return ValidationResult::success().with_warning(
                        "Template does not contain template markers ({{...}})".to_string(),
                    );
                }
                ValidationResult::success()
            }
            "standard" => {
                // Check for required standard markers
                if content.is_empty() {
                    return ValidationResult::failure(vec!["Standard cannot be empty".to_string()]);
                }
                ValidationResult::success()
            }
            _ => ValidationResult::success(),
        }
    }
}

impl Default for DefaultImprovementApplicator {
    fn default() -> Self {
        Self::new()
    }
}

impl ImprovementApplicator for DefaultImprovementApplicator {
    fn apply_improvement(
        &self,
        proposal_id: &str,
        target_resource: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ApplicationResult> {
        // Validate proposal ID
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Proposal ID cannot be empty",
            ));
        }

        // Validate target resource
        if target_resource.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Target resource path cannot be empty",
            ));
        }

        // Validate changes
        if changes.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Changes cannot be empty",
            ));
        }

        // Validate changes are not just whitespace
        if changes.trim().is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Changes cannot be empty or whitespace-only",
            ));
        }

        // Determine resource type from path and file extension
        let resource_type = if target_resource.contains("boilerplate") {
            if target_resource.ends_with(".rs") {
                "rust"
            } else if target_resource.ends_with(".ts") || target_resource.ends_with(".tsx") {
                "typescript"
            } else if target_resource.ends_with(".py") {
                "python"
            } else {
                "boilerplate"
            }
        } else if target_resource.contains("template") {
            if target_resource.ends_with(".json") {
                "json"
            } else if target_resource.ends_with(".ts") || target_resource.ends_with(".tsx") {
                "typescript"
            } else if target_resource.ends_with(".rs") {
                "rust"
            } else if target_resource.ends_with(".py") {
                "python"
            } else {
                "template"
            }
        } else if target_resource.contains("standard") {
            if target_resource.ends_with(".yaml") || target_resource.ends_with(".yml") {
                "yaml"
            } else {
                "standard"
            }
        } else if target_resource.ends_with(".json") {
            "json"
        } else if target_resource.ends_with(".ts") || target_resource.ends_with(".tsx") {
            "typescript"
        } else if target_resource.ends_with(".rs") {
            "rust"
        } else if target_resource.ends_with(".py") {
            "python"
        } else {
            "unknown"
        };

        // Validate changes before application
        let validation = self.validate_changes(resource_type, changes)?;
        if !validation.is_valid {
            return Ok(ApplicationResult::failure(
                target_resource.to_string(),
                format!("Validation failed: {}", validation.errors.join(", ")),
            ));
        }

        // Create backup of original content (simulated)
        let backup = format!("backup_of_{}", target_resource);

        // Store the applied improvement
        let mut improvements = self
            .applied_improvements
            .lock()
            .map_err(|e| ImprovementProposalError::application_error(format!("Lock error: {}", e)))?;

        let key = format!("{}:{}", proposal_id, target_resource);
        improvements.insert(key, changes.to_string());

        // Return success
        Ok(ApplicationResult::success(
            target_resource.to_string(),
            1,
            backup,
        ))
    }

    fn validate_changes(
        &self,
        resource_type: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ValidationResult> {
        if changes.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Changes cannot be empty",
            ));
        }

        // Validate syntax
        let syntax_result = self.validate_syntax(resource_type, changes);
        if !syntax_result.is_valid {
            return Ok(syntax_result);
        }

        // Validate schema
        let schema_result = self.validate_schema(resource_type, changes);
        if !schema_result.is_valid {
            return Ok(schema_result);
        }

        Ok(ValidationResult::success())
    }

    fn rollback_improvement(
        &self,
        proposal_id: &str,
        resource_path: &str,
        backup: &str,
    ) -> ImprovementProposalResult<()> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Proposal ID cannot be empty",
            ));
        }

        if resource_path.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Resource path cannot be empty",
            ));
        }

        if backup.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Backup cannot be empty",
            ));
        }

        // Remove the applied improvement with error recovery
        let mut improvements = self
            .applied_improvements
            .lock()
            .map_err(|e| {
                ImprovementProposalError::application_error(format!(
                    "Failed to acquire lock for rollback: {}",
                    e
                ))
            })?;

        let key = format!("{}:{}", proposal_id, resource_path);
        
        // Check if improvement exists before removing
        if !improvements.contains_key(&key) {
            return Err(ImprovementProposalError::application_error(format!(
                "No improvement found for proposal {} on resource {}",
                proposal_id, resource_path
            )));
        }

        improvements.remove(&key);

        Ok(())
    }

    fn verify_application(
        &self,
        proposal_id: &str,
        resource_path: &str,
    ) -> ImprovementProposalResult<bool> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Proposal ID cannot be empty",
            ));
        }

        if resource_path.is_empty() {
            return Err(ImprovementProposalError::application_error(
                "Resource path cannot be empty",
            ));
        }

        // Check if the improvement was applied
        let improvements = self
            .applied_improvements
            .lock()
            .map_err(|e| ImprovementProposalError::application_error(format!("Lock error: {}", e)))?;

        let key = format!("{}:{}", proposal_id, resource_path);
        Ok(improvements.contains_key(&key))
    }
}

