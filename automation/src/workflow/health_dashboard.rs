//! Health Dashboard
//!
//! Provides real-time health monitoring dashboard with:
//! - Real-time health score calculation (0-100)
//! - Component health tracking
//! - Active alerts display
//! - Trend analysis
//! - Health status UI

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Health score (0-100)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct HealthScore(u8);

impl HealthScore {
    /// Create a new health score
    pub fn new(score: u8) -> Self {
        HealthScore(std::cmp::min(score, 100))
    }

    /// Get the score value
    pub fn value(&self) -> u8 {
        self.0
    }

    /// Get health status based on score
    pub fn status(&self) -> HealthStatus {
        match self.0 {
            90..=100 => HealthStatus::Excellent,
            75..=89 => HealthStatus::Good,
            50..=74 => HealthStatus::Fair,
            25..=49 => HealthStatus::Poor,
            _ => HealthStatus::Critical,
        }
    }
}

impl std::fmt::Display for HealthScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// Excellent health (90-100)
    Excellent,
    /// Good health (75-89)
    Good,
    /// Fair health (50-74)
    Fair,
    /// Poor health (25-49)
    Poor,
    /// Critical health (0-24)
    Critical,
}

impl std::fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HealthStatus::Excellent => write!(f, "Excellent"),
            HealthStatus::Good => write!(f, "Good"),
            HealthStatus::Fair => write!(f, "Fair"),
            HealthStatus::Poor => write!(f, "Poor"),
            HealthStatus::Critical => write!(f, "Critical"),
        }
    }
}

/// Component health
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    /// Component name
    pub name: String,
    /// Component health score
    pub score: HealthScore,
    /// Component status
    pub status: HealthStatus,
    /// Number of issues
    pub issue_count: usize,
    /// Critical issues count
    pub critical_issues: usize,
    /// Last check timestamp
    pub last_check: String,
}

impl ComponentHealth {
    /// Create a new component health
    pub fn new(name: String, score: u8) -> Self {
        let health_score = HealthScore::new(score);
        ComponentHealth {
            name,
            score: health_score,
            status: health_score.status(),
            issue_count: 0,
            critical_issues: 0,
            last_check: Local::now().to_rfc3339(),
        }
    }

    /// Update component health
    pub fn update(&mut self, score: u8, issue_count: usize, critical_issues: usize) {
        self.score = HealthScore::new(score);
        self.status = self.score.status();
        self.issue_count = issue_count;
        self.critical_issues = critical_issues;
        self.last_check = Local::now().to_rfc3339();
    }
}

/// Trend direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendDirection {
    /// Health is improving
    Improving,
    /// Health is stable
    Stable,
    /// Health is degrading
    Degrading,
}

impl std::fmt::Display for TrendDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrendDirection::Improving => write!(f, "Improving"),
            TrendDirection::Stable => write!(f, "Stable"),
            TrendDirection::Degrading => write!(f, "Degrading"),
        }
    }
}

/// Health trend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthTrend {
    /// Component name
    pub component: String,
    /// Previous score
    pub previous_score: u8,
    /// Current score
    pub current_score: u8,
    /// Trend direction
    pub direction: TrendDirection,
    /// Score change
    pub change: i8,
    /// Timestamp
    pub timestamp: String,
}

impl HealthTrend {
    /// Create a new health trend
    pub fn new(component: String, previous_score: u8, current_score: u8) -> Self {
        let change = current_score as i8 - previous_score as i8;
        let direction = if change > 0 {
            TrendDirection::Improving
        } else if change < 0 {
            TrendDirection::Degrading
        } else {
            TrendDirection::Stable
        };

        HealthTrend {
            component,
            previous_score,
            current_score,
            direction,
            change,
            timestamp: Local::now().to_rfc3339(),
        }
    }
}

/// Active alert summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveAlertSummary {
    /// Total active alerts
    pub total_alerts: usize,
    /// Critical alerts count
    pub critical_count: usize,
    /// High priority alerts count
    pub high_count: usize,
    /// Medium priority alerts count
    pub medium_count: usize,
    /// Low priority alerts count
    pub low_count: usize,
}

impl ActiveAlertSummary {
    /// Create a new active alert summary
    pub fn new() -> Self {
        ActiveAlertSummary {
            total_alerts: 0,
            critical_count: 0,
            high_count: 0,
            medium_count: 0,
            low_count: 0,
        }
    }
}

impl Default for ActiveAlertSummary {
    fn default() -> Self {
        Self::new()
    }
}

/// Health dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthDashboard {
    /// Overall health score
    pub overall_score: HealthScore,
    /// Overall health status
    pub overall_status: HealthStatus,
    /// Component health tracking
    pub components: HashMap<String, ComponentHealth>,
    /// Active alerts summary
    pub active_alerts: ActiveAlertSummary,
    /// Recent trends
    pub trends: Vec<HealthTrend>,
    /// Last update timestamp
    pub last_update: String,
    /// Next scheduled check timestamp
    pub next_check: String,
}

impl HealthDashboard {
    /// Create a new health dashboard
    pub fn new() -> Self {
        let now = Local::now();
        HealthDashboard {
            overall_score: HealthScore::new(100),
            overall_status: HealthStatus::Excellent,
            components: HashMap::new(),
            active_alerts: ActiveAlertSummary::new(),
            trends: Vec::new(),
            last_update: now.to_rfc3339(),
            next_check: (now + chrono::Duration::minutes(5)).to_rfc3339(),
        }
    }

