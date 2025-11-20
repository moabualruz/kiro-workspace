//! Health checks for document management system
//!
//! Provides health check endpoints for storage backend, metadata store,
//! and audit log systems. Includes alerting for failures.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// System is healthy
    Healthy,
    /// System is degraded but operational
    Degraded,
    /// System is unhealthy
    Unhealthy,
}

impl std::fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HealthStatus::Healthy => write!(f, "healthy"),
            HealthStatus::Degraded => write!(f, "degraded"),
            HealthStatus::Unhealthy => write!(f, "unhealthy"),
        }
    }
}

/// Health check result for a component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    /// Component name
    pub name: String,
    /// Health status
    pub status: HealthStatus,
    /// Last check time
    pub last_check: DateTime<Utc>,
    /// Response time in milliseconds
    pub response_time_ms: u64,
    /// Details about the health status
    pub details: String,
    /// Number of consecutive failures
    pub failure_count: u32,
}

impl ComponentHealth {
    /// Create a new component health check result
    pub fn new(name: impl Into<String>, status: HealthStatus, response_time_ms: u64, details: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status,
            last_check: Utc::now(),
            response_time_ms,
            details: details.into(),
            failure_count: 0,
        }
    }

    /// Mark as failed
    pub fn with_failure(mut self) -> Self {
        self.failure_count += 1;
        self
    }

    /// Reset failure count
    pub fn reset_failures(mut self) -> Self {
        self.failure_count = 0;
        self
    }
}

/// Overall system health
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealth {
    /// Overall status
    pub status: HealthStatus,
    /// Timestamp of health check
    pub timestamp: DateTime<Utc>,
    /// Component health checks
    pub components: Vec<ComponentHealth>,
    /// Uptime in seconds
    pub uptime_seconds: u64,
}

impl SystemHealth {
    /// Create a new system health check
    pub fn new(components: Vec<ComponentHealth>) -> Self {
        let status = if components.iter().all(|c| c.status == HealthStatus::Healthy) {
            HealthStatus::Healthy
        } else if components.iter().any(|c| c.status == HealthStatus::Unhealthy) {
            HealthStatus::Unhealthy
        } else {
            HealthStatus::Degraded
        };

        Self {
            status,
            timestamp: Utc::now(),
            components,
            uptime_seconds: 0,
        }
    }

    /// Set uptime
    pub fn with_uptime(mut self, uptime_seconds: u64) -> Self {
        self.uptime_seconds = uptime_seconds;
        self
    }
}

/// Health check provider
pub trait HealthCheckProvider: Send + Sync {
    /// Check storage backend health
    fn check_storage(&self) -> ComponentHealth;

    /// Check metadata store health
    fn check_metadata(&self) -> ComponentHealth;

    /// Check audit log health
    fn check_audit_log(&self) -> ComponentHealth;

    /// Get overall system health
    fn get_system_health(&self) -> SystemHealth {
        let components = vec![
            self.check_storage(),
            self.check_metadata(),
            self.check_audit_log(),
        ];
        SystemHealth::new(components)
    }
}

/// Alert for health check failures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthAlert {
    /// Alert ID
    pub id: String,
    /// Component that failed
    pub component: String,
    /// Alert severity
    pub severity: AlertSeverity,
    /// Alert message
    pub message: String,
    /// Timestamp of alert
    pub timestamp: DateTime<Utc>,
    /// Number of consecutive failures
    pub failure_count: u32,
}

/// Alert severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertSeverity {
    /// Low severity - degraded performance
    Low,
    /// Medium severity - partial failure
    Medium,
    /// High severity - complete failure
    High,
    /// Critical severity - system down
    Critical,
}

impl std::fmt::Display for AlertSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertSeverity::Low => write!(f, "low"),
            AlertSeverity::Medium => write!(f, "medium"),
            AlertSeverity::High => write!(f, "high"),
            AlertSeverity::Critical => write!(f, "critical"),
        }
    }
}

