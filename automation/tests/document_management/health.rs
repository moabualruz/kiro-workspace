#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_component_health_creation() {
        let health = ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK");
        assert_eq!(health.name, "storage");
        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.response_time_ms, 10);
    }

    #[test]
    fn test_component_health_failures() {
        let health = ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK")
            .with_failure()
            .with_failure();
        assert_eq!(health.failure_count, 2);
    }

    #[test]
    fn test_system_health_all_healthy() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK"),
            ComponentHealth::new("metadata", HealthStatus::Healthy, 5, "OK"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Healthy);
    }

    #[test]
    fn test_system_health_degraded() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Healthy, 10, "OK"),
            ComponentHealth::new("metadata", HealthStatus::Degraded, 5, "Slow"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Degraded);
    }

    #[test]
    fn test_system_health_unhealthy() {
        let components = vec![
            ComponentHealth::new("storage", HealthStatus::Unhealthy, 10, "Down"),
            ComponentHealth::new("metadata", HealthStatus::Healthy, 5, "OK"),
            ComponentHealth::new("audit", HealthStatus::Healthy, 8, "OK"),
        ];
        let health = SystemHealth::new(components);
        assert_eq!(health.status, HealthStatus::Unhealthy);
    }

    #[test]
    fn test_health_alert_creation() {
        let alert = HealthAlert::new("storage", AlertSeverity::High, "Storage backend down");
        assert_eq!(alert.component, "storage");
        assert_eq!(alert.severity, AlertSeverity::High);
        assert_eq!(alert.failure_count, 1);
    }

    #[test]
    fn test_in_memory_alert_handler() {
        let handler = InMemoryHealthAlertHandler::new();
        let alert = HealthAlert::new("storage", AlertSeverity::High, "Down");
        handler.handle_alert(alert);

        assert_eq!(handler.alerts().len(), 1);
    }

    #[test]
    fn test_mock_health_check_provider() {
        let provider = MockHealthCheckProvider::new();
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Healthy);

        provider.set_storage_status(HealthStatus::Unhealthy);
        let health = provider.get_system_health();
        assert_eq!(health.status, HealthStatus::Unhealthy);
    }
}

