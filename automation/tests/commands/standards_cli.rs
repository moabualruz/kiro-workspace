#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_standards_list_command() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_list(None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_enable_command() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_enable("naming-conventions").await;
        // Should fail because standard doesn't exist in empty registry
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_standards_disable_command() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_disable("naming-conventions").await;
        // Should fail because standard doesn't exist in empty registry
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_standards_define_interactive() {
        let handler = StandardsCliHandler::new(None);
        let result = handler
            .handle_define(Some("test-standard".to_string()), Some("naming".to_string()), None, true)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_validate_all() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_validate(None, true, "text").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_version_list() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_version("naming-conventions", true, false, None, false).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_profile_list() {
        let handler = StandardsCliHandler::new(None);
        let result = handler
            .handle_profile(None, false, true, None, None, None, None)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_import() {
        let handler = StandardsCliHandler::new(None);
        let result = handler
            .handle_import("./standards.yaml", true, false, false, "ask", false)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_export() {
        let handler = StandardsCliHandler::new(None);
        let result = handler
            .handle_export("naming-conventions", "yaml", None, false, false, false)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_compliance_report_command() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_compliance_report("text".to_string(), None).await;
        // Should succeed even with empty audit logs
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_config_get() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_config("get", None, None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_standards_exception_list() {
        let handler = StandardsCliHandler::new(None);
        let result = handler.handle_exception("list", None, None).await;
        assert!(result.is_ok());
    }
}

