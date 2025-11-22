#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_creation() {
        let alert = Alert::new(
            "Test Alert".to_string(),
            "Test description".to_string(),
            AlertSeverity::High,
            "resource-1".to_string(),
            "Fix it".to_string(),
        );

        assert_eq!(alert.title, "Test Alert");
        assert_eq!(alert.severity, AlertSeverity::High);
        assert_eq!(alert.status, AlertStatus::Active);
        assert_eq!(alert.trigger_count, 1);
    }

    #[test]
    fn test_alert_acknowledge() {
        let mut alert = Alert::new(
            "Test".to_string(),
            "Test".to_string(),
            AlertSeverity::High,
            "resource".to_string(),
            "Fix".to_string(),
        );

        alert.acknowledge();
        assert_eq!(alert.status, AlertStatus::Acknowledged);
        assert!(alert.acknowledged_at.is_some());
    }

    #[test]
    fn test_alert_resolve() {
        let mut alert = Alert::new(
            "Test".to_string(),
            "Test".to_string(),
            AlertSeverity::High,
            "resource".to_string(),
            "Fix".to_string(),
        );

        alert.resolve();
        assert_eq!(alert.status, AlertStatus::Resolved);
        assert!(alert.resolved_at.is_some());
    }

    #[test]
    fn test_channel_config_creation() {
        let config = ChannelConfig::new(AlertChannel::Email, AlertSeverity::High, true);
        assert_eq!(config.channel, AlertChannel::Email);
        assert_eq!(config.severity_threshold, AlertSeverity::High);
        assert!(config.enabled);
    }

    #[test]
    fn test_alert_manager_creation() {
        let channels = vec![ChannelConfig::new(
            AlertChannel::Email,
            AlertSeverity::High,
            true,
        )];
        let manager = AlertManager::new(
            channels,
            ThrottlingConfig::default(),
            MutingConfig::default(),
        );

        assert_eq!(manager.get_alert_count(), 0);
    }

    #[test]
    fn test_alert_severity_ordering() {
        assert!(AlertSeverity::Low < AlertSeverity::Medium);
        assert!(AlertSeverity::Medium < AlertSeverity::High);
        assert!(AlertSeverity::High < AlertSeverity::Critical);
    }

    #[test]
    fn test_alert_severity_display() {
        assert_eq!(AlertSeverity::Low.to_string(), "Low");
        assert_eq!(AlertSeverity::Critical.to_string(), "Critical");
    }

    #[test]
    fn test_alert_channel_display() {
        assert_eq!(AlertChannel::Email.to_string(), "Email");
        assert_eq!(AlertChannel::Slack.to_string(), "Slack");
    }
}

