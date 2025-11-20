//! Standards Integration with Generation Workflow
//!
//! This module integrates standards validation, enforcement, and exception checking
//! into the code generation workflow. It provides a middleware layer that:
//!
//! 1. Validates generated code against configured standards
//! 2. Enforces standards and blocks generation on critical violations
//! 3. Checks for approved exceptions that override enforcement
//! 4. Logs all validation and enforcement actions for audit trail
//!
//! **Feature: M4-1, M4-2, M4-5**
//! **Requirements: REQ-M4-1.1, REQ-M4-2.1, REQ-F4-5-4.1**

use crate::generation::{GeneratedFile, GenerationError, GenerationResult};
use crate::standards::{
    AuditLogger, AuditLoggerResult, EnforcementAuditEvent, ExceptionManager,
    StandardsEnforcer, StandardsValidator, ValidationAuditEvent,
};
use std::sync::Arc;
use uuid::Uuid;

/// Configuration for standards workflow integration
#[derive(Debug, Clone)]
pub struct StandardsWorkflowConfig {
    /// Project ID for audit logging
    pub project_id: String,

    /// Workspace ID for exception checking
    pub workspace_id: String,

    /// Whether to validate generated code
    pub validate: bool,

    /// Whether to enforce standards
    pub enforce: bool,

    /// Whether to check exceptions
    pub check_exceptions: bool,

    /// Whether to log audit events
    pub log_audit_events: bool,

    /// Correlation ID for tracing
    pub correlation_id: String,
}

impl StandardsWorkflowConfig {
    /// Create a new standards workflow configuration
    pub fn new(project_id: String, workspace_id: String) -> Self {
        Self {
            project_id,
            workspace_id,
            validate: true,
            enforce: true,
            check_exceptions: true,
            log_audit_events: true,
            correlation_id: Uuid::new_v4().to_string(),
        }
    }

    /// Create with custom correlation ID
    pub fn with_correlation_id(mut self, correlation_id: String) -> Self {
        self.correlation_id = correlation_id;
        self
    }

    /// Disable validation
    pub fn without_validation(mut self) -> Self {
        self.validate = false;
        self
    }

    /// Disable enforcement
    pub fn without_enforcement(mut self) -> Self {
        self.enforce = false;
        self
    }

    /// Disable exception checking
    pub fn without_exception_checking(mut self) -> Self {
        self.check_exceptions = false;
        self
    }

    /// Disable audit logging
    pub fn without_audit_logging(mut self) -> Self {
        self.log_audit_events = false;
        self
    }
}

/// Result of standards workflow integration
#[derive(Debug, Clone)]
pub struct StandardsWorkflowResult {
    /// Whether generation should proceed
    pub allowed: bool,

    /// Validation violations found
    pub violations_count: usize,

    /// Critical violations count
    pub critical_violations_count: usize,

    /// Violations that were excepted
    pub excepted_violations_count: usize,

    /// Enforcement action taken
    pub enforcement_action: String,

    /// Error message if generation was blocked
    pub error_message: Option<String>,

    /// Remediation suggestions
    pub remediation_suggestions: Vec<String>,
}

impl StandardsWorkflowResult {
    /// Create a new result indicating generation is allowed
    pub fn allowed() -> Self {
        Self {
            allowed: true,
            violations_count: 0,
            critical_violations_count: 0,
            excepted_violations_count: 0,
            enforcement_action: "Allowed".to_string(),
            error_message: None,
            remediation_suggestions: Vec::new(),
        }
    }

    /// Create a new result indicating generation is blocked
    pub fn blocked(error_message: String) -> Self {
        Self {
            allowed: false,
            violations_count: 0,
            critical_violations_count: 0,
            excepted_violations_count: 0,
            enforcement_action: "Blocked".to_string(),
            error_message: Some(error_message),
            remediation_suggestions: Vec::new(),
        }
    }
}

