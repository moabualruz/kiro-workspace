#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let metrics = ProtocolMetrics::new();
        assert_eq!(metrics.message_count(), 0);
        assert_eq!(metrics.timeout_count(), 0);
        assert_eq!(metrics.error_count(), 0);
        assert_eq!(metrics.fallback_count(), 0);
        assert_eq!(metrics.success_count(), 0);
        assert_eq!(metrics.total_processing_time(), 0);
    }

    #[test]
    fn test_increment_message_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        assert_eq!(metrics.message_count(), 2);
    }

    #[test]
    fn test_increment_timeout_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_timeout_count();
        assert_eq!(metrics.timeout_count(), 1);
    }

    #[test]
    fn test_increment_error_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_error_count();
        metrics.increment_error_count();
        metrics.increment_error_count();
        assert_eq!(metrics.error_count(), 3);
    }

    #[test]
    fn test_increment_fallback_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_fallback_count();
        assert_eq!(metrics.fallback_count(), 1);
    }

    #[test]
    fn test_increment_success_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_success_count();
        metrics.increment_success_count();
        assert_eq!(metrics.success_count(), 2);
    }

    #[test]
    fn test_add_processing_time() {
        let metrics = ProtocolMetrics::new();
        metrics.add_processing_time(100);
        metrics.add_processing_time(200);
        assert_eq!(metrics.total_processing_time(), 300);
    }

    #[test]
    fn test_average_processing_time() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.add_processing_time(100);
        metrics.add_processing_time(200);
        assert_eq!(metrics.average_processing_time(), 150.0);
    }

    #[test]
    fn test_average_processing_time_no_messages() {
        let metrics = ProtocolMetrics::new();
        assert_eq!(metrics.average_processing_time(), 0.0);
    }

    #[test]
    fn test_timeout_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_timeout_count();
        assert_eq!(metrics.timeout_rate(), 20.0);
    }

    #[test]
    fn test_error_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_error_count();
        metrics.increment_error_count();
        assert_eq!(metrics.error_rate(), 40.0);
    }

    #[test]
    fn test_fallback_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_fallback_count();
        assert_eq!(metrics.fallback_rate(), 25.0);
    }

    #[test]
    fn test_success_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_success_count();
        metrics.increment_success_count();
        metrics.increment_success_count();
        assert_eq!(metrics.success_rate(), 75.0);
    }

    #[test]
    fn test_metrics_snapshot() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_success_count();
        metrics.increment_timeout_count();
        metrics.add_processing_time(100);

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.message_count, 2);
        assert_eq!(snapshot.success_count, 1);
        assert_eq!(snapshot.timeout_count, 1);
        assert_eq!(snapshot.average_processing_time, 50.0);
        assert_eq!(snapshot.success_rate, 50.0);
        assert_eq!(snapshot.timeout_rate, 50.0);
    }

    #[test]
    fn test_reset_metrics() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_timeout_count();
        metrics.increment_error_count();
        metrics.increment_fallback_count();
        metrics.increment_success_count();
        metrics.add_processing_time(500);

        metrics.reset();

        assert_eq!(metrics.message_count(), 0);
        assert_eq!(metrics.timeout_count(), 0);
        assert_eq!(metrics.error_count(), 0);
        assert_eq!(metrics.fallback_count(), 0);
        assert_eq!(metrics.success_count(), 0);
        assert_eq!(metrics.total_processing_time(), 0);
    }

    #[test]
    fn test_metrics_default() {
        let metrics = ProtocolMetrics::default();
        assert_eq!(metrics.message_count(), 0);
    }

    #[test]
    fn test_metrics_clone() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        let cloned = metrics.clone();
        assert_eq!(cloned.message_count(), 1);
        cloned.increment_message_count();
        assert_eq!(metrics.message_count(), 2);
    }

    #[test]
    fn test_metrics_snapshot_serialization() {
        let snapshot = MetricsSnapshot {
            message_count: 100,
            timeout_count: 5,
            error_count: 2,
            fallback_count: 1,
            success_count: 92,
            average_processing_time: 45.5,
            message_throughput: 100.0,
            timeout_rate: 5.0,
            error_rate: 2.0,
            fallback_rate: 1.0,
            success_rate: 92.0,
        };

        let json = serde_json::to_string(&snapshot).unwrap();
        let deserialized: MetricsSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.message_count, 100);
        assert_eq!(deserialized.success_rate, 92.0);
    }
}

