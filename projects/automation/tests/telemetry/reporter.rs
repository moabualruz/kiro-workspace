#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_dashboard() {
        let aggregated = vec![
            AggregatedMetric::from_samples(
                "generation_queue_depth",
                vec![5.0],
                0,
                1000,
                HashMap::new(),
            ),
            AggregatedMetric::from_samples("active_operations", vec![3.0], 0, 1000, HashMap::new()),
        ];

        let dashboard = AnalyticsReporter::generate_dashboard(&aggregated).unwrap();
        assert_eq!(dashboard.generation_queue_depth, 5);
        assert_eq!(dashboard.active_operations, 3);
    }

    #[test]
    fn test_format_csv() {
        let aggregated = vec![AggregatedMetric::from_samples(
            "test",
            vec![1.0, 2.0, 3.0],
            0,
            1000,
            HashMap::new(),
        )];

        let csv = AnalyticsReporter::format_csv(&aggregated).unwrap();
        assert!(csv.contains("test"));
        assert!(csv.contains("3")); // count
    }
}

