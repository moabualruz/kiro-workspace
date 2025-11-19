//! Alerting System for Improvement Proposals
//!
//! Manages alerts for:
//! - Validation failures
//! - Application failures
//! - Logging failures
//! - High failure rates

use crate::telemetry::collector::MetricsCollector;
use crate::telemetry::error::TelemetryResult;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Alert severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertSeverity {
    /// Informational alert
    Info,
    /// Warning alert
    Warning,
    /// Critical alert
    Critical,
}

impl std::fmt::Display for AlertSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertSeverity::Info => write!(f, "info"),
            AlertSeverity::Warning => write!(f, "warning"),
            AlertSeverity::Critical => write!(f, "critical"),
        }
    }
}

/// Alert types
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlertType {
    /// Validation failure alert
    ValidationFailure,
    /// Application failure alert
    ApplicationFailure,
    /// Logging failure alert
    LoggingFailure,
    /// High failure rate alert
    HighFailureRate,
}

impl std::fmt::Display for AlertType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertType::ValidationFailure => write!(f, "validation_failure"),
            AlertType::ApplicationFailure => write!(f, "application_failure"),
            AlertType::LoggingFailure => write!(f, "logging_failure"),
            AlertType::HighFailureRate => write!(f, "high_failure_rate"),
        }
    }
}

/// Alert record
#[derive(Debug, Clone)]
pub struct Alert {
    /// Alert type
    pub alert_type: AlertType,

    /// Alert severity
    pub severity: AlertSeverity,

    /// Alert message
    pub message: String,

    /// Additional context
    pub context: HashMap<String, String>,

    /// Timestamp (Unix seconds)
    pub timestamp: u64,

    /// Whether alert is active
    pub active: bool,
}

impl Alert {
    /// Create new alert
    pub fn new(
        alert_type: AlertType,
        severity: AlertSeverity,
        message: impl Into<String>,
    ) -> Self {
        Self {
            alert_type,
            severity,
            message: message.into(),
            context: HashMap::new(),
            timestamp: current_timestamp(),
            active: true,
        }
    }

    /// Add context to alert
    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.insert(key.into(), value.into());
        self
    }

    /// Deactivate alert
    pub fn deactivate(mut self) -> Self {
        self.active = false;
        self
    }
}

/// Alert manager for improvement proposals
pub struct AlertManager {
    /// Active alerts
    alerts: Arc<Mutex<HashMap<String, Alert>>>,

    /// Metrics collector for recording alerts
    collector: Arc<MetricsCollector>,

    /// Failure rate threshold (0.0-1.0)
    failure_rate_threshold: f64,

    /// Minimum failures to trigger high failure rate alert
    min_failures_for_alert: usize,
}

impl AlertManager {
    /// Create new alert manager
    pub fn new(collector: Arc<MetricsCollector>) -> Self {
        Self {
            alerts: Arc::new(Mutex::new(HashMap::new())),
            collector,
            failure_rate_threshold: 0.1, // 10% failure rate
            min_failures_for_alert: 5,   // At least 5 failures
        }
    }

    /// Create with custom thresholds
    pub fn with_thresholds(
        collector: Arc<MetricsCollector>,
        failure_rate_threshold: f64,
        min_failures_for_alert: usize,
    ) -> Self {
        Self {
            alerts: Arc::new(Mutex::new(HashMap::new())),
            collector,
            failure_rate_threshold,
            min_failures_for_alert,
        }
    }

    /// Trigger validation failure alert
    pub fn alert_validation_failure(
        &self,
        validation_type: &str,
        resource_type: &str,
        error: &str,
    ) -> TelemetryResult<()> {
        let alert = Alert::new(
            AlertType::ValidationFailure,
            AlertSeverity::Warning,
            format!(
                "Validation failure: {} validation failed for {} resource",
                validation_type, resource_type
            ),
        )
        .with_context("validation_type", validation_type)
        .with_context("resource_type", resource_type)
        .with_context("error", error);

        self.record_alert(alert)?;
        Ok(())
    }

