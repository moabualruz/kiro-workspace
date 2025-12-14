#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_record_generation() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.record_generation(150, true).await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.total_generations, 2);
        assert_eq!(metrics.total_time_ms, 250);
        assert_eq!(metrics.min_time_ms, 100);
        assert_eq!(metrics.max_time_ms, 150);
    }

    #[tokio::test]
    async fn test_record_error() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.record_generation(150, false).await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.error_count, 1);
    }

    #[tokio::test]
    async fn test_reset() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.reset().await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.total_generations, 0);
    }
}

