#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metric_creation() {
        let metric = Metric::counter("test_counter", 42)
            .with_tag("operation", "generation")
            .with_description("Test counter");

        assert_eq!(metric.name, "test_counter");
        assert_eq!(metric.metric_type, MetricType::Counter);
        assert_eq!(metric.tags.get("operation").unwrap(), "generation");
    }

    #[test]
    fn test_aggregated_metric() {
        let samples = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let agg = AggregatedMetric::from_samples("test", samples, 1000, 2000, HashMap::new());

        assert_eq!(agg.count, 5);
        assert_eq!(agg.sum, 15.0);
        assert_eq!(agg.mean, 3.0);
        assert_eq!(agg.min, 1.0);
        assert_eq!(agg.max, 5.0);
    }

    #[test]
    fn test_percentile_calculation() {
        let samples = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        assert_eq!(percentile(&samples, 50), 5.0);
        assert_eq!(percentile(&samples, 95), 10.0);
        assert_eq!(percentile(&samples, 99), 10.0);
    }
}