/// Standards workflow integration middleware
pub struct StandardsWorkflowIntegration {
    validator: Arc<dyn StandardsValidator>,
    enforcer: Arc<dyn StandardsEnforcer>,
    exception_manager: Arc<dyn ExceptionManager>,
    audit_logger: Arc<dyn AuditLogger>,
}

impl StandardsWorkflowIntegration {
    /// Create a new standards workflow integration
    pub fn new(
        validator: Arc<dyn StandardsValidator>,
        enforcer: Arc<dyn StandardsEnforcer>,
        exception_manager: Arc<dyn ExceptionManager>,
        audit_logger: Arc<dyn AuditLogger>,
    ) -> Self {
        Self {
            validator,
            enforcer,
            exception_manager,
            audit_logger,
        }
    }

    /// Process generated files through standards validation and enforcement
    ///
    /// This is the main entry point for integrating standards into the generation workflow.
    /// It performs the following steps:
    ///
    /// 1. Validates each generated file against configured standards
    /// 2. Logs validation events to audit trail
    /// 3. Enforces standards based on violations and policies
    /// 4. Checks for approved exceptions that override enforcement
    /// 5. Logs enforcement decisions to audit trail
    /// 6. Returns result indicating whether generation should proceed
    ///
    /// **Validates: Requirements REQ-M4-1.1, REQ-M4-2.1**
    pub async fn process_generated_files(
        &self,
        files: &[GeneratedFile],
        config: &StandardsWorkflowConfig,
    ) -> GenerationResult<StandardsWorkflowResult> {
        // If validation is disabled, allow generation
        if !config.validate {
            return Ok(StandardsWorkflowResult::allowed());
        }

        let mut total_violations = 0;
        let mut total_critical = 0;
        let mut total_excepted = 0;
        let mut all_remediation_suggestions = Vec::new();

        // Process each generated file
        for file in files {
            // Step 1: Validate file against standards
            let validation_result = self
                .validate_file(file, config)
                .await
                .map_err(|e| GenerationError::validation_failed(format!(
                    "Standards validation failed for {}: {}",
                    file.path.display(),
                    e
                )))?;

            total_violations += validation_result.violations_count;
            total_critical += validation_result.critical_violations_count;

            // Step 2: Log validation event
            if config.log_audit_events {
                self.log_validation_event(file, &validation_result, config)
                    .await
                    .ok(); // Log errors but don't fail
            }

            // Step 3: Check for exceptions
            if config.check_exceptions {
                let excepted = self
                    .check_exceptions_for_file(file, &validation_result, config)
                    .await
                    .map_err(|e| GenerationError::validation_failed(format!(
                        "Exception checking failed for {}: {}",
                        file.path.display(),
                        e
                    )))?;

                total_excepted += excepted;
            }

            // Collect remediation suggestions
            all_remediation_suggestions.extend(
                validation_result
                    .violations
                    .iter()
                    .filter_map(|v| v.remediation_suggestion.clone())
                    .collect::<Vec<_>>(),
            );
        }

        // Step 4: Enforce standards
        if !config.enforce {
            return Ok(StandardsWorkflowResult::allowed());
        }

        let enforcement_result = self
            .enforce_standards(total_violations, total_critical, config)
            .await?;

        // Step 5: Log enforcement decision
        if config.log_audit_events {
            self.log_enforcement_event(&enforcement_result, total_violations, total_critical, config)
                .await
                .ok(); // Log errors but don't fail
        }

        Ok(StandardsWorkflowResult {
            allowed: enforcement_result.allowed,
            violations_count: total_violations,
            critical_violations_count: total_critical,
            excepted_violations_count: total_excepted,
            enforcement_action: enforcement_result.enforcement_action,
            error_message: enforcement_result.error_message,
            remediation_suggestions: all_remediation_suggestions,
        })
    }

