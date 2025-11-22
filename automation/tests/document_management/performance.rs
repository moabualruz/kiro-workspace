#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_record_upload() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.record_upload(150, true).await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 2);
        assert_eq!(metrics.upload_metrics.total_time_ms, 250);
        assert_eq!(metrics.upload_metrics.min_time_ms, 100);
        assert_eq!(metrics.upload_metrics.max_time_ms, 150);
        assert!(metrics.upload_metrics.avg_time_ms > 0.0);
    }

    #[tokio::test]
    async fn test_record_error() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.record_upload(150, false).await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 2);
        assert_eq!(metrics.upload_metrics.error_count, 1);
    }

    #[tokio::test]
    async fn test_reset() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.reset().await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 0);
    }

    #[test]
    fn test_operation_timer() {
        let timer = OperationTimer::start();
        std::thread::sleep(Duration::from_millis(10));
        let elapsed = timer.elapsed_ms();
        assert!(elapsed >= 10);
    }
}

