#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::llm_health_check::HealthCheckConfig;

    #[test]
    fn test_integration_creation() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        assert!(integration.logger.is_none());
    }

    #[test]
    fn test_integration_with_logger() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        // Logger is optional, so this should work
        assert!(integration.logger.is_none());
    }

    #[test]
    fn test_integration_get_handlers() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        // All handlers should be available
        let _ = integration.validation_error_handler();
        let _ = integration.health_check_manager();
        let _ = integration.unavailability_handler();
        let _ = integration.output_validation_handler();
        let _ = integration.low_confidence_handler();
    }

    #[test]
    fn test_integration_default() {
        let integration = ProtocolLLMIntegration::default();
        assert!(integration.logger.is_none());
    }

    #[tokio::test]
    async fn test_integration_check_llm_availability() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.check_llm_availability("req-1").await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_validation_error() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_validation_error("req-1", "Test error");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_integration_handle_llm_unavailability() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_llm_unavailability("req-1").await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_validation_failure() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_validation_failure("req-1", 2, 1);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_low_confidence() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_low_confidence("req-1", 0.5);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_log_phase_transition() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.log_phase_transition("req-1", "Analysis");
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_log_completion() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.log_completion("req-1", "Completed successfully");
        assert!(result.is_ok());
    }
}

