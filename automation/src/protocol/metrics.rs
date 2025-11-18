//! Metrics for AI-Automation Protocol

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Protocol metrics for monitoring and observability
#[derive(Debug, Clone)]
pub struct ProtocolMetrics {
    /// Total number of messages processed
    message_count: Arc<AtomicU64>,
    /// Number of timeout events
    timeout_count: Arc<AtomicU64>,
    /// Number of error events
    error_count: Arc<AtomicU64>,
    /// Number of fallback events
    fallback_count: Arc<AtomicU64>,
    /// Number of successful responses
    success_count: Arc<AtomicU64>,
    /// Total processing time in milliseconds
    total_processing_time: Arc<AtomicU64>,
}

/// Metrics snapshot for reporting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    /// Total messages processed
    pub message_count: u64,
    /// Total timeout events
    pub timeout_count: u64,
    /// Total error events
    pub error_count: u64,
    /// Total fallback events
    pub fallback_count: u64,
    /// Total successful responses
    pub success_count: u64,
    /// Average processing time in milliseconds
    pub average_processing_time: f64,
    /// Message throughput (messages per second)
    pub message_throughput: f64,
    /// Timeout rate (percentage)
    pub timeout_rate: f64,
    /// Error rate (percentage)
    pub error_rate: f64,
    /// Fallback rate (percentage)
    pub fallback_rate: f64,
    /// Success rate (percentage)
    pub success_rate: f64,
}

impl ProtocolMetrics {
    /// Creates new metrics
    pub fn new() -> Self {
        Self {
            message_count: Arc::new(AtomicU64::new(0)),
            timeout_count: Arc::new(AtomicU64::new(0)),
            error_count: Arc::new(AtomicU64::new(0)),
            fallback_count: Arc::new(AtomicU64::new(0)),
            success_count: Arc::new(AtomicU64::new(0)),
            total_processing_time: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Increments message count
    pub fn increment_message_count(&self) {
        self.message_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments timeout count
    pub fn increment_timeout_count(&self) {
        self.timeout_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments error count
    pub fn increment_error_count(&self) {
        self.error_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments fallback count
    pub fn increment_fallback_count(&self) {
        self.fallback_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments success count
    pub fn increment_success_count(&self) {
        self.success_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Adds processing time in milliseconds
    pub fn add_processing_time(&self, millis: u64) {
        self.total_processing_time
            .fetch_add(millis, Ordering::Relaxed);
    }

    /// Gets message count
    pub fn message_count(&self) -> u64 {
        self.message_count.load(Ordering::Relaxed)
    }

    /// Gets timeout count
    pub fn timeout_count(&self) -> u64 {
        self.timeout_count.load(Ordering::Relaxed)
    }

    /// Gets error count
    pub fn error_count(&self) -> u64 {
        self.error_count.load(Ordering::Relaxed)
    }

    /// Gets fallback count
    pub fn fallback_count(&self) -> u64 {
        self.fallback_count.load(Ordering::Relaxed)
    }

    /// Gets success count
    pub fn success_count(&self) -> u64 {
        self.success_count.load(Ordering::Relaxed)
    }

    /// Gets total processing time in milliseconds
    pub fn total_processing_time(&self) -> u64 {
        self.total_processing_time.load(Ordering::Relaxed)
    }

    /// Gets average processing time in milliseconds
    pub fn average_processing_time(&self) -> f64 {
        let total_time = self.total_processing_time();
        let count = self.message_count();
        if count == 0 {
            0.0
        } else {
            total_time as f64 / count as f64
        }
    }

    /// Gets timeout rate as percentage
    pub fn timeout_rate(&self) -> f64 {
        let count = self.message_count();
        if count == 0 {
            0.0
        } else {
            (self.timeout_count() as f64 / count as f64) * 100.0
        }
    }

    /// Gets error rate as percentage
    pub fn error_rate(&self) -> f64 {
        let count = self.message_count();
        if count == 0 {
            0.0
        } else {
            (self.error_count() as f64 / count as f64) * 100.0
        }
    }

    /// Gets fallback rate as percentage
    pub fn fallback_rate(&self) -> f64 {
        let count = self.message_count();
        if count == 0 {
            0.0
        } else {
            (self.fallback_count() as f64 / count as f64) * 100.0
        }
    }

    /// Gets success rate as percentage
    pub fn success_rate(&self) -> f64 {
        let count = self.message_count();
        if count == 0 {
            0.0
        } else {
            (self.success_count() as f64 / count as f64) * 100.0
        }
    }

    /// Gets a snapshot of current metrics
    pub fn snapshot(&self) -> MetricsSnapshot {
        let message_count = self.message_count();
        MetricsSnapshot {
            message_count,
            timeout_count: self.timeout_count(),
            error_count: self.error_count(),
            fallback_count: self.fallback_count(),
            success_count: self.success_count(),
            average_processing_time: self.average_processing_time(),
            message_throughput: self.message_throughput(),
            timeout_rate: self.timeout_rate(),
            error_rate: self.error_rate(),
            fallback_rate: self.fallback_rate(),
            success_rate: self.success_rate(),
        }
    }

    /// Gets message throughput (messages per second)
    /// Note: This is a simplified calculation without time tracking
    pub fn message_throughput(&self) -> f64 {
        // In a real implementation, this would track time elapsed
        // For now, return message count as a placeholder
        self.message_count() as f64
    }

    /// Resets all metrics
    pub fn reset(&self) {
        self.message_count.store(0, Ordering::Relaxed);
        self.timeout_count.store(0, Ordering::Relaxed);
        self.error_count.store(0, Ordering::Relaxed);
        self.fallback_count.store(0, Ordering::Relaxed);
        self.success_count.store(0, Ordering::Relaxed);
        self.total_processing_time.store(0, Ordering::Relaxed);
    }
}

impl Default for ProtocolMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let metrics = ProtocolMetrics::new();
        assert_eq!(metrics.message_count(), 0);
        assert_eq!(metrics.timeout_count(), 0);
        assert_eq!(metrics.error_count(), 0);
        assert_eq!(metrics.fallback_count(), 0);
        assert_eq!(metrics.success_count(), 0);
        assert_eq!(metrics.total_processing_time(), 0);
    }

    #[test]
    fn test_increment_message_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        assert_eq!(metrics.message_count(), 2);
    }

    #[test]
    fn test_increment_timeout_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_timeout_count();
        assert_eq!(metrics.timeout_count(), 1);
    }

    #[test]
    fn test_increment_error_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_error_count();
        metrics.increment_error_count();
        metrics.increment_error_count();
        assert_eq!(metrics.error_count(), 3);
    }

    #[test]
    fn test_increment_fallback_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_fallback_count();
        assert_eq!(metrics.fallback_count(), 1);
    }

    #[test]
    fn test_increment_success_count() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_success_count();
        metrics.increment_success_count();
        assert_eq!(metrics.success_count(), 2);
    }

