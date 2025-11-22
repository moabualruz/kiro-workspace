#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_aggregate_metrics() {
        let metrics = vec![
            Metric::counter("test", 10).with_tag("op", "gen"),
            Metric::counter("test", 20).with_tag("op", "gen"),
            Metric::counter("test", 30).with_tag("op", "gen"),
        ];

        let aggregated = MetricsAggregator::aggregate(metrics, 0, 1000).unwrap();
        assert_eq!(aggregated.len(), 1);
        assert_eq!(aggregated[0].count, 3);
        assert_eq!(aggregated[0].sum, 60.0);
        assert_eq!(aggregated[0].mean, 20.0);
    }

    #[test]
    fn test_calculate_trend() {
        let current = AggregatedMetric::from_samples("test", vec![100.0], 0, 1000, HashMap::new());
        let previous = AggregatedMetric::from_samples("test", vec![50.0], 0, 1000, HashMap::new());

        let trend = MetricsAggregator::calculate_trend(&current, &previous);
        assert_eq!(trend, 100.0); // 100% increase
    }

    #[test]
    fn test_downsample() {
        let aggregated = vec![
            AggregatedMetric::from_samples("test", vec![10.0], 0, 100, HashMap::new()),
            AggregatedMetric::from_samples("test", vec![20.0], 100, 200, HashMap::new()),
        ];

        let downsampled = MetricsAggregator::downsample(aggregated, 1000);
        assert_eq!(downsampled.len(), 1);
    }
}