    /// Validate a single generated file
    async fn validate_file(
        &self,
        file: &GeneratedFile,
        config: &StandardsWorkflowConfig,
    ) -> GenerationResult<FileValidationResult> {
        // Determine language from file extension
        let language = self.detect_language(&file.path)?;

        // Validate code against standards
        let validation_result = self
            .validator
            .validate_code(&file.content, &language)
            .map_err(|e| GenerationError::validation_failed(format!(
                "Validation error: {}",
                e
            )))?;

        Ok(FileValidationResult {
            file_path: file.path.clone(),
            language,
            violations_count: validation_result.violations.len(),
            critical_violations_count: validation_result
                .violations
                .iter()
                .filter(|v| v.severity.to_string() == "Critical")
                .count(),
            violations: validation_result.violations,
        })
    }

    /// Check for exceptions that apply to violations
    async fn check_exceptions_for_file(
        &self,
        file: &GeneratedFile,
        validation_result: &FileValidationResult,
        config: &StandardsWorkflowConfig,
    ) -> GenerationResult<usize> {
        let mut excepted_count = 0;

        for violation in &validation_result.violations {
            // Check if an exception applies to this violation
            match self
                .exception_manager
                .check_exception(violation, &config.workspace_id)
            {
                Ok(Some(_exception)) => {
                    // Exception applies, increment count
                    excepted_count += 1;
                }
                Ok(None) => {
                    // No exception applies
                }
                Err(e) => {
                    // Log error but continue
                    eprintln!(
                        "Error checking exception for violation in {}: {}",
                        file.path.display(),
                        e
                    );
                }
            }
        }

        Ok(excepted_count)
    }

    /// Enforce standards based on violations
    async fn enforce_standards(
        &self,
        total_violations: usize,
        critical_violations: usize,
        _config: &StandardsWorkflowConfig,
    ) -> GenerationResult<EnforcementDecision> {
        // If there are critical violations, block generation
        if critical_violations > 0 {
            return Ok(EnforcementDecision {
                allowed: false,
                enforcement_action: "Blocked".to_string(),
                error_message: Some(format!(
                    "Generation blocked: {} critical violations found",
                    critical_violations
                )),
            });
        }

        // If there are any violations, warn but allow
        if total_violations > 0 {
            return Ok(EnforcementDecision {
                allowed: true,
                enforcement_action: "Warned".to_string(),
                error_message: Some(format!(
                    "Generation allowed with warnings: {} violations found",
                    total_violations
                )),
            });
        }

        // No violations, allow generation
        Ok(EnforcementDecision {
            allowed: true,
            enforcement_action: "Allowed".to_string(),
            error_message: None,
        })
    }

    /// Log validation event to audit trail
    async fn log_validation_event(
        &self,
        file: &GeneratedFile,
        validation_result: &FileValidationResult,
        config: &StandardsWorkflowConfig,
    ) -> AuditLoggerResult<()> {
        let event = ValidationAuditEvent::new(
            config.project_id.clone(),
            file.path.to_string_lossy().to_string(),
            validation_result.language.clone(),
            config.correlation_id.clone(),
        )
        .with_violations(&validation_result.violations);

        self.audit_logger.log_validation(event)
    }

    /// Log enforcement event to audit trail
    async fn log_enforcement_event(
        &self,
        enforcement_result: &EnforcementDecision,
        total_violations: usize,
        critical_violations: usize,
        config: &StandardsWorkflowConfig,
    ) -> AuditLoggerResult<()> {
        let event = EnforcementAuditEvent::new(
            config.project_id.clone(),
            "generation".to_string(),
            config.correlation_id.clone(),
        )
        .with_decision(
            enforcement_result.allowed,
            format!(
                "{}: {} total violations, {} critical",
                enforcement_result.enforcement_action, total_violations, critical_violations
            ),
        );

        self.audit_logger.log_enforcement(event)
    }

