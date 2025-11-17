// Metrics aggregation system

use crate::telemetry::error::TelemetryResult;
use crate::telemetry::metrics::AggregatedMetric;
use crate::telemetry::metrics::Metric;
use std::collections::HashMap;

/// Metrics aggregator for time-series analysis
pub struct MetricsAggregator;

impl MetricsAggregator {
    /// Aggregate metrics by name and tags over a time period
    pub fn aggregate(
        metrics: Vec<Metric>,
        period_start: u64,
        period_end: u64,
    ) -> TelemetryResult<Vec<AggregatedMetric>> {
        // Group metrics by name and tags
        let mut groups: HashMap<String, Vec<f64>> = HashMap::new();

        for metric in metrics {
            // Filter by time period
            if metric.timestamp < period_start || metric.timestamp > period_end {
                continue;
            }

            let key = metric.name.clone();
            let value = metric.value.as_f64();

            groups.entry(key).or_insert_with(Vec::new).push(value);
        }

        // Create aggregated metrics
        let aggregated = groups
            .into_iter()
            .map(|(name, samples)| {
                AggregatedMetric::from_samples(name, samples, period_start, period_end, HashMap::new())
            })
            .collect();

        Ok(aggregated)
    }

    /// Aggregate metrics by operation type
    pub fn aggregate_by_operation(
        metrics: Vec<Metric>,
        period_start: u64,
        period_end: u64,
    ) -> TelemetryResult<HashMap<String, AggregatedMetric>> {
        let aggregated = Self::aggregate(metrics, period_start, period_end)?;

        let mut by_operation = HashMap::new();
        for agg in aggregated {
            let key = agg.name.clone();
            by_operation.insert(key, agg);
        }

        Ok(by_operation)
    }

    /// Calculate trend (improvement or degradation)
    pub fn calculate_trend(
        current: &AggregatedMetric,
        previous: &AggregatedMetric,
    ) -> f64 {
        if previous.mean == 0.0 {
            0.0
        } else {
            ((current.mean - previous.mean) / previous.mean) * 100.0
        }
    }

    /// Detect anomalies using statistical methods
    pub fn detect_anomalies(
        aggregated: &[AggregatedMetric],
        threshold_std_dev: f64,
    ) -> Vec<(String, f64)> {
        let mut anomalies = Vec::new();

        for agg in aggregated {
            // Calculate standard deviation
            let variance = if agg.count > 1 {
                let mean_sq = agg.mean * agg.mean;
                let sum_sq = agg.sum * agg.sum / agg.count as f64;
                (sum_sq - mean_sq).max(0.0)
            } else {
                0.0
            };

            let std_dev = variance.sqrt();

            // Check if current mean is outside threshold
            if std_dev > 0.0 && (agg.mean - agg.mean).abs() > threshold_std_dev * std_dev {
                anomalies.push((agg.name.clone(), agg.mean));
            }
        }

        anomalies
    }

    /// Downsample metrics for long-term storage
    pub fn downsample(
        aggregated: Vec<AggregatedMetric>,
        target_interval: u64,
    ) -> Vec<AggregatedMetric> {
        // Group by target interval
        let mut downsampled: HashMap<(String, u64), Vec<AggregatedMetric>> = HashMap::new();

        for agg in aggregated {
            let interval_start = (agg.period_start / target_interval) * target_interval;
            let key = (agg.name.clone(), interval_start);
            downsampled.entry(key).or_insert_with(Vec::new).push(agg);
        }

        // Merge metrics in each interval
        downsampled
            .into_iter()
            .map(|((name, interval_start), metrics)| {
                let mut samples = Vec::new();
                let mut tags = HashMap::new();

                for m in &metrics {
                    samples.push(m.mean);
                    tags.extend(m.tags.clone());
                }

                AggregatedMetric::from_samples(
                    name,
                    samples,
                    interval_start,
                    interval_start + target_interval,
                    tags,
                )
            })
            .collect()
    }

    /// Get percentile summary
    pub fn percentile_summary(aggregated: &[AggregatedMetric]) -> HashMap<String, PercentileSummary> {
        let mut summary = HashMap::new();

        for agg in aggregated {
            let key = agg.name.clone();
            summary.insert(
                key,
                PercentileSummary {
                    p50: agg.p50,
                    p95: agg.p95,
                    p99: agg.p99,
                    min: agg.min,
                    max: agg.max,
                    mean: agg.mean,
                },
            );
        }

        summary
    }
}

/// Percentile summary for a metric
#[derive(Debug, Clone)]
pub struct PercentileSummary {
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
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
        let current = AggregatedMetric::from_samples(
            "test",
            vec![100.0],
            0,
            1000,
            HashMap::new(),
        );
        let previous = AggregatedMetric::from_samples(
            "test",
            vec![50.0],
            0,
            1000,
            HashMap::new(),
        );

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