    /// Update component health
    pub fn update_component(
        &mut self,
        name: String,
        score: u8,
        issue_count: usize,
        critical_issues: usize,
    ) {
        if let Some(component) = self.components.get_mut(&name) {
            let old_score = component.score.value();
            component.update(score, issue_count, critical_issues);

            // Track trend
            if old_score != score {
                self.trends
                    .push(HealthTrend::new(name.clone(), old_score, score));
            }
        } else {
            let mut component = ComponentHealth::new(name.clone(), score);
            component.issue_count = issue_count;
            component.critical_issues = critical_issues;
            self.components.insert(name, component);
        }

        self.recalculate_overall_score();
    }

    /// Recalculate overall health score
    fn recalculate_overall_score(&mut self) {
        if self.components.is_empty() {
            self.overall_score = HealthScore::new(100);
        } else {
            let total_score: u32 = self
                .components
                .values()
                .map(|c| c.score.value() as u32)
                .sum();
            let average_score = (total_score / self.components.len() as u32) as u8;
            self.overall_score = HealthScore::new(average_score);
        }

        self.overall_status = self.overall_score.status();
        self.last_update = Local::now().to_rfc3339();
    }

    /// Update active alerts
    pub fn update_active_alerts(
        &mut self,
        total: usize,
        critical: usize,
        high: usize,
        medium: usize,
        low: usize,
    ) {
        self.active_alerts = ActiveAlertSummary {
            total_alerts: total,
            critical_count: critical,
            high_count: high,
            medium_count: medium,
            low_count: low,
        };
    }

    /// Get component health
    pub fn get_component(&self, name: &str) -> Option<&ComponentHealth> {
        self.components.get(name)
    }

    /// Get all components
    pub fn get_all_components(&self) -> Vec<&ComponentHealth> {
        self.components.values().collect()
    }

    /// Get components by status
    pub fn get_components_by_status(&self, status: HealthStatus) -> Vec<&ComponentHealth> {
        self.components
            .values()
            .filter(|c| c.status == status)
            .collect()
    }

    /// Get recent trends
    pub fn get_recent_trends(&self, limit: usize) -> Vec<&HealthTrend> {
        self.trends.iter().rev().take(limit).collect()
    }

    /// Get improving components
    pub fn get_improving_components(&self) -> Vec<&HealthTrend> {
        self.trends
            .iter()
            .filter(|t| t.direction == TrendDirection::Improving)
            .collect()
    }

    /// Get degrading components
    pub fn get_degrading_components(&self) -> Vec<&HealthTrend> {
        self.trends
            .iter()
            .filter(|t| t.direction == TrendDirection::Degrading)
            .collect()
    }

    /// Schedule next check
    pub fn schedule_next_check(&mut self, minutes: i64) {
        let now = Local::now();
        self.next_check = (now + chrono::Duration::minutes(minutes)).to_rfc3339();
    }
}

impl Default for HealthDashboard {
    fn default() -> Self {
        Self::new()
    }
}

/// Dashboard display formatter
pub struct DashboardFormatter;

impl DashboardFormatter {
    /// Format dashboard as text
    pub fn format_text(dashboard: &HealthDashboard) -> String {
        let mut output = String::new();

        output.push_str("╔════════════════════════════════════════════════════════════╗\n");
        output.push_str("║           WORKSPACE HEALTH DASHBOARD                       ║\n");
        output.push_str("╚════════════════════════════════════════════════════════════╝\n\n");

        // Overall health
        output.push_str(&format!(
            "Overall Health: {} ({})\n",
            dashboard.overall_score, dashboard.overall_status
        ));
        output.push_str(&format!("Last Update: {}\n", dashboard.last_update));
        output.push_str(&format!("Next Check: {}\n\n", dashboard.next_check));

        // Component health
        output.push_str("Component Health:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        for component in dashboard.get_all_components() {
            output.push_str(&format!(
                "  {} : {} ({} issues, {} critical)\n",
                component.name, component.score, component.issue_count, component.critical_issues
            ));
        }
        output.push_str("\n");

        // Active alerts
        output.push_str("Active Alerts:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        output.push_str(&format!(
            "  Total: {} | Critical: {} | High: {} | Medium: {} | Low: {}\n",
            dashboard.active_alerts.total_alerts,
            dashboard.active_alerts.critical_count,
            dashboard.active_alerts.high_count,
            dashboard.active_alerts.medium_count,
            dashboard.active_alerts.low_count
        ));
        output.push_str("\n");

        // Recent trends
        output.push_str("Recent Trends:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        for trend in dashboard.get_recent_trends(5) {
            let arrow = match trend.direction {
                TrendDirection::Improving => "↑",
                TrendDirection::Degrading => "↓",
                TrendDirection::Stable => "→",
            };
            output.push_str(&format!(
                "  {} {} : {} → {} ({})\n",
                arrow, trend.component, trend.previous_score, trend.current_score, trend.direction
            ));
        }

        output
    }

    /// Format dashboard as JSON
    pub fn format_json(dashboard: &HealthDashboard) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(dashboard)
    }
}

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
