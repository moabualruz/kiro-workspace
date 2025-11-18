//! Connectivity Monitor for Offline and Degraded Mode Support
//!
//! Monitors network connectivity and service availability, automatically switching
//! between Full, Degraded, and Offline modes based on detected connectivity status.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Operational mode of the workspace
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationalMode {
    /// All features available, all services operational
    Full,
    /// Core features available, limited connectivity
    Degraded,
    /// Essential features only, no network connectivity
    Offline,
}

impl std::fmt::Display for OperationalMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperationalMode::Full => write!(f, "FULL"),
            OperationalMode::Degraded => write!(f, "DEGRADED"),
            OperationalMode::Offline => write!(f, "OFFLINE"),
        }
    }
}

/// Connectivity status for individual services
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceStatus {
    /// Service is available and responding
    Available,
    /// Service is unavailable or not responding
    Unavailable,
    /// Service status unknown (not yet checked)
    Unknown,
}

impl std::fmt::Display for ServiceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceStatus::Available => write!(f, "✓ Available"),
            ServiceStatus::Unavailable => write!(f, "✗ Unavailable"),
            ServiceStatus::Unknown => write!(f, "? Unknown"),
        }
    }
}

/// Overall connectivity status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectivityStatus {
    /// Network connectivity available
    pub network_available: bool,
    /// Metadata service status
    pub metadata_service: ServiceStatus,
    /// LLM service status
    pub llm_service: ServiceStatus,
    /// Template service status
    pub template_service: ServiceStatus,
    /// Current operational mode
    pub mode: OperationalMode,
    /// Timestamp of last check
    pub last_check: SystemTime,
    /// Timestamp of last mode change
    pub last_mode_change: SystemTime,
}

impl ConnectivityStatus {
    /// Create a new connectivity status with all services available
    pub fn new() -> Self {
        let now = SystemTime::now();
        ConnectivityStatus {
            network_available: true,
            metadata_service: ServiceStatus::Available,
            llm_service: ServiceStatus::Available,
            template_service: ServiceStatus::Available,
            mode: OperationalMode::Full,
            last_check: now,
            last_mode_change: now,
        }
    }

    /// Determine operational mode based on service availability
    pub fn determine_mode(&mut self) {
        let new_mode = if !self.network_available {
            OperationalMode::Offline
        } else if self.metadata_service == ServiceStatus::Unavailable
            || self.template_service == ServiceStatus::Unavailable
        {
            OperationalMode::Degraded
        } else {
            OperationalMode::Full
        };

        if new_mode != self.mode {
            self.last_mode_change = SystemTime::now();
            self.mode = new_mode;
        }

        self.last_check = SystemTime::now();
    }

    /// Check if mode changed since last check
    pub fn mode_changed(&self, previous_mode: OperationalMode) -> bool {
        self.mode != previous_mode
    }
}

impl Default for ConnectivityStatus {
    fn default() -> Self {
        Self::new()
    }
}

/// Service availability checker
pub trait ServiceChecker: Send + Sync {
    /// Check if service is available
    fn check_availability(&self) -> ServiceStatus;
    /// Get service name
    fn service_name(&self) -> &str;
}

/// Network connectivity checker
pub struct NetworkChecker;

impl ServiceChecker for NetworkChecker {
    fn check_availability(&self) -> ServiceStatus {
        // In a real implementation, this would check actual network connectivity
        // For now, we assume network is available unless explicitly set otherwise
        ServiceStatus::Available
    }

    fn service_name(&self) -> &str {
        "network"
    }
}

/// Metadata service checker
pub struct MetadataServiceChecker;

impl ServiceChecker for MetadataServiceChecker {
    fn check_availability(&self) -> ServiceStatus {
        // In a real implementation, this would check metadata service availability
        // For now, we assume it's available
        ServiceStatus::Available
    }

    fn service_name(&self) -> &str {
        "metadata_service"
    }
}

