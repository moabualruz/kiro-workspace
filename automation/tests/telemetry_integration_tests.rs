// Integration tests for telemetry and analytics system

use std::collections::HashMap;
use workspace_tools::infrastructure::telemetry::aggregator::MetricsAggregator;
use workspace_tools::infrastructure::telemetry::collector::{MetricsCollector, Timer};
use workspace_tools::infrastructure::telemetry::metrics::{AggregatedMetric, Metric, MetricValue};
use workspace_tools::infrastructure::telemetry::privacy::{
    PrivacyLevel, PrivacyProtector, RetentionPolicy,
};
use workspace_tools::infrastructure::telemetry::reporter::AnalyticsReporter;

#[test]
fn test_telemetry_collection_workflow() {
    // Create collector
    let collector = MetricsCollector::new(1000, 100);

    // Record various metrics
    let mut tags = HashMap::new();
    tags.insert("operation".to_string(), "generation".to_string());
    tags.insert("project".to_string(), "test-project".to_string());

    collector
        .record_counter("generations_total", 5, tags.clone())
        .unwrap();

    collector
        .record_duration("generation_duration_ms", 250, tags.clone())
        .unwrap();

    collector
        .record_gauge("active_operations", 2.0, tags.clone())
        .unwrap();

    // Verify metrics were collected
    assert_eq!(collector.metrics_count().unwrap(), 3);

    // Flush metrics
    let flushed = collector.flush().unwrap();
    assert_eq!(flushed.len(), 3);
    assert_eq!(collector.metrics_count().unwrap(), 0);
}

#[test]
fn test_metrics_aggregation() {
    // Create metrics
    let metrics = vec![
        Metric::duration("generation_time", 100).with_tag("operation", "gen"),
        Metric::duration("generation_time", 150).with_tag("operation", "gen"),
        Metric::duration("generation_time", 200).with_tag("operation", "gen"),
    ];

    // Aggregate
    let aggregated = MetricsAggregator::aggregate(metrics, 0, 1000).unwrap();

    assert_eq!(aggregated.len(), 1);
    assert_eq!(aggregated[0].count, 3);
    assert_eq!(aggregated[0].sum, 450.0);
    assert_eq!(aggregated[0].mean, 150.0);
    assert_eq!(aggregated[0].min, 100.0);
    assert_eq!(aggregated[0].max, 200.0);
}

#[test]
fn test_analytics_reporting() {
    // Create aggregated metrics
    let aggregated = vec![
        AggregatedMetric::from_samples(
            "generation_duration_ms",
            vec![100.0, 150.0, 200.0],
            0,
            1000,
            HashMap::new(),
        ),
        AggregatedMetric::from_samples(
            "active_operations",
            vec![1.0, 2.0, 3.0],
            0,
            1000,
            HashMap::new(),
        ),
    ];

    // Generate dashboard
    let dashboard = AnalyticsReporter::generate_dashboard(&aggregated).unwrap();
    assert_eq!(dashboard.active_operations, 2);

    // Format as CSV
    let csv = AnalyticsReporter::format_csv(&aggregated).unwrap();
    assert!(csv.contains("generation_duration_ms"));
    assert!(csv.contains("active_operations"));

    // Format as JSON
    let json = AnalyticsReporter::format_json(&aggregated).unwrap();
    assert!(json.contains("generation_duration_ms"));
}

#[test]
fn test_privacy_protection() {
    let protector = PrivacyProtector::new(PrivacyLevel::Hashed, "test-salt");

    let mut metric = Metric::counter("test", 42);
    metric
        .tags
        .insert("project_id".to_string(), "my-project".to_string());

    let protected = protector.protect_metric(metric).unwrap();

    // Project ID should be hashed
    assert_ne!(protected.tags.get("project_id").unwrap(), "my-project");
}

#[test]
fn test_privacy_aggregation_level() {
    let protector = PrivacyProtector::new(PrivacyLevel::Aggregated, "test-salt");

    let mut metric = Metric::counter("test", 42);
    metric
        .tags
        .insert("project_id".to_string(), "my-project".to_string());
    metric
        .tags
        .insert("operation".to_string(), "generation".to_string());

    let protected = protector.protect_metric(metric).unwrap();

    // Project ID should be removed
    assert!(!protected.tags.contains_key("project_id"));
    // Operation should be kept
    assert!(protected.tags.contains_key("operation"));
}

#[test]
fn test_privacy_validation() {
    let protector = PrivacyProtector::with_defaults();

    // Valid metric
    let mut valid_metric = Metric::counter("test", 42);
    valid_metric
        .tags
        .insert("operation".to_string(), "generation".to_string());
    assert!(protector.validate_metric(&valid_metric).is_ok());

    // Invalid metric with API key
    let mut invalid_metric = Metric::counter("test", 42);
    invalid_metric
        .tags
        .insert("api_key".to_string(), "secret123".to_string());
    assert!(protector.validate_metric(&invalid_metric).is_err());
}

#[test]
fn test_retention_policy() {
    let policy = RetentionPolicy::with_defaults();

    // Raw metrics should be retained for 7 days
    assert!(policy.should_retain(5, "raw"));
    assert!(!policy.should_retain(10, "raw"));

    // Hourly metrics should be retained for 30 days
    assert!(policy.should_retain(25, "hourly"));
    assert!(!policy.should_retain(35, "hourly"));

    // Yearly metrics should be retained indefinitely
    assert!(policy.should_retain(1000, "yearly"));
}

