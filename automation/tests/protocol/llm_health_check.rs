#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_display() {
        assert_eq!(LLMHealthStatus::Healthy.to_string(), "Healthy");
        assert_eq!(LLMHealthStatus::Degraded.to_string(), "Degraded");
        assert_eq!(LLMHealthStatus::Unavailable.to_string(), "Unavailable");
    }

    #[test]
    fn test_health_check_result_creation() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Healthy,
            100,
            "LLM is healthy".to_string(),
        );

        assert_eq!(result.status, LLMHealthStatus::Healthy);
        assert_eq!(result.response_time_ms, 100);
        assert_eq!(result.details, "LLM is healthy");
        assert!(result.is_available());
        assert!(result.is_healthy());
    }

    #[test]
    fn test_health_check_result_with_error() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Unavailable,
            5000,
            "Health check failed".to_string(),
        )
        .with_error("Connection refused".to_string());

        assert_eq!(result.status, LLMHealthStatus::Unavailable);
        assert!(!result.is_available());
        assert!(!result.is_healthy());
        assert_eq!(result.error_message, Some("Connection refused".to_string()));
    }

    #[test]
    fn test_health_check_result_degraded() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Degraded,
            2500,
            "LLM is degraded".to_string(),
        );

        assert_eq!(result.status, LLMHealthStatus::Degraded);
        assert!(result.is_available());
        assert!(!result.is_healthy());
    }

    #[test]
    fn test_health_check_config_default() {
        let config = HealthCheckConfig::default();
        assert_eq!(config.timeout_ms, 5000);
        assert_eq!(config.check_interval_ms, 30000);
        assert_eq!(config.failure_threshold, 3);
        assert_eq!(config.degraded_threshold_ms, 2000);
    }

    #[test]
    fn test_health_check_manager_creation() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);
        assert!(manager.get_last_check().is_none());
        assert_eq!(manager.get_consecutive_failures(), 0);
    }

    #[tokio::test]
    async fn test_health_check_manager_check_health() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        let result = manager.check_health().await;
        assert!(result.is_ok());

        let health_result = result.unwrap();
        assert_eq!(health_result.status, LLMHealthStatus::Healthy);
        assert!(health_result.is_available());
    }

    #[tokio::test]
    async fn test_health_check_manager_get_last_check() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(manager.get_last_check().is_none());

        let _ = manager.check_health().await;
        assert!(manager.get_last_check().is_some());
    }

    #[tokio::test]
    async fn test_health_check_manager_is_available() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(!manager.is_available()); // No check yet

        let _ = manager.check_health().await;
        assert!(manager.is_available());
    }

    #[tokio::test]
    async fn test_health_check_manager_is_healthy() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(!manager.is_healthy()); // No check yet

        let _ = manager.check_health().await;
        assert!(manager.is_healthy());
    }

    #[test]
    fn test_health_check_manager_consecutive_failures() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert_eq!(manager.get_consecutive_failures(), 0);

        manager.reset_failures();
        assert_eq!(manager.get_consecutive_failures(), 0);
    }

    #[test]
    fn test_unavailability_handler_creation() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);
        assert!(handler.logger.is_none());
    }

    #[tokio::test]
    async fn test_unavailability_handler_should_attempt_refinement() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);

        // First check should fail (no health check yet)
        assert!(!handler.should_attempt_refinement().await);

        // After health check, should be available
        let _ = handler.get_health_status().await;
        assert!(handler.should_attempt_refinement().await);
    }

    #[tokio::test]
    async fn test_unavailability_handler_get_health_status() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);

        let result = handler.get_health_status().await;
        assert!(result.is_ok());

        let health_result = result.unwrap();
        assert_eq!(health_result.status, LLMHealthStatus::Healthy);
    }
}

