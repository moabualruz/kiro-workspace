// Metrics data types and structures

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Metric types supported by the telemetry system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetricType {
    /// Counter: monotonically increasing value
    Counter,
    /// Gauge: current value that can go up or down
    Gauge,
    /// Histogram: distribution of values
    Histogram,
    /// Duration: time measurement in milliseconds
    Duration,
}

/// Metric value types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricValue {
    /// Integer counter value
    Counter(u64),
    /// Floating point gauge value
    Gauge(f64),
    /// Histogram with samples
    Histogram(Vec<f64>),
    /// Duration in milliseconds
    Duration(u64),
}

impl MetricValue {
    /// Get numeric representation for aggregation
    pub fn as_f64(&self) -> f64 {
        match self {
            MetricValue::Counter(v) => *v as f64,
            MetricValue::Gauge(v) => *v,
            MetricValue::Histogram(samples) => {
                if samples.is_empty() {
                    0.0
                } else {
                    samples.iter().sum::<f64>() / samples.len() as f64
                }
            }
            MetricValue::Duration(ms) => *ms as f64,
        }
    }
}

/// A single metric measurement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    /// Metric name (e.g., "generation_duration", "entity_count")
    pub name: String,

    /// Metric type
    pub metric_type: MetricType,

    /// Metric value
    pub value: MetricValue,

    /// Timestamp (Unix seconds)
    pub timestamp: u64,

    /// Tags for filtering and grouping
    pub tags: HashMap<String, String>,

    /// Optional description
    pub description: Option<String>,
}

impl Metric {
    /// Create a new metric
    pub fn new(name: impl Into<String>, metric_type: MetricType, value: MetricValue) -> Self {
        Self {
            name: name.into(),
            metric_type,
            value,
            timestamp: current_timestamp(),
            tags: HashMap::new(),
            description: None,
        }
    }

    /// Add a tag to the metric
    pub fn with_tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }

    /// Add multiple tags
    pub fn with_tags(mut self, tags: HashMap<String, String>) -> Self {
        self.tags.extend(tags);
        self
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Create a counter metric
    pub fn counter(name: impl Into<String>, value: u64) -> Self {
        Self::new(name, MetricType::Counter, MetricValue::Counter(value))
    }

    /// Create a gauge metric
    pub fn gauge(name: impl Into<String>, value: f64) -> Self {
        Self::new(name, MetricType::Gauge, MetricValue::Gauge(value))
    }

    /// Create a duration metric (in milliseconds)
    pub fn duration(name: impl Into<String>, ms: u64) -> Self {
        Self::new(name, MetricType::Duration, MetricValue::Duration(ms))
    }

    /// Create a histogram metric
    pub fn histogram(name: impl Into<String>, samples: Vec<f64>) -> Self {
        Self::new(name, MetricType::Histogram, MetricValue::Histogram(samples))
    }
}

/// Aggregated metrics over a time period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMetric {
    /// Metric name
    pub name: String,

    /// Time period start (Unix seconds)
    pub period_start: u64,

    /// Time period end (Unix seconds)
    pub period_end: u64,

    /// Count of measurements
    pub count: u64,

    /// Sum of values
    pub sum: f64,

    /// Minimum value
    pub min: f64,

    /// Maximum value
    pub max: f64,

    /// Mean value
    pub mean: f64,

    /// Median value (p50)
    pub p50: f64,

    /// 95th percentile
    pub p95: f64,

    /// 99th percentile
    pub p99: f64,

    /// Tags
    pub tags: HashMap<String, String>,
}

impl AggregatedMetric {
    /// Create aggregated metric from samples
    pub fn from_samples(
        name: impl Into<String>,
        samples: Vec<f64>,
        period_start: u64,
        period_end: u64,
        tags: HashMap<String, String>,
    ) -> Self {
        let count = samples.len() as u64;
        let sum: f64 = samples.iter().sum();
        let mean = if count > 0 { sum / count as f64 } else { 0.0 };

        let mut sorted = samples.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let min = sorted.first().copied().unwrap_or(0.0);
        let max = sorted.last().copied().unwrap_or(0.0);
        let p50 = percentile(&sorted, 50);
        let p95 = percentile(&sorted, 95);
        let p99 = percentile(&sorted, 99);

        Self {
            name: name.into(),
            period_start,
            period_end,
            count,
            sum,
            min,
            max,
            mean,
            p50,
            p95,
            p99,
            tags,
        }
    }
}

/// Calculate percentile from sorted samples
fn percentile(sorted: &[f64], percentile: u32) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }

    let index = ((percentile as f64 / 100.0) * sorted.len() as f64).ceil() as usize;
    let index = index.saturating_sub(1).min(sorted.len() - 1);
    sorted[index]
}

/// Get current Unix timestamp in seconds
pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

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
        let agg = AggregatedMetric::from_samples(
            "test",
            samples,
            1000,
            2000,
            HashMap::new(),
        );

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
