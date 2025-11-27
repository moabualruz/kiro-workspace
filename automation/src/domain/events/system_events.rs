//! System domain events
//!
//! Events representing system-level occurrences such as startup, shutdown,
//! and configuration changes.

use super::DomainEvent;
use chrono::{DateTime, Utc};

/// Event fired when the system starts
#[derive(Debug, Clone)]
pub struct SystemStartedEvent {
    pub system_id: String,
    pub version: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for SystemStartedEvent {
    fn event_type(&self) -> &'static str {
        "SystemStarted"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.system_id
    }

    fn description(&self) -> String {
        format!(
            "System started (version {}) at {}",
            self.version, self.timestamp
        )
    }
}

/// Event fired when the system shuts down
#[derive(Debug, Clone)]
pub struct SystemShutdownEvent {
    pub system_id: String,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for SystemShutdownEvent {
    fn event_type(&self) -> &'static str {
        "SystemShutdown"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.system_id
    }

    fn description(&self) -> String {
        format!("System shutdown ({}) at {}", self.reason, self.timestamp)
    }
}

/// Event fired when configuration changes
#[derive(Debug, Clone)]
pub struct ConfigurationChangedEvent {
    pub system_id: String,
    pub config_key: String,
    pub old_value: String,
    pub new_value: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for ConfigurationChangedEvent {
    fn event_type(&self) -> &'static str {
        "ConfigurationChanged"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.system_id
    }

    fn description(&self) -> String {
        format!(
            "Configuration changed: {} = {} (was {}) at {}",
            self.config_key, self.new_value, self.old_value, self.timestamp
        )
    }
}

/// Event fired when a health check occurs
#[derive(Debug, Clone)]
pub struct HealthCheckEvent {
    pub system_id: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for HealthCheckEvent {
    fn event_type(&self) -> &'static str {
        "HealthCheck"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.system_id
    }

    fn description(&self) -> String {
        format!("Health check: {} at {}", self.status, self.timestamp)
    }
}
