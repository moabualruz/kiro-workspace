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

