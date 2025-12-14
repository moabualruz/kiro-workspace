#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_creation() {
        let alert = Alert::new(
            AlertType::ValidationFailure,
            AlertSeverity::Warning,
            "Test alert",
        )
        .with_context("key", "value");

        assert_eq!(alert.alert_type, AlertType::ValidationFailure);
        assert_eq!(alert.severity, AlertSeverity::Warning);
        assert!(alert.active);
        assert_eq!(alert.context.get("key").unwrap(), "value");
    }

    #[test]
    fn test_alert_manager_creation() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::new(collector);
        assert_eq!(manager.failure_rate_threshold, 0.1);
    }

    #[test]
    fn test_validation_failure_alert() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::new(collector);

        let result = manager.alert_validation_failure("syntax", "boilerplate", "Invalid syntax");
        assert!(result.is_ok());

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].alert_type, AlertType::ValidationFailure);
    }

    #[test]
    fn test_application_failure_alert() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::new(collector);

        let result = manager.alert_application_failure("template", "prop-1", "File write failed");
        assert!(result.is_ok());

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].alert_type, AlertType::ApplicationFailure);
        assert_eq!(alerts[0].severity, AlertSeverity::Critical);
    }

    #[test]
    fn test_logging_failure_alert() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::new(collector);

        let result = manager.alert_logging_failure("Database connection failed");
        assert!(result.is_ok());

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].alert_type, AlertType::LoggingFailure);
    }

    #[test]
    fn test_high_failure_rate_alert() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::with_thresholds(collector, 0.1, 3);

        // Should trigger alert: 5 failures out of 10 = 50% > 10%
        let result = manager.alert_high_failure_rate("boilerplate", 5, 10);
        assert!(result.is_ok());

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].alert_type, AlertType::HighFailureRate);
    }

    #[test]
    fn test_high_failure_rate_no_alert_below_threshold() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::with_thresholds(collector, 0.1, 3);

        // Should not trigger alert: 1 failure out of 10 = 10% = threshold
        let result = manager.alert_high_failure_rate("boilerplate", 1, 10);
        assert!(result.is_ok());

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 0);
    }

    #[test]
    fn test_resolve_alert() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let manager = AlertManager::new(collector);

        manager
            .alert_validation_failure("syntax", "boilerplate", "Invalid syntax")
            .unwrap();

        let alerts = manager.get_active_alerts().unwrap();
        assert_eq!(alerts.len(), 1);

        let alert_id = format!("{}-{}", alerts[0].alert_type, alerts[0].timestamp);
        manager.resolve_alert(&alert_id).unwrap();

        let active_alerts = manager.get_active_alerts().unwrap();
        assert_eq!(active_alerts.len(), 0);
    }

    #[test]
    fn test_alert_severity_ordering() {
        assert!(AlertSeverity::Info < AlertSeverity::Warning);
        assert!(AlertSeverity::Warning < AlertSeverity::Critical);
    }
}

