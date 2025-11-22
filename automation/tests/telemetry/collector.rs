#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_creation() {
        let collector = MetricsCollector::new(1000, 100);
        assert_eq!(collector.metrics_count().unwrap(), 0);
    }

    #[test]
    fn test_record_metric() {
        let collector = MetricsCollector::new(1000, 100);
        let metric = Metric::counter("test", 42);
        collector.record(metric).unwrap();
        assert_eq!(collector.metrics_count().unwrap(), 1);
    }

    #[test]
    fn test_circular_buffer() {
        let collector = MetricsCollector::new(5, 100);
        for i in 0..10 {
            let metric = Metric::counter("test", i);
            collector.record(metric).unwrap();
        }
        assert_eq!(collector.metrics_count().unwrap(), 5);
    }

    #[test]
    fn test_flush() {
        let collector = MetricsCollector::new(1000, 100);
        collector.record(Metric::counter("test", 42)).unwrap();
        let flushed = collector.flush().unwrap();
        assert_eq!(flushed.len(), 1);
        assert_eq!(collector.metrics_count().unwrap(), 0);
    }

    #[test]
    fn test_timer() {
        let collector = MetricsCollector::new(1000, 100);
        let timer = Timer::new("test_operation");
        std::thread::sleep(std::time::Duration::from_millis(10));
        let ms = timer.record(&collector).unwrap();
        assert!(ms >= 10);
    }
}