    /// Trigger application failure alert
    pub fn alert_application_failure(
        &self,
        resource_type: &str,
        proposal_id: &str,
        reason: &str,
    ) -> TelemetryResult<()> {
        let alert = Alert::new(
            AlertType::ApplicationFailure,
            AlertSeverity::Critical,
            format!(
                "Application failure: Failed to apply improvement to {} resource",
                resource_type
            ),
        )
        .with_context("resource_type", resource_type)
        .with_context("proposal_id", proposal_id)
        .with_context("reason", reason);

        self.record_alert(alert)?;
        Ok(())
    }

    /// Trigger logging failure alert
    pub fn alert_logging_failure(&self, error: &str) -> TelemetryResult<()> {
        let alert = Alert::new(
            AlertType::LoggingFailure,
            AlertSeverity::Critical,
            "Logging failure: Failed to record audit log entry",
        )
        .with_context("error", error);

        self.record_alert(alert)?;
        Ok(())
    }

    /// Trigger high failure rate alert
    pub fn alert_high_failure_rate(
        &self,
        resource_type: &str,
        failure_count: usize,
        total_count: usize,
    ) -> TelemetryResult<()> {
        let failure_rate = if total_count > 0 {
            failure_count as f64 / total_count as f64
        } else {
            0.0
        };

        if failure_count >= self.min_failures_for_alert
            && failure_rate >= self.failure_rate_threshold
        {
            let alert = Alert::new(
                AlertType::HighFailureRate,
                AlertSeverity::Warning,
                format!(
                    "High failure rate: {:.1}% of {} operations failed",
                    failure_rate * 100.0,
                    resource_type
                ),
            )
            .with_context("resource_type", resource_type)
            .with_context("failure_count", failure_count.to_string())
            .with_context("total_count", total_count.to_string())
            .with_context("failure_rate", format!("{:.2}", failure_rate));

            self.record_alert(alert)?;
        }

        Ok(())
    }

    /// Record alert
    fn record_alert(&self, alert: Alert) -> TelemetryResult<()> {
        let alert_id = format!("{}-{}", alert.alert_type, alert.timestamp);

        // Store alert
        let mut alerts = self.alerts.lock().map_err(|e| {
            crate::telemetry::error::TelemetryError::CollectionError(format!(
                "Failed to acquire lock: {}",
                e
            ))
        })?;
        alerts.insert(alert_id.clone(), alert.clone());

        // Record metric
        let mut tags = std::collections::HashMap::new();
        tags.insert("alert_type".to_string(), alert.alert_type.to_string());
        tags.insert("severity".to_string(), alert.severity.to_string());

        self.collector
            .record_counter("alerts_triggered", 1, tags)?;

        Ok(())
    }

    /// Resolve alert
    pub fn resolve_alert(&self, alert_id: &str) -> TelemetryResult<()> {
        let mut alerts = self.alerts.lock().map_err(|e| {
            crate::telemetry::error::TelemetryError::CollectionError(format!(
                "Failed to acquire lock: {}",
                e
            ))
        })?;

        if let Some(alert) = alerts.get_mut(alert_id) {
            alert.active = false;

            // Record metric
            let mut tags = std::collections::HashMap::new();
            tags.insert("alert_type".to_string(), alert.alert_type.to_string());

            self.collector
                .record_counter("alerts_resolved", 1, tags)?;
        }

        Ok(())
    }

    /// Get active alerts
    pub fn get_active_alerts(&self) -> TelemetryResult<Vec<Alert>> {
        let alerts = self.alerts.lock().map_err(|e| {
            crate::telemetry::error::TelemetryError::CollectionError(format!(
                "Failed to acquire lock: {}",
                e
            ))
        })?;

        Ok(alerts
            .values()
            .filter(|a| a.active)
            .cloned()
            .collect())
    }

    /// Get all alerts
    pub fn get_all_alerts(&self) -> TelemetryResult<Vec<Alert>> {
        let alerts = self.alerts.lock().map_err(|e| {
            crate::telemetry::error::TelemetryError::CollectionError(format!(
                "Failed to acquire lock: {}",
                e
            ))
        })?;

        Ok(alerts.values().cloned().collect())
    }

    /// Clear all alerts
    pub fn clear_alerts(&self) -> TelemetryResult<()> {
        let mut alerts = self.alerts.lock().map_err(|e| {
            crate::telemetry::error::TelemetryError::CollectionError(format!(
                "Failed to acquire lock: {}",
                e
            ))
        })?;

        alerts.clear();
        Ok(())
    }
}

/// Get current Unix timestamp in seconds
fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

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