    #[test]
    fn test_add_processing_time() {
        let metrics = ProtocolMetrics::new();
        metrics.add_processing_time(100);
        metrics.add_processing_time(200);
        assert_eq!(metrics.total_processing_time(), 300);
    }

    #[test]
    fn test_average_processing_time() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.add_processing_time(100);
        metrics.add_processing_time(200);
        assert_eq!(metrics.average_processing_time(), 150.0);
    }

    #[test]
    fn test_average_processing_time_no_messages() {
        let metrics = ProtocolMetrics::new();
        assert_eq!(metrics.average_processing_time(), 0.0);
    }

    #[test]
    fn test_timeout_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_timeout_count();
        assert_eq!(metrics.timeout_rate(), 20.0);
    }

    #[test]
    fn test_error_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_error_count();
        metrics.increment_error_count();
        assert_eq!(metrics.error_rate(), 40.0);
    }

    #[test]
    fn test_fallback_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_fallback_count();
        assert_eq!(metrics.fallback_rate(), 25.0);
    }

    #[test]
    fn test_success_rate() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_success_count();
        metrics.increment_success_count();
        metrics.increment_success_count();
        assert_eq!(metrics.success_rate(), 75.0);
    }

    #[test]
    fn test_metrics_snapshot() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_message_count();
        metrics.increment_success_count();
        metrics.increment_timeout_count();
        metrics.add_processing_time(100);

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.message_count, 2);
        assert_eq!(snapshot.success_count, 1);
        assert_eq!(snapshot.timeout_count, 1);
        assert_eq!(snapshot.average_processing_time, 50.0);
        assert_eq!(snapshot.success_rate, 50.0);
        assert_eq!(snapshot.timeout_rate, 50.0);
    }

    #[test]
    fn test_reset_metrics() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        metrics.increment_timeout_count();
        metrics.increment_error_count();
        metrics.increment_fallback_count();
        metrics.increment_success_count();
        metrics.add_processing_time(500);

        metrics.reset();

        assert_eq!(metrics.message_count(), 0);
        assert_eq!(metrics.timeout_count(), 0);
        assert_eq!(metrics.error_count(), 0);
        assert_eq!(metrics.fallback_count(), 0);
        assert_eq!(metrics.success_count(), 0);
        assert_eq!(metrics.total_processing_time(), 0);
    }

    #[test]
    fn test_metrics_default() {
        let metrics = ProtocolMetrics::default();
        assert_eq!(metrics.message_count(), 0);
    }

    #[test]
    fn test_metrics_clone() {
        let metrics = ProtocolMetrics::new();
        metrics.increment_message_count();
        let cloned = metrics.clone();
        assert_eq!(cloned.message_count(), 1);
        cloned.increment_message_count();
        assert_eq!(metrics.message_count(), 2);
    }

    #[test]
    fn test_metrics_snapshot_serialization() {
        let snapshot = MetricsSnapshot {
            message_count: 100,
            timeout_count: 5,
            error_count: 2,
            fallback_count: 1,
            success_count: 92,
            average_processing_time: 45.5,
            message_throughput: 100.0,
            timeout_rate: 5.0,
            error_rate: 2.0,
            fallback_rate: 1.0,
            success_rate: 92.0,
        };

        let json = serde_json::to_string(&snapshot).unwrap();
        let deserialized: MetricsSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.message_count, 100);
        assert_eq!(deserialized.success_rate, 92.0);
    }
}
