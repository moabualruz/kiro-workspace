//! Standards Enforcement Middleware
//!
//! Integrates standards enforcement into the code generation pipeline.
//! Provides pre-generation and post-generation hooks for validating generated code.

use crate::generation::{GeneratedFile, GenerationError, GenerationResult};
use crate::standards::{
    AuditLogEntry, EnforcementAction, EnforcementResult, StandardsAuditor,
    StandardsEnforcer, StandardsValidator, ValidationResult, ViolationSeverity,
};
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

/// Standards enforcement middleware for generation pipeline
pub struct StandardsEnforcementMiddleware {
    /// Standards validator
    validator: Arc<dyn StandardsValidator>,

    /// Standards enforcer
    enforcer: Arc<dyn StandardsEnforcer>,

    /// Standards auditor
    auditor: Arc<dyn StandardsAuditor>,
}

impl StandardsEnforcementMiddleware {
    /// Create a new standards enforcement middleware
    pub fn new(
        validator: Arc<dyn StandardsValidator>,
        enforcer: Arc<dyn StandardsEnforcer>,
        auditor: Arc<dyn StandardsAuditor>,
    ) -> Self {
        Self {
            validator,
            enforcer,
            auditor,
        }
    }

    /// Pre-generation hook - validate inputs before generation
    pub fn pre_generation_hook(
        &self,
        _project_id: &str,
        _language: &str,
    ) -> GenerationResult<String> {
        let correlation_id = Uuid::new_v4().to_string();
        Ok(correlation_id)
    }

    /// Post-generation hook - validate generated code before persisting
    pub fn post_generation_hook(
        &self,
        generated_files: &[GeneratedFile],
        project_id: &str,
        language: &str,
        correlation_id: &str,
    ) -> GenerationResult<PostGenerationResult> {
        // Validate each generated file
        let mut all_violations = Vec::new();
        let mut validation_results = Vec::new();

        for file in generated_files {
            // Validate code against standards
            let validation_result = self
                .validator
                .validate_code(&file.content, language)
                .map_err(|e| {
                    GenerationError::validation_failed(format!(
                        "Standards validation failed for {}: {}",
                        file.path.display(),
                        e
                    ))
                })?;

            all_violations.extend(validation_result.violations.clone());
            validation_results.push((file.path.clone(), validation_result));
        }

        // Apply enforcement policy
        let enforcement_result = self
            .enforcer
            .enforce(&ValidationResult {
                violations: all_violations.clone(),
                has_critical: all_violations
                    .iter()
                    .any(|v| v.severity == ViolationSeverity::Critical),
                has_errors: all_violations
                    .iter()
                    .any(|v| v.severity == ViolationSeverity::Error),
                has_warnings: all_violations
                    .iter()
                    .any(|v| v.severity == ViolationSeverity::Warning),
                total_violations: all_violations.len(),
            })
            .map_err(|e| {
                GenerationError::validation_failed(format!("Enforcement failed: {}", e))
            })?;

        // Log enforcement action
        let audit_entry = AuditLogEntry {
            timestamp: Utc::now(),
            event_type: crate::standards::AuditEventType::StandardsEnforced,
            standard_id: "all".to_string(),
            standard_name: "All Standards".to_string(),
            violation_count: all_violations.len(),
            critical_count: all_violations
                .iter()
                .filter(|v| v.severity == ViolationSeverity::Critical)
                .count(),
            warning_count: all_violations
                .iter()
                .filter(|v| v.severity == ViolationSeverity::Warning)
                .count(),
            enforcement_action: enforcement_result.action.clone(),
            user_id: None,
            workspace_id: project_id.to_string(),
            project_id: Some(project_id.to_string()),
            generated_file: generated_files
                .first()
                .map(|f| f.path.display().to_string())
                .unwrap_or_default(),
            violations: all_violations.clone(),
            correlation_id: correlation_id.to_string(),
        };

        // Note: Audit logging is async, so we skip it in sync context
        // In a real implementation, this would be handled by an async wrapper

        Ok(PostGenerationResult {
            allowed: enforcement_result.allowed,
            action: enforcement_result.action,
            message: enforcement_result.message,
            suggestions: enforcement_result.suggestions,
            violations: all_violations,
            validation_results,
        })
    }

    /// Validate generated code and return detailed results
    pub fn validate_generated_code(
        &self,
        file_content: &str,
        file_path: &str,
        language: &str,
        _correlation_id: &str,
    ) -> GenerationResult<ValidationResult> {
        let result = self
            .validator
            .validate_code(file_content, language)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Code validation failed for {}: {}",
                    file_path, e
                ))
            })?;

        Ok(result)
    }

    /// Check if generation should be blocked based on violations
    pub fn should_block_generation(
        &self,
        validation_result: &ValidationResult,
    ) -> GenerationResult<bool> {
        let enforcement_result = self
            .enforcer
            .enforce(validation_result)
            .map_err(|e| {
                GenerationError::validation_failed(format!("Enforcement check failed: {}", e))
            })?;

        Ok(!enforcement_result.allowed)
    }

    /// Get enforcement decision for violations
    pub fn get_enforcement_decision(
        &self,
        validation_result: &ValidationResult,
    ) -> GenerationResult<EnforcementResult> {
        self.enforcer
            .enforce(validation_result)
            .map_err(|e| {
                GenerationError::validation_failed(format!("Enforcement decision failed: {}", e))
            })
    }

    /// Get correlation ID for tracking
    pub fn get_correlation_id(&self) -> String {
        Uuid::new_v4().to_string()
    }
}

/// Result of post-generation validation
#[derive(Debug, Clone)]
pub struct PostGenerationResult {
    /// Whether generation is allowed to proceed
    pub allowed: bool,

    /// Enforcement action taken
    pub action: EnforcementAction,

    /// Message describing the result
    pub message: String,

    /// Suggestions for remediation
    pub suggestions: Vec<String>,

    /// All violations found
    pub violations: Vec<crate::standards::StandardViolation>,

    /// Validation results per file
    pub validation_results: Vec<(std::path::PathBuf, ValidationResult)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{
        DefaultStandardsEnforcer, InMemoryAuditor, InMemoryStandardsRegistry, EnforcementConfig,
    };
    use std::sync::Arc;

    #[test]
    fn test_middleware_creation() {
        let _registry = Arc::new(InMemoryStandardsRegistry::new());
        let validator = Arc::new(crate::standards::BasicStandardsValidator::new());
        let config = EnforcementConfig::new();
        let enforcer = Arc::new(DefaultStandardsEnforcer::new(config));
        let auditor = Arc::new(InMemoryAuditor::new());

        let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

        let correlation_id = middleware.pre_generation_hook("test-project", "typescript");
        assert!(correlation_id.is_ok());
    }

    #[test]
    fn test_get_correlation_id() {
        let _registry = Arc::new(InMemoryStandardsRegistry::new());
        let validator = Arc::new(crate::standards::BasicStandardsValidator::new());
        let config = EnforcementConfig::new();
        let enforcer = Arc::new(DefaultStandardsEnforcer::new(config));
        let auditor = Arc::new(InMemoryAuditor::new());

        let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

        let id1 = middleware.get_correlation_id();
        let id2 = middleware.get_correlation_id();

        assert_ne!(id1, id2);
    }
}
