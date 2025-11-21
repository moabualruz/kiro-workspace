//! Performance optimization for document operations

use crate::document_management::{DocumentResult, DocumentError};
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Performance metrics for document operations
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    /// Upload operation metrics
    pub upload_metrics: OperationMetrics,
    /// Download operation metrics
    pub download_metrics: OperationMetrics,
    /// Metadata query metrics
    pub metadata_query_metrics: OperationMetrics,
    /// Storage operation metrics
    pub storage_metrics: OperationMetrics,
}

/// Metrics for a specific operation type
#[derive(Debug, Clone)]
pub struct OperationMetrics {
    /// Total operations performed
    pub total_operations: u64,
    /// Total time spent (in milliseconds)
    pub total_time_ms: u64,
    /// Average time per operation (in milliseconds)
    pub avg_time_ms: f64,
    /// Minimum time (in milliseconds)
    pub min_time_ms: u64,
    /// Maximum time (in milliseconds)
    pub max_time_ms: u64,
    /// Number of errors
    pub error_count: u64,
}

impl Default for OperationMetrics {
    fn default() -> Self {
        OperationMetrics {
            total_operations: 0,
            total_time_ms: 0,
            avg_time_ms: 0.0,
            min_time_ms: u64::MAX,
            max_time_ms: 0,
            error_count: 0,
        }
    }
}

/// Performance tracker for document operations
pub struct PerformanceTracker {
    metrics: Arc<RwLock<PerformanceMetrics>>,
    operation_timings: Arc<RwLock<HashMap<String, Vec<u64>>>>,
}

impl PerformanceTracker {
    /// Create new performance tracker
    pub fn new() -> Self {
        PerformanceTracker {
            metrics: Arc::new(RwLock::new(PerformanceMetrics {
                upload_metrics: OperationMetrics::default(),
                download_metrics: OperationMetrics::default(),
                metadata_query_metrics: OperationMetrics::default(),
                storage_metrics: OperationMetrics::default(),
            })),
            operation_timings: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Record upload operation timing
    pub async fn record_upload(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.metrics.write().await;
        metrics.upload_metrics.total_operations += 1;
        metrics.upload_metrics.total_time_ms += duration_ms;
        metrics.upload_metrics.min_time_ms = metrics.upload_metrics.min_time_ms.min(duration_ms);
        metrics.upload_metrics.max_time_ms = metrics.upload_metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.upload_metrics.error_count += 1;
        }
        metrics.upload_metrics.avg_time_ms = metrics.upload_metrics.total_time_ms as f64
            / metrics.upload_metrics.total_operations as f64;
    }

    /// Record download operation timing
    pub async fn record_download(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.metrics.write().await;
        metrics.download_metrics.total_operations += 1;
        metrics.download_metrics.total_time_ms += duration_ms;
        metrics.download_metrics.min_time_ms = metrics.download_metrics.min_time_ms.min(duration_ms);
        metrics.download_metrics.max_time_ms = metrics.download_metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.download_metrics.error_count += 1;
        }
        metrics.download_metrics.avg_time_ms = metrics.download_metrics.total_time_ms as f64
            / metrics.download_metrics.total_operations as f64;
    }

    /// Record metadata query timing
    pub async fn record_metadata_query(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.metrics.write().await;
        metrics.metadata_query_metrics.total_operations += 1;
        metrics.metadata_query_metrics.total_time_ms += duration_ms;
        metrics.metadata_query_metrics.min_time_ms = metrics.metadata_query_metrics.min_time_ms.min(duration_ms);
        metrics.metadata_query_metrics.max_time_ms = metrics.metadata_query_metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.metadata_query_metrics.error_count += 1;
        }
        metrics.metadata_query_metrics.avg_time_ms = metrics.metadata_query_metrics.total_time_ms as f64
            / metrics.metadata_query_metrics.total_operations as f64;
    }

    /// Record storage operation timing
    pub async fn record_storage_operation(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.metrics.write().await;
        metrics.storage_metrics.total_operations += 1;
        metrics.storage_metrics.total_time_ms += duration_ms;
        metrics.storage_metrics.min_time_ms = metrics.storage_metrics.min_time_ms.min(duration_ms);
        metrics.storage_metrics.max_time_ms = metrics.storage_metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.storage_metrics.error_count += 1;
        }
        metrics.storage_metrics.avg_time_ms = metrics.storage_metrics.total_time_ms as f64
            / metrics.storage_metrics.total_operations as f64;
    }

    /// Get current metrics
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Reset metrics
    pub async fn reset(&self) {
        let mut metrics = self.metrics.write().await;
        *metrics = PerformanceMetrics {
            upload_metrics: OperationMetrics::default(),
            download_metrics: OperationMetrics::default(),
            metadata_query_metrics: OperationMetrics::default(),
            storage_metrics: OperationMetrics::default(),
        };
        
        let mut timings = self.operation_timings.write().await;
        timings.clear();
    }

    /// Get performance report
    pub async fn get_report(&self) -> String {
        let metrics = self.metrics.read().await;
        format!(
            "Performance Report:\n\
             Upload Operations: {} (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})\n\
             Download Operations: {} (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})\n\
             Metadata Queries: {} (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})\n\
             Storage Operations: {} (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})",
            metrics.upload_metrics.total_operations,
            metrics.upload_metrics.avg_time_ms,
            metrics.upload_metrics.min_time_ms,
            metrics.upload_metrics.max_time_ms,
            metrics.upload_metrics.error_count,
            metrics.download_metrics.total_operations,
            metrics.download_metrics.avg_time_ms,
            metrics.download_metrics.min_time_ms,
            metrics.download_metrics.max_time_ms,
            metrics.download_metrics.error_count,
            metrics.metadata_query_metrics.total_operations,
            metrics.metadata_query_metrics.avg_time_ms,
            metrics.metadata_query_metrics.min_time_ms,
            metrics.metadata_query_metrics.max_time_ms,
            metrics.metadata_query_metrics.error_count,
            metrics.storage_metrics.total_operations,
            metrics.storage_metrics.avg_time_ms,
            metrics.storage_metrics.min_time_ms,
            metrics.storage_metrics.max_time_ms,
            metrics.storage_metrics.error_count,
        )
    }
}

impl Default for PerformanceTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Timer for measuring operation duration
pub struct OperationTimer {
    start: Instant,
}

impl OperationTimer {
    /// Create new timer
    pub fn start() -> Self {
        OperationTimer {
            start: Instant::now(),
        }
    }

    /// Get elapsed time in milliseconds
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// Get elapsed time as duration
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_record_upload() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.record_upload(150, true).await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 2);
        assert_eq!(metrics.upload_metrics.total_time_ms, 250);
        assert_eq!(metrics.upload_metrics.min_time_ms, 100);
        assert_eq!(metrics.upload_metrics.max_time_ms, 150);
        assert!(metrics.upload_metrics.avg_time_ms > 0.0);
    }

    #[tokio::test]
    async fn test_record_error() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.record_upload(150, false).await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 2);
        assert_eq!(metrics.upload_metrics.error_count, 1);
    }

    #[tokio::test]
    async fn test_reset() {
        let tracker = PerformanceTracker::new();
        tracker.record_upload(100, true).await;
        tracker.reset().await;

        let metrics = tracker.get_metrics().await;
        assert_eq!(metrics.upload_metrics.total_operations, 0);
    }

    #[test]
    fn test_operation_timer() {
        let timer = OperationTimer::start();
        std::thread::sleep(Duration::from_millis(10));
        let elapsed = timer.elapsed_ms();
        assert!(elapsed >= 10);
    }
}
