#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_indicator_full() {
        let indicator = ModeIndicator::from_mode(OperationalMode::Full);
        assert_eq!(indicator.mode, OperationalMode::Full);
        assert_eq!(indicator.symbol, "✓");
        assert_eq!(indicator.color, "green");
    }

    #[test]
    fn test_mode_indicator_degraded() {
        let indicator = ModeIndicator::from_mode(OperationalMode::Degraded);
        assert_eq!(indicator.mode, OperationalMode::Degraded);
        assert_eq!(indicator.symbol, "⚠");
        assert_eq!(indicator.color, "yellow");
    }

    #[test]
    fn test_mode_indicator_offline() {
        let indicator = ModeIndicator::from_mode(OperationalMode::Offline);
        assert_eq!(indicator.mode, OperationalMode::Offline);
        assert_eq!(indicator.symbol, "✗");
        assert_eq!(indicator.color, "red");
    }

    #[test]
    fn test_service_indicator() {
        let indicator = ServiceIndicator::new("Metadata".to_string(), ServiceStatus::Available);
        assert_eq!(indicator.name, "Metadata");
        assert_eq!(indicator.status, ServiceStatus::Available);
        assert_eq!(indicator.symbol, "✓");
    }

    #[test]
    fn test_queued_operations_display() {
        let stats = QueueStatistics {
            total_operations: 5,
            pending_count: 3,
            processing_count: 1,
            failed_count: 1,
            completed_count: 0,
            average_retries: 0.5,
        };

        let display = QueuedOperationsDisplay::from_statistics(&stats);
        assert_eq!(display.total, 5);
        assert_eq!(display.pending, 3);
        assert_eq!(display.processing, 1);
        assert_eq!(display.failed, 1);
    }

    #[test]
    fn test_sync_status_display() {
        let mut display = SyncStatusDisplay::new();
        assert!(!display.in_progress);
        assert_eq!(display.progress, 0);

        display.in_progress = true;
        display.update_progress(5, 10, 0);
        assert_eq!(display.progress, 50);
    }

    #[test]
    fn test_sync_status_complete() {
        let mut display = SyncStatusDisplay::new();
        display.mark_complete(0);
        assert!(!display.in_progress);
        assert_eq!(display.conflicts, 0);
    }

    #[test]
    fn test_sync_status_failed() {
        let mut display = SyncStatusDisplay::new();
        display.mark_failed("Connection timeout".to_string());
        assert!(!display.in_progress);
        assert!(display.message.contains("Connection timeout"));
    }

    #[test]
    fn test_mode_indicator_cli_display() {
        let indicator = ModeIndicator::from_mode(OperationalMode::Full);
        let display = indicator.cli_display();
        assert!(display.contains("✓"));
        assert!(display.contains("FULL MODE"));
    }

    #[test]
    fn test_dashboard_display_creation() {
        let connectivity = ConnectivityStatus::new();
        let queue_stats = QueueStatistics {
            total_operations: 0,
            pending_count: 0,
            processing_count: 0,
            failed_count: 0,
            completed_count: 0,
            average_retries: 0.0,
        };

        let dashboard =
            DashboardDisplay::new("test-workspace".to_string(), &connectivity, &queue_stats);

        assert_eq!(dashboard.workspace_name, "test-workspace");
        assert_eq!(dashboard.mode_indicator.mode, OperationalMode::Full);
    }
}