impl HealthAlert {
    /// Create a new health alert
    pub fn new(component: impl Into<String>, severity: AlertSeverity, message: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            component: component.into(),
            severity,
            message: message.into(),
            timestamp: Utc::now(),
            failure_count: 1,
        }
    }

    /// Increment failure count
    pub fn increment_failures(mut self) -> Self {
        self.failure_count += 1;
        self
    }
}

/// Health alert handler
pub trait HealthAlertHandler: Send + Sync {
    /// Handle a health alert
    fn handle_alert(&self, alert: HealthAlert);

    /// Handle component recovery
    fn handle_recovery(&self, component: &str);
}

/// In-memory health alert handler for testing
#[derive(Debug, Clone)]
pub struct InMemoryHealthAlertHandler {
    alerts: Arc<parking_lot::RwLock<Vec<HealthAlert>>>,
    recoveries: Arc<parking_lot::RwLock<Vec<(String, DateTime<Utc>)>>>,
}

impl InMemoryHealthAlertHandler {
    /// Create a new in-memory alert handler
    pub fn new() -> Self {
        Self {
            alerts: Arc::new(parking_lot::RwLock::new(Vec::new())),
            recoveries: Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }

    /// Get all alerts
    pub fn alerts(&self) -> Vec<HealthAlert> {
        self.alerts.read().clone()
    }

    /// Get alerts for a component
    pub fn alerts_for_component(&self, component: &str) -> Vec<HealthAlert> {
        self.alerts
            .read()
            .iter()
            .filter(|a| a.component == component)
            .cloned()
            .collect()
    }

    /// Get recoveries
    pub fn recoveries(&self) -> Vec<(String, DateTime<Utc>)> {
        self.recoveries.read().clone()
    }

    /// Clear all alerts
    pub fn clear(&self) {
        self.alerts.write().clear();
        self.recoveries.write().clear();
    }
}

impl Default for InMemoryHealthAlertHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthAlertHandler for InMemoryHealthAlertHandler {
    fn handle_alert(&self, alert: HealthAlert) {
        self.alerts.write().push(alert);
    }

    fn handle_recovery(&self, component: &str) {
        self.recoveries.write().push((component.to_string(), Utc::now()));
    }
}

/// Mock health check provider for testing
#[derive(Debug, Clone)]
pub struct MockHealthCheckProvider {
    storage_status: Arc<parking_lot::RwLock<HealthStatus>>,
    metadata_status: Arc<parking_lot::RwLock<HealthStatus>>,
    audit_status: Arc<parking_lot::RwLock<HealthStatus>>,
}

impl MockHealthCheckProvider {
    /// Create a new mock provider
    pub fn new() -> Self {
        Self {
            storage_status: Arc::new(parking_lot::RwLock::new(HealthStatus::Healthy)),
            metadata_status: Arc::new(parking_lot::RwLock::new(HealthStatus::Healthy)),
            audit_status: Arc::new(parking_lot::RwLock::new(HealthStatus::Healthy)),
        }
    }

    /// Set storage status
    pub fn set_storage_status(&self, status: HealthStatus) {
        *self.storage_status.write() = status;
    }

    /// Set metadata status
    pub fn set_metadata_status(&self, status: HealthStatus) {
        *self.metadata_status.write() = status;
    }

    /// Set audit status
    pub fn set_audit_status(&self, status: HealthStatus) {
        *self.audit_status.write() = status;
    }
}

impl Default for MockHealthCheckProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthCheckProvider for MockHealthCheckProvider {
    fn check_storage(&self) -> ComponentHealth {
        let status = *self.storage_status.read();
        ComponentHealth::new("storage", status, 10, "Storage backend is operational")
    }

    fn check_metadata(&self) -> ComponentHealth {
        let status = *self.metadata_status.read();
        ComponentHealth::new("metadata", status, 5, "Metadata store is operational")
    }

    fn check_audit_log(&self) -> ComponentHealth {
        let status = *self.audit_status.read();
        ComponentHealth::new("audit_log", status, 8, "Audit log is operational")
    }
}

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