#[test]
fn test_timer_measurement() {
    let collector = MetricsCollector::new(1000, 100);

    let timer = Timer::new("test_operation");
    std::thread::sleep(std::time::Duration::from_millis(50));
    let ms = timer.record(&collector).unwrap();

    assert!(ms >= 50);
    assert_eq!(collector.metrics_count().unwrap(), 1);
}

#[test]
fn test_batch_processing() {
    let collector = MetricsCollector::new(1000, 5);

    // Add metrics
    for i in 0..10 {
        collector.record_counter("test", i, HashMap::new()).unwrap();
    }

    // Get batch (should return 5)
    let batch = collector.get_batch().unwrap();
    assert_eq!(batch.len(), 5);

    // Remove batch
    collector.remove_batch(5).unwrap();
    assert_eq!(collector.metrics_count().unwrap(), 5);
}

#[test]
fn test_circular_buffer() {
    let collector = MetricsCollector::new(5, 100);

    // Add 10 metrics to a buffer that holds 5
    for i in 0..10 {
        collector.record_counter("test", i, HashMap::new()).unwrap();
    }

    // Should only have 5 metrics (oldest 5 removed)
    assert_eq!(collector.metrics_count().unwrap(), 5);

    let metrics = collector.get_metrics().unwrap();
    // Should have the last 5 metrics (5-9)
    if let MetricValue::Counter(v) = &metrics[0].value {
        assert!(*v >= 5);
    }
}

#[test]
fn test_percentile_calculation() {
    let samples = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let agg = AggregatedMetric::from_samples("test", samples, 0, 1000, HashMap::new());

    assert_eq!(agg.p50, 5.0);
    assert_eq!(agg.p95, 10.0);
    assert_eq!(agg.p99, 10.0);
}

#[test]
fn test_trend_analysis() {
    let current =
        AggregatedMetric::from_samples("generation_time", vec![150.0], 0, 1000, HashMap::new());

    let previous =
        AggregatedMetric::from_samples("generation_time", vec![100.0], 0, 1000, HashMap::new());

    let trend = MetricsAggregator::calculate_trend(&current, &previous);
    assert_eq!(trend, 50.0); // 50% increase
}

#[test]
fn test_downsampling() {
    let aggregated = vec![
        AggregatedMetric::from_samples("test", vec![10.0], 0, 100, HashMap::new()),
        AggregatedMetric::from_samples("test", vec![20.0], 100, 200, HashMap::new()),
        AggregatedMetric::from_samples("test", vec![30.0], 200, 300, HashMap::new()),
    ];

    let downsampled = MetricsAggregator::downsample(aggregated, 1000);
    assert_eq!(downsampled.len(), 1);
    assert_eq!(downsampled[0].count, 3);
}

#[test]
fn test_executive_summary_generation() {
    let aggregated = vec![
        AggregatedMetric::from_samples(
            "projects_created",
            vec![10.0, 15.0, 20.0],
            0,
            1000,
            HashMap::new(),
        ),
        AggregatedMetric::from_samples(
            "generations_total",
            vec![50.0, 60.0, 70.0],
            0,
            1000,
            HashMap::new(),
        ),
    ];

    let summary =
        AnalyticsReporter::generate_executive_summary(&aggregated, "January 2024").unwrap();
    assert_eq!(summary.period, "January 2024");
    assert_eq!(summary.total_projects_created, 45);
    assert_eq!(summary.total_generations, 180);
}

#[test]
fn test_anomaly_detection() {
    let aggregated = vec![
        AggregatedMetric::from_samples("generation_time", vec![100.0], 0, 1000, HashMap::new()),
        AggregatedMetric::from_samples("memory_usage", vec![5000.0], 0, 1000, HashMap::new()),
    ];

    let mut thresholds = HashMap::new();
    thresholds.insert("generation_time".to_string(), (50.0, 200.0));
    thresholds.insert("memory_usage".to_string(), (100.0, 1000.0));

    let alerts = AnalyticsReporter::detect_anomalies(&aggregated, &thresholds).unwrap();
    assert_eq!(alerts.len(), 1); // memory_usage is anomalous
}

#[test]
fn test_full_telemetry_pipeline() {
    // 1. Collect metrics
    let collector = MetricsCollector::new(1000, 100);

    for i in 0..5 {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "generation".to_string());
        collector
            .record_duration("generation_time", 100 + i * 10, tags)
            .unwrap();
    }

    // 2. Flush and aggregate
    let metrics = collector.flush().unwrap();
    let aggregated = MetricsAggregator::aggregate(metrics, 0, 1000).unwrap();

    // 3. Protect privacy
    let protector = PrivacyProtector::with_defaults();
    let _protected = protector
        .protect_metrics(
            aggregated
                .iter()
                .map(|a| Metric::duration(&a.name, a.mean as u64))
                .collect(),
        )
        .unwrap();

    // 4. Generate reports
    let dashboard = AnalyticsReporter::generate_dashboard(&aggregated).unwrap();
    assert!(dashboard.avg_generation_time_ms > 0.0);

    let csv = AnalyticsReporter::format_csv(&aggregated).unwrap();
    assert!(!csv.is_empty());
}
