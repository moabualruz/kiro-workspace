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