/// LLM service checker
pub struct LLMServiceChecker;

impl ServiceChecker for LLMServiceChecker {
    fn check_availability(&self) -> ServiceStatus {
        // In a real implementation, this would check LLM service availability
        // For now, we assume it's available
        ServiceStatus::Available
    }

    fn service_name(&self) -> &str {
        "llm_service"
    }
}

/// Template service checker
pub struct TemplateServiceChecker;

impl ServiceChecker for TemplateServiceChecker {
    fn check_availability(&self) -> ServiceStatus {
        // In a real implementation, this would check template service availability
        // For now, we assume it's available
        ServiceStatus::Available
    }

    fn service_name(&self) -> &str {
        "template_service"
    }
}

/// Connectivity monitor that tracks service availability
pub struct ConnectivityMonitor {
    /// Current connectivity status
    status: Arc<Mutex<ConnectivityStatus>>,
    /// Service checkers
    checkers: HashMap<String, Box<dyn ServiceChecker>>,
    /// Network check interval
    network_check_interval: Duration,
    /// Service check interval
    service_check_interval: Duration,
    /// Service timeout
    service_timeout: Duration,
}

impl ConnectivityMonitor {
    /// Create a new connectivity monitor
    pub fn new() -> Self {
        let mut checkers: HashMap<String, Box<dyn ServiceChecker>> = HashMap::new();
        checkers.insert(
            "network".to_string(),
            Box::new(NetworkChecker) as Box<dyn ServiceChecker>,
        );
        checkers.insert(
            "metadata".to_string(),
            Box::new(MetadataServiceChecker) as Box<dyn ServiceChecker>,
        );
        checkers.insert(
            "llm".to_string(),
            Box::new(LLMServiceChecker) as Box<dyn ServiceChecker>,
        );
        checkers.insert(
            "template".to_string(),
            Box::new(TemplateServiceChecker) as Box<dyn ServiceChecker>,
        );

        ConnectivityMonitor {
            status: Arc::new(Mutex::new(ConnectivityStatus::new())),
            checkers,
            network_check_interval: Duration::from_secs(30),
            service_check_interval: Duration::from_secs(60),
            service_timeout: Duration::from_secs(5),
        }
    }

    /// Get current connectivity status
    pub fn get_status(&self) -> ConnectivityStatus {
        self.status.lock().unwrap().clone()
    }

    /// Perform connectivity check
    pub fn check_connectivity(&self) -> ConnectivityStatus {
        let mut status = self.status.lock().unwrap();

        // Check network connectivity
        if let Some(checker) = self.checkers.get("network") {
            status.network_available = checker.check_availability() == ServiceStatus::Available;
        }

        // Check metadata service
        if let Some(checker) = self.checkers.get("metadata") {
            status.metadata_service = checker.check_availability();
        }

        // Check LLM service
        if let Some(checker) = self.checkers.get("llm") {
            status.llm_service = checker.check_availability();
        }

        // Check template service
        if let Some(checker) = self.checkers.get("template") {
            status.template_service = checker.check_availability();
        }

        // Determine operational mode based on service availability
        status.determine_mode();

        status.clone()
    }

    /// Set network availability (for testing)
    pub fn set_network_available(&self, available: bool) {
        let mut status = self.status.lock().unwrap();
        status.network_available = available;
        status.determine_mode();
    }

    /// Set service status (for testing)
    pub fn set_service_status(&self, service: &str, status: ServiceStatus) {
        let mut conn_status = self.status.lock().unwrap();
        match service {
            "metadata" => conn_status.metadata_service = status,
            "llm" => conn_status.llm_service = status,
            "template" => conn_status.template_service = status,
            _ => {}
        }
        conn_status.determine_mode();
    }

    /// Get network check interval
    pub fn network_check_interval(&self) -> Duration {
        self.network_check_interval
    }

    /// Get service check interval
    pub fn service_check_interval(&self) -> Duration {
        self.service_check_interval
    }

