//! Integration tests for Standards Workflow Integration
//!
//! Tests the integration of standards validation, enforcement, and exception checking
//! into the code generation workflow.
//!
//! **Feature: M4-1, M4-2, M4-5**
//! **Requirements: REQ-M4-1.1, REQ-M4-2.1, REQ-F4-5-4.1**

#[cfg(test)]
mod standards_workflow_integration_tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    // Mock implementations for testing
    struct MockValidator;
    struct MockEnforcer;
    struct MockExceptionManager;
    struct MockAuditLogger;

    impl workspace_tools::standards::StandardsValidator for MockValidator {
        fn validate_code(
            &self,
            _code: &str,
            _language: &str,
        ) -> workspace_tools::standards::StandardsEnforcementResult<
            workspace_tools::standards::ValidationResult,
        > {
            Ok(workspace_tools::standards::ValidationResult {
                violations: vec![],
                has_critical: false,
                has_errors: false,
                has_warnings: false,
                total_violations: 0,
            })
        }

        fn validate_against_standard(
            &self,
            _code: &str,
            _standard: &workspace_tools::standards::StandardDefinition,
        ) -> workspace_tools::standards::StandardsEnforcementResult<
            Vec<workspace_tools::standards::StandardViolation>,
        > {
            Ok(vec![])
        }

        fn validate_rule(
            &self,
            _code: &str,
            _standard_id: &str,
            _standard_name: &str,
            _rule: &workspace_tools::standards::StandardRuleDefinition,
        ) -> workspace_tools::standards::StandardsEnforcementResult<
            Vec<workspace_tools::standards::StandardViolation>,
        > {
            Ok(vec![])
        }
    }

    impl workspace_tools::standards::StandardsEnforcer for MockEnforcer {
        fn enforce(
            &self,
            _validation_result: &workspace_tools::standards::ValidationResult,
        ) -> workspace_tools::standards::StandardsEnforcementResult<
            workspace_tools::standards::EnforcementResult,
        > {
            Ok(workspace_tools::standards::EnforcementResult::allowed(
                "No violations".to_string(),
            ))
        }

        fn enforce_with_exceptions(
            &self,
            _validation_result: &workspace_tools::standards::ValidationResult,
            _workspace_id: &str,
        ) -> workspace_tools::standards::StandardsEnforcementResult<
            workspace_tools::standards::EnforcementResult,
        > {
            Ok(workspace_tools::standards::EnforcementResult::allowed(
                "No violations".to_string(),
            ))
        }

        fn should_block(
            &self,
            _violations: &[workspace_tools::standards::StandardViolation],
        ) -> bool {
            false
        }

        fn generate_error_message(
            &self,
            _violations: &[workspace_tools::standards::StandardViolation],
        ) -> String {
            "No violations".to_string()
        }

        fn generate_error_message_with_exceptions(
            &self,
            _violations: &[workspace_tools::standards::StandardViolation],
            _exceptions: &[(
                workspace_tools::standards::StandardViolation,
                workspace_tools::standards::ApprovedExceptionRecord,
            )],
        ) -> String {
            "No violations".to_string()
        }

        fn generate_remediation_suggestions(
            &self,
            _violations: &[workspace_tools::standards::StandardViolation],
        ) -> Vec<String> {
            vec![]
        }
    }

    impl workspace_tools::standards::ExceptionManager for MockExceptionManager {
        fn request_exception(
            &self,
            _request: workspace_tools::standards::exception_management::CreateExceptionRequest,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            workspace_tools::standards::ExceptionRequest,
        > {
            Err(
                workspace_tools::standards::ExceptionManagementError::ValidationError(
                    "Not implemented".to_string(),
                ),
            )
        }

        fn list_pending_exceptions(
            &self,
            _workspace_id: &str,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            Vec<workspace_tools::standards::ExceptionRequest>,
        > {
            Ok(vec![])
        }

        fn approve_exception(
            &self,
            _request_id: &str,
            _approver_id: &str,
            _notes: Option<String>,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            workspace_tools::standards::ApprovedExceptionRecord,
        > {
            Err(
                workspace_tools::standards::ExceptionManagementError::ValidationError(
                    "Not implemented".to_string(),
                ),
            )
        }

        fn reject_exception(
            &self,
            _request_id: &str,
            _approver_id: &str,
            _reason: String,
        ) -> workspace_tools::standards::ExceptionManagementResult<()> {
            Err(
                workspace_tools::standards::ExceptionManagementError::ValidationError(
                    "Not implemented".to_string(),
                ),
            )
        }

        fn request_modifications(
            &self,
            _request_id: &str,
            _approver_id: &str,
            _feedback: String,
        ) -> workspace_tools::standards::ExceptionManagementResult<()> {
            Err(
                workspace_tools::standards::ExceptionManagementError::ValidationError(
                    "Not implemented".to_string(),
                ),
            )
        }

        fn check_exception(
            &self,
            _violation: &workspace_tools::standards::StandardViolation,
            _workspace_id: &str,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            Option<workspace_tools::standards::ApprovedExceptionRecord>,
        > {
            Ok(None)
        }

        fn list_active_exceptions(
            &self,
            _workspace_id: &str,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            Vec<workspace_tools::standards::ApprovedExceptionRecord>,
        > {
            Ok(vec![])
        }

        fn report_exception_usage(
            &self,
            _workspace_id: &str,
            _filters: Option<workspace_tools::standards::exception_management::ExceptionQuery>,
        ) -> workspace_tools::standards::ExceptionManagementResult<String> {
            Ok("No exceptions".to_string())
        }

        fn revoke_exception(
            &self,
            _exception_id: &str,
            _reason: String,
        ) -> workspace_tools::standards::ExceptionManagementResult<()> {
            Err(
                workspace_tools::standards::ExceptionManagementError::ValidationError(
                    "Not implemented".to_string(),
                ),
            )
        }

        fn get_exception(
            &self,
            _exception_id: &str,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            Option<workspace_tools::standards::ApprovedExceptionRecord>,
        > {
            Ok(None)
        }

        fn get_request(
            &self,
            _request_id: &str,
        ) -> workspace_tools::standards::ExceptionManagementResult<
            Option<workspace_tools::standards::ExceptionRequest>,
        > {
            Ok(None)
        }
    }

    impl workspace_tools::standards::AuditLogger for MockAuditLogger {
        fn log_validation(
            &self,
            _event: workspace_tools::standards::ValidationAuditEvent,
        ) -> workspace_tools::standards::AuditLoggerResult<()> {
            Ok(())
        }

        fn log_enforcement(
            &self,
            _event: workspace_tools::standards::EnforcementAuditEvent,
        ) -> workspace_tools::standards::AuditLoggerResult<()> {
            Ok(())
        }

        fn query_validation_events(
            &self,
            _filters: &workspace_tools::standards::AuditFilters,
        ) -> workspace_tools::standards::AuditLoggerResult<
            Vec<workspace_tools::standards::ValidationAuditEvent>,
        > {
            Ok(vec![])
        }

        fn query_enforcement_events(
            &self,
            _filters: &workspace_tools::standards::AuditFilters,
        ) -> workspace_tools::standards::AuditLoggerResult<
            Vec<workspace_tools::standards::EnforcementAuditEvent>,
        > {
            Ok(vec![])
        }

        fn get_correlation_events(
            &self,
            correlation_id: &str,
        ) -> workspace_tools::standards::AuditLoggerResult<
            workspace_tools::standards::CorrelationEvents,
        > {
            Ok(workspace_tools::standards::CorrelationEvents::new(
                correlation_id.to_string(),
            ))
        }

        fn get_statistics(
            &self,
            _filters: &workspace_tools::standards::AuditFilters,
        ) -> workspace_tools::standards::AuditLoggerResult<
            workspace_tools::standards::AuditStatistics,
        > {
            Ok(workspace_tools::standards::AuditStatistics::new())
        }
    }

    #[test]
    fn test_standards_workflow_config_creation() {
        let config = workspace_tools::generation::StandardsWorkflowConfig::new(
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
        let config = workspace_tools::generation::StandardsWorkflowConfig::new(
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
        let result = workspace_tools::generation::StandardsWorkflowResult::allowed();
        assert!(result.allowed);
        assert_eq!(result.violations_count, 0);
        assert_eq!(result.critical_violations_count, 0);
    }

    #[test]
    fn test_standards_workflow_result_blocked() {
        let result =
            workspace_tools::generation::StandardsWorkflowResult::blocked("Test error".to_string());
        assert!(!result.allowed);
        assert_eq!(result.error_message, Some("Test error".to_string()));
    }

    #[tokio::test]
    async fn test_process_generated_files_with_no_violations() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        let config = workspace_tools::generation::StandardsWorkflowConfig::new(
            "project-1".to_string(),
            "workspace-1".to_string(),
        );

        let files = vec![workspace_tools::generation::GeneratedFile {
            path: PathBuf::from("src/main.ts"),
            content: "console.log('hello');".to_string(),
            source_template: "template-1".to_string(),
            source_boilerplate: None,
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            was_modified: false,
        }];

        let result = integration.process_generated_files(&files, &config).await;

        assert!(result.is_ok());
        let workflow_result = result.unwrap();
        assert!(workflow_result.allowed);
        assert_eq!(workflow_result.violations_count, 0);
    }

    #[tokio::test]
    async fn test_process_generated_files_with_validation_disabled() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        let config = workspace_tools::generation::StandardsWorkflowConfig::new(
            "project-1".to_string(),
            "workspace-1".to_string(),
        )
        .without_validation();

        let files = vec![workspace_tools::generation::GeneratedFile {
            path: PathBuf::from("src/main.ts"),
            content: "console.log('hello');".to_string(),
            source_template: "template-1".to_string(),
            source_boilerplate: None,
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            was_modified: false,
        }];

        let result = integration.process_generated_files(&files, &config).await;

        assert!(result.is_ok());
        let workflow_result = result.unwrap();
        assert!(workflow_result.allowed);
    }

    #[tokio::test]
    async fn test_process_generated_files_with_enforcement_disabled() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        let config = workspace_tools::generation::StandardsWorkflowConfig::new(
            "project-1".to_string(),
            "workspace-1".to_string(),
        )
        .without_enforcement();

        let files = vec![workspace_tools::generation::GeneratedFile {
            path: PathBuf::from("src/main.ts"),
            content: "console.log('hello');".to_string(),
            source_template: "template-1".to_string(),
            source_boilerplate: None,
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            was_modified: false,
        }];

        let result = integration.process_generated_files(&files, &config).await;

        assert!(result.is_ok());
        let workflow_result = result.unwrap();
        assert!(workflow_result.allowed);
    }

    #[test]
    fn test_detect_language_typescript() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test TypeScript
        let result = integration.detect_language(PathBuf::from("test.ts").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "typescript");
    }

    #[test]
    fn test_detect_language_python() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test Python
        let result = integration.detect_language(PathBuf::from("test.py").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "python");
    }

    #[test]
    fn test_detect_language_rust() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test Rust
        let result = integration.detect_language(PathBuf::from("test.rs").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "rust");
    }

    #[test]
    fn test_detect_language_go() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test Go
        let result = integration.detect_language(PathBuf::from("test.go").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "go");
    }

    #[test]
    fn test_detect_language_java() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test Java
        let result = integration.detect_language(PathBuf::from("test.java").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "java");
    }

    #[test]
    fn test_detect_language_unknown_extension() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test unknown extension
        let result = integration.detect_language(PathBuf::from("test.unknown").as_path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "unknown");
    }

    #[test]
    fn test_detect_language_no_extension() {
        let integration = workspace_tools::generation::StandardsWorkflowIntegration::new(
            Arc::new(MockValidator),
            Arc::new(MockEnforcer),
            Arc::new(MockExceptionManager),
            Arc::new(MockAuditLogger),
        );

        // Test no extension
        let result = integration.detect_language(PathBuf::from("Makefile").as_path());
        assert!(result.is_err());
    }
}