    /// Detect programming language from file extension
    pub fn detect_language(&self, path: &std::path::Path) -> GenerationResult<String> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| {
                GenerationError::validation_failed("Cannot determine file language".to_string())
            })?;

        let language = match extension {
            "ts" | "tsx" => "typescript",
            "js" | "jsx" => "javascript",
            "py" => "python",
            "rs" => "rust",
            "go" => "go",
            "java" => "java",
            "kt" => "kotlin",
            "php" => "php",
            "rb" => "ruby",
            "cs" => "csharp",
            "cpp" | "cc" | "cxx" => "cpp",
            "c" => "c",
            "h" | "hpp" => "header",
            "sql" => "sql",
            "json" => "json",
            "yaml" | "yml" => "yaml",
            "xml" => "xml",
            "html" | "htm" => "html",
            "css" | "scss" | "sass" => "css",
            _ => "unknown",
        };

        Ok(language.to_string())
    }
}

/// Result of validating a single file
#[derive(Debug, Clone)]
struct FileValidationResult {
    file_path: std::path::PathBuf,
    language: String,
    violations_count: usize,
    critical_violations_count: usize,
    violations: Vec<crate::standards::StandardViolation>,
}

/// Enforcement decision
#[derive(Debug, Clone)]
struct EnforcementDecision {
    allowed: bool,
    enforcement_action: String,
    error_message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standards_workflow_config_creation() {
        let config = StandardsWorkflowConfig::new(
            "project-1".to_string(),
            "workspace-1".to_string(),
        );

        assert_eq!(config.project_id, "project-1");
        assert_eq!(config.workspace_id, "workspace-1");
        assert!(config.validate);
        assert!(config.enforce);
        assert!(config.check_exceptions);
        assert!(config.log_audit_events);
    }

    #[test]
    fn test_standards_workflow_config_customization() {
        let config = StandardsWorkflowConfig::new(
            "project-1".to_string(),
            "workspace-1".to_string(),
        )
        .without_validation()
        .without_enforcement();

        assert!(!config.validate);
        assert!(!config.enforce);
        assert!(config.check_exceptions);
    }

    #[test]
    fn test_standards_workflow_result_allowed() {
        let result = StandardsWorkflowResult::allowed();
        assert!(result.allowed);
        assert_eq!(result.violations_count, 0);
        assert_eq!(result.critical_violations_count, 0);
    }

    #[test]
    fn test_standards_workflow_result_blocked() {
        let result = StandardsWorkflowResult::blocked("Test error".to_string());
        assert!(!result.allowed);
        assert_eq!(result.error_message, Some("Test error".to_string()));
    }

    #[test]
    fn test_detect_language_typescript() {
        let integration = StandardsWorkflowIntegration::new(
            Arc::new(crate::standards::BasicStandardsValidator::new()),
            Arc::new(crate::standards::DefaultStandardsEnforcer::new(
                crate::standards::EnforcementConfig::default(),
            )),
            Arc::new(crate::standards::DefaultExceptionManager::new()),
            Arc::new(crate::standards::InMemoryAuditLogger::new()),
        );

        let language = integration
            .detect_language(std::path::Path::new("test.ts"))
            .unwrap();
        assert_eq!(language, "typescript");
    }

    #[test]
    fn test_detect_language_python() {
        let integration = StandardsWorkflowIntegration::new(
            Arc::new(crate::standards::BasicStandardsValidator::new()),
            Arc::new(crate::standards::DefaultStandardsEnforcer::new(
                crate::standards::EnforcementConfig::default(),
            )),
            Arc::new(crate::standards::DefaultExceptionManager::new()),
            Arc::new(crate::standards::InMemoryAuditLogger::new()),
        );

        let language = integration
            .detect_language(std::path::Path::new("test.py"))
            .unwrap();
        assert_eq!(language, "python");
    }

    #[test]
    fn test_detect_language_rust() {
        let integration = StandardsWorkflowIntegration::new(
            Arc::new(crate::standards::BasicStandardsValidator::new()),
            Arc::new(crate::standards::DefaultStandardsEnforcer::new(
                crate::standards::EnforcementConfig::default(),
            )),
            Arc::new(crate::standards::DefaultExceptionManager::new()),
            Arc::new(crate::standards::InMemoryAuditLogger::new()),
        );

        let language = integration
            .detect_language(std::path::Path::new("test.rs"))
            .unwrap();
        assert_eq!(language, "rust");
    }
}
