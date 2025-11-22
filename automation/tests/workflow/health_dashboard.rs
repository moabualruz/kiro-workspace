#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_score_creation() {
        let score = HealthScore::new(85);
        assert_eq!(score.value(), 85);
        assert_eq!(score.status(), HealthStatus::Good);
    }

    #[test]
    fn test_health_score_clamping() {
        let score = HealthScore::new(150);
        assert_eq!(score.value(), 100);
    }

    #[test]
    fn test_health_status_from_score() {
        assert_eq!(HealthScore::new(95).status(), HealthStatus::Excellent);
        assert_eq!(HealthScore::new(80).status(), HealthStatus::Good);
        assert_eq!(HealthScore::new(60).status(), HealthStatus::Fair);
        assert_eq!(HealthScore::new(40).status(), HealthStatus::Poor);
        assert_eq!(HealthScore::new(10).status(), HealthStatus::Critical);
    }

    #[test]
    fn test_component_health_creation() {
        let component = ComponentHealth::new("metadata".to_string(), 85);
        assert_eq!(component.name, "metadata");
        assert_eq!(component.score.value(), 85);
        assert_eq!(component.status, HealthStatus::Good);
    }

    #[test]
    fn test_component_health_update() {
        let mut component = ComponentHealth::new("metadata".to_string(), 85);
        component.update(75, 2, 0);
        assert_eq!(component.score.value(), 75);
        assert_eq!(component.issue_count, 2);
    }

    #[test]
    fn test_health_trend_creation() {
        let trend = HealthTrend::new("metadata".to_string(), 80, 85);
        assert_eq!(trend.direction, TrendDirection::Improving);
        assert_eq!(trend.change, 5);
    }

    #[test]
    fn test_health_trend_degrading() {
        let trend = HealthTrend::new("metadata".to_string(), 85, 75);
        assert_eq!(trend.direction, TrendDirection::Degrading);
        assert_eq!(trend.change, -10);
    }

    #[test]
    fn test_health_dashboard_creation() {
        let dashboard = HealthDashboard::new();
        assert_eq!(dashboard.overall_score.value(), 100);
        assert_eq!(dashboard.overall_status, HealthStatus::Excellent);
        assert_eq!(dashboard.components.len(), 0);
    }

    #[test]
    fn test_health_dashboard_update_component() {
        let mut dashboard = HealthDashboard::new();
        dashboard.update_component("metadata".to_string(), 85, 1, 0);

        assert_eq!(dashboard.components.len(), 1);
        assert_eq!(dashboard.overall_score.value(), 85);
        assert_eq!(dashboard.overall_status, HealthStatus::Good);
    }

    #[test]
    fn test_health_dashboard_multiple_components() {
        let mut dashboard = HealthDashboard::new();
        dashboard.update_component("metadata".to_string(), 80, 1, 0);
        dashboard.update_component("templates".to_string(), 90, 0, 0);

        assert_eq!(dashboard.components.len(), 2);
        assert_eq!(dashboard.overall_score.value(), 85);
    }

    #[test]
    fn test_active_alert_summary() {
        let mut summary = ActiveAlertSummary::new();
        summary.total_alerts = 5;
        summary.critical_count = 1;
        summary.high_count = 2;

        assert_eq!(summary.total_alerts, 5);
        assert_eq!(summary.critical_count, 1);
    }

    #[test]
    fn test_dashboard_formatter_text() {
        let dashboard = HealthDashboard::new();
        let text = DashboardFormatter::format_text(&dashboard);
        assert!(text.contains("WORKSPACE HEALTH DASHBOARD"));
        assert!(text.contains("Overall Health"));
    }

    #[test]
    fn test_dashboard_formatter_json() {
        let dashboard = HealthDashboard::new();
        let json = DashboardFormatter::format_json(&dashboard);
        assert!(json.is_ok());
    }

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Excellent.to_string(), "Excellent");
        assert_eq!(HealthStatus::Critical.to_string(), "Critical");
    }

    #[test]
    fn test_trend_direction_display() {
        assert_eq!(TrendDirection::Improving.to_string(), "Improving");
        assert_eq!(TrendDirection::Degrading.to_string(), "Degrading");
    }
}