    /// Get service timeout
    pub fn service_timeout(&self) -> Duration {
        self.service_timeout
    }

    /// Check if currently in offline mode
    pub fn is_offline(&self) -> bool {
        self.get_status().mode == OperationalMode::Offline
    }

    /// Check if currently in degraded mode
    pub fn is_degraded(&self) -> bool {
        self.get_status().mode == OperationalMode::Degraded
    }

    /// Check if currently in full mode
    pub fn is_full(&self) -> bool {
        self.get_status().mode == OperationalMode::Full
    }
}

impl Default for ConnectivityMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connectivity_status_creation() {
        let status = ConnectivityStatus::new();
        assert!(status.network_available);
        assert_eq!(status.metadata_service, ServiceStatus::Available);
        assert_eq!(status.llm_service, ServiceStatus::Available);
        assert_eq!(status.template_service, ServiceStatus::Available);
        assert_eq!(status.mode, OperationalMode::Full);
    }

    #[test]
    fn test_mode_determination_offline() {
        let mut status = ConnectivityStatus::new();
        status.network_available = false;
        status.determine_mode();
        assert_eq!(status.mode, OperationalMode::Offline);
    }

    #[test]
    fn test_mode_determination_degraded() {
        let mut status = ConnectivityStatus::new();
        status.network_available = true;
        status.metadata_service = ServiceStatus::Unavailable;
        status.determine_mode();
        assert_eq!(status.mode, OperationalMode::Degraded);
    }

    #[test]
    fn test_mode_determination_full() {
        let mut status = ConnectivityStatus::new();
        status.network_available = true;
        status.metadata_service = ServiceStatus::Available;
        status.template_service = ServiceStatus::Available;
        status.determine_mode();
        assert_eq!(status.mode, OperationalMode::Full);
    }

    #[test]
    fn test_connectivity_monitor_creation() {
        let monitor = ConnectivityMonitor::new();
        let status = monitor.get_status();
        assert_eq!(status.mode, OperationalMode::Full);
    }

    #[test]
    fn test_connectivity_monitor_offline() {
        let monitor = ConnectivityMonitor::new();
        monitor.set_network_available(false);
        assert!(monitor.is_offline());
        assert!(!monitor.is_degraded());
        assert!(!monitor.is_full());
    }

    #[test]
    fn test_connectivity_monitor_degraded() {
        let monitor = ConnectivityMonitor::new();
        monitor.set_service_status("metadata", ServiceStatus::Unavailable);
        assert!(!monitor.is_offline());
        assert!(monitor.is_degraded());
        assert!(!monitor.is_full());
    }

    #[test]
    fn test_connectivity_monitor_full() {
        let monitor = ConnectivityMonitor::new();
        monitor.set_network_available(true);
        monitor.set_service_status("metadata", ServiceStatus::Available);
        monitor.set_service_status("template", ServiceStatus::Available);
        assert!(!monitor.is_offline());
        assert!(!monitor.is_degraded());
        assert!(monitor.is_full());
    }

    #[test]
    fn test_mode_change_detection() {
        let mut status = ConnectivityStatus::new();
        let original_mode = status.mode;
        status.network_available = false;
        status.determine_mode();
        assert!(status.mode_changed(original_mode));
    }

    #[test]
    fn test_operational_mode_display() {
        assert_eq!(OperationalMode::Full.to_string(), "FULL");
        assert_eq!(OperationalMode::Degraded.to_string(), "DEGRADED");
        assert_eq!(OperationalMode::Offline.to_string(), "OFFLINE");
    }

    #[test]
    fn test_service_status_display() {
        assert_eq!(ServiceStatus::Available.to_string(), "✓ Available");
        assert_eq!(ServiceStatus::Unavailable.to_string(), "✗ Unavailable");
        assert_eq!(ServiceStatus::Unknown.to_string(), "? Unknown");
    }
}
