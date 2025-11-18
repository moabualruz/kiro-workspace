// Metrics collection system

use crate::telemetry::error::{TelemetryError, TelemetryResult};
use crate::telemetry::metrics::Metric;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Metrics collector for gathering telemetry data
pub struct MetricsCollector {
    /// In-memory metrics buffer
    metrics: Arc<Mutex<Vec<Metric>>>,

    /// Maximum metrics to keep in memory (circular buffer)
    max_metrics: usize,

    /// Batch size for flushing
    batch_size: usize,

    /// Enabled flag
    enabled: bool,
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new(max_metrics: usize, batch_size: usize) -> Self {
        Self {
            metrics: Arc::new(Mutex::new(Vec::with_capacity(batch_size))),
            max_metrics,
            batch_size,
            enabled: true,
        }
    }

    /// Create with default settings (10,000 metrics, 1,000 batch size)
    pub fn with_defaults() -> Self {
        Self::new(10_000, 1_000)
    }

    /// Enable or disable collection
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Record a metric
    pub fn record(&self, metric: Metric) -> TelemetryResult<()> {
        if !self.enabled {
            return Ok(());
        }

        let mut metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;

        metrics.push(metric);

        // Implement circular buffer: remove oldest if exceeding max
        if metrics.len() > self.max_metrics {
            let remove_count = metrics.len() - self.max_metrics;
            metrics.drain(0..remove_count);
        }

        Ok(())
    }

    /// Record a counter metric
    pub fn record_counter(
        &self,
        name: impl Into<String>,
        value: u64,
        tags: HashMap<String, String>,
    ) -> TelemetryResult<()> {
        let metric = Metric::counter(name, value).with_tags(tags);
        self.record(metric)
    }

    /// Record a gauge metric
    pub fn record_gauge(
        &self,
        name: impl Into<String>,
        value: f64,
        tags: HashMap<String, String>,
    ) -> TelemetryResult<()> {
        let metric = Metric::gauge(name, value).with_tags(tags);
        self.record(metric)
    }

    /// Record a duration metric (in milliseconds)
    pub fn record_duration(
        &self,
        name: impl Into<String>,
        ms: u64,
        tags: HashMap<String, String>,
    ) -> TelemetryResult<()> {
        let metric = Metric::duration(name, ms).with_tags(tags);
        self.record(metric)
    }

    /// Record a histogram metric
    pub fn record_histogram(
        &self,
        name: impl Into<String>,
        samples: Vec<f64>,
        tags: HashMap<String, String>,
    ) -> TelemetryResult<()> {
        let metric = Metric::histogram(name, samples).with_tags(tags);
        self.record(metric)
    }

    /// Get all collected metrics
    pub fn get_metrics(&self) -> TelemetryResult<Vec<Metric>> {
        let metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;
        Ok(metrics.clone())
    }

    /// Get metrics count
    pub fn metrics_count(&self) -> TelemetryResult<usize> {
        let metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;
        Ok(metrics.len())
    }

    /// Clear all metrics
    pub fn clear(&self) -> TelemetryResult<()> {
        let mut metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;
        metrics.clear();
        Ok(())
    }

    /// Flush metrics (get and clear)
    pub fn flush(&self) -> TelemetryResult<Vec<Metric>> {
        let mut metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;
        let flushed = metrics.drain(..).collect();
        Ok(flushed)
    }

    /// Get metrics ready for batch processing
    pub fn get_batch(&self) -> TelemetryResult<Vec<Metric>> {
        let metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;

        if metrics.len() >= self.batch_size {
            Ok(metrics.iter().take(self.batch_size).cloned().collect())
        } else {
            Ok(Vec::new())
        }
    }

    /// Remove processed metrics
    pub fn remove_batch(&self, count: usize) -> TelemetryResult<()> {
        let mut metrics = self.metrics.lock().map_err(|e| {
            TelemetryError::CollectionError(format!("Failed to acquire lock: {}", e))
        })?;

        if count <= metrics.len() {
            metrics.drain(0..count);
        }

        Ok(())
    }
}

/// Timer for measuring operation duration
pub struct Timer {
    start: Instant,
    name: String,
    tags: HashMap<String, String>,
}

impl Timer {
    /// Create a new timer
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
            tags: HashMap::new(),
        }
    }

    /// Add a tag
    pub fn with_tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }

    /// Get elapsed time in milliseconds
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// Record the timer to a collector
    pub fn record(self, collector: &MetricsCollector) -> TelemetryResult<u64> {
        let ms = self.elapsed_ms();
        collector.record_duration(&self.name, ms, self.tags)?;
        Ok(ms)
    }
}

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
