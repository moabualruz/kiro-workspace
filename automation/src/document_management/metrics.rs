//! Metrics for document management operations
//!
//! Provides metrics collection for document operations including uploads, downloads,
//! storage usage, and error rates. Metrics are designed to be compatible with
//! Prometheus and other observability systems.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Metrics for document management operations
#[derive(Debug, Clone)]
pub struct DocumentMetrics {
    // Upload metrics
    upload_count: Arc<AtomicU64>,
    upload_total_bytes: Arc<AtomicU64>,
    upload_errors: Arc<AtomicU64>,

    // Download metrics
    download_count: Arc<AtomicU64>,
    download_total_bytes: Arc<AtomicU64>,
    download_errors: Arc<AtomicU64>,

    // Storage metrics
    storage_total_bytes: Arc<AtomicU64>,
    document_count: Arc<AtomicU64>,

    // Error metrics
    validation_errors: Arc<AtomicU64>,
    storage_errors: Arc<AtomicU64>,
    metadata_errors: Arc<AtomicU64>,
    audit_errors: Arc<AtomicU64>,

    // Operation timing (in milliseconds)
    upload_duration_ms: Arc<AtomicU64>,
    download_duration_ms: Arc<AtomicU64>,
    validation_duration_ms: Arc<AtomicU64>,

    // Per-document-type metrics
    document_type_counts: Arc<parking_lot::RwLock<HashMap<String, u64>>>,
    document_type_bytes: Arc<parking_lot::RwLock<HashMap<String, u64>>>,

    // Timestamp of last reset
    last_reset: Arc<parking_lot::RwLock<DateTime<Utc>>>,
}

impl DocumentMetrics {
    /// Create new metrics instance
    pub fn new() -> Self {
        Self {
            upload_count: Arc::new(AtomicU64::new(0)),
            upload_total_bytes: Arc::new(AtomicU64::new(0)),
            upload_errors: Arc::new(AtomicU64::new(0)),
            download_count: Arc::new(AtomicU64::new(0)),
            download_total_bytes: Arc::new(AtomicU64::new(0)),
            download_errors: Arc::new(AtomicU64::new(0)),
            storage_total_bytes: Arc::new(AtomicU64::new(0)),
            document_count: Arc::new(AtomicU64::new(0)),
            validation_errors: Arc::new(AtomicU64::new(0)),
            storage_errors: Arc::new(AtomicU64::new(0)),
            metadata_errors: Arc::new(AtomicU64::new(0)),
            audit_errors: Arc::new(AtomicU64::new(0)),
            upload_duration_ms: Arc::new(AtomicU64::new(0)),
            download_duration_ms: Arc::new(AtomicU64::new(0)),
            validation_duration_ms: Arc::new(AtomicU64::new(0)),
            document_type_counts: Arc::new(parking_lot::RwLock::new(HashMap::new())),
            document_type_bytes: Arc::new(parking_lot::RwLock::new(HashMap::new())),
            last_reset: Arc::new(parking_lot::RwLock::new(Utc::now())),
        }
    }

    // Upload metrics
    pub fn record_upload(&self, bytes: u64) {
        self.upload_count.fetch_add(1, Ordering::Relaxed);
        self.upload_total_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.storage_total_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.document_count.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_upload_error(&self) {
        self.upload_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_upload_duration(&self, duration_ms: u64) {
        self.upload_duration_ms.fetch_add(duration_ms, Ordering::Relaxed);
    }

    // Download metrics
    pub fn record_download(&self, bytes: u64) {
        self.download_count.fetch_add(1, Ordering::Relaxed);
        self.download_total_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn record_download_error(&self) {
        self.download_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_download_duration(&self, duration_ms: u64) {
        self.download_duration_ms.fetch_add(duration_ms, Ordering::Relaxed);
    }

    // Storage metrics
    pub fn record_storage_usage(&self, bytes: u64) {
        self.storage_total_bytes.store(bytes, Ordering::Relaxed);
    }

    pub fn record_document_count(&self, count: u64) {
        self.document_count.store(count, Ordering::Relaxed);
    }

    pub fn record_document_deleted(&self, bytes: u64) {
        let current = self.storage_total_bytes.load(Ordering::Relaxed);
        if current >= bytes {
            self.storage_total_bytes.fetch_sub(bytes, Ordering::Relaxed);
        }
        self.document_count.fetch_sub(1, Ordering::Relaxed);
    }

    // Error metrics
    pub fn record_validation_error(&self) {
        self.validation_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_storage_error(&self) {
        self.storage_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_metadata_error(&self) {
        self.metadata_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_audit_error(&self) {
        self.audit_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_validation_duration(&self, duration_ms: u64) {
        self.validation_duration_ms.fetch_add(duration_ms, Ordering::Relaxed);
    }

    // Document type metrics
    pub fn record_document_type(&self, doc_type: &str, bytes: u64) {
        let mut counts = self.document_type_counts.write();
        *counts.entry(doc_type.to_string()).or_insert(0) += 1;

        let mut byte_counts = self.document_type_bytes.write();
        *byte_counts.entry(doc_type.to_string()).or_insert(0) += bytes;
    }

    // Getters
    pub fn upload_count(&self) -> u64 {
        self.upload_count.load(Ordering::Relaxed)
    }

    pub fn upload_total_bytes(&self) -> u64 {
        self.upload_total_bytes.load(Ordering::Relaxed)
    }

    pub fn upload_errors(&self) -> u64 {
        self.upload_errors.load(Ordering::Relaxed)
    }

    pub fn download_count(&self) -> u64 {
        self.download_count.load(Ordering::Relaxed)
    }

    pub fn download_total_bytes(&self) -> u64 {
        self.download_total_bytes.load(Ordering::Relaxed)
    }

    pub fn download_errors(&self) -> u64 {
        self.download_errors.load(Ordering::Relaxed)
    }

    pub fn storage_total_bytes(&self) -> u64 {
        self.storage_total_bytes.load(Ordering::Relaxed)
    }

    pub fn document_count(&self) -> u64 {
        self.document_count.load(Ordering::Relaxed)
    }

    pub fn validation_errors(&self) -> u64 {
        self.validation_errors.load(Ordering::Relaxed)
    }

    pub fn storage_errors(&self) -> u64 {
        self.storage_errors.load(Ordering::Relaxed)
    }

    pub fn metadata_errors(&self) -> u64 {
        self.metadata_errors.load(Ordering::Relaxed)
    }

    pub fn audit_errors(&self) -> u64 {
        self.audit_errors.load(Ordering::Relaxed)
    }

    pub fn total_errors(&self) -> u64 {
        self.upload_errors()
            + self.download_errors()
            + self.validation_errors()
            + self.storage_errors()
            + self.metadata_errors()
            + self.audit_errors()
    }

    pub fn upload_error_rate(&self) -> f64 {
        let total = self.upload_count() + self.upload_errors();
        if total == 0 {
            0.0
        } else {
            self.upload_errors() as f64 / total as f64
        }
    }

    pub fn download_error_rate(&self) -> f64 {
        let total = self.download_count() + self.download_errors();
        if total == 0 {
            0.0
        } else {
            self.download_errors() as f64 / total as f64
        }
    }

    pub fn average_upload_duration_ms(&self) -> f64 {
        let count = self.upload_count();
        if count == 0 {
            0.0
        } else {
            self.upload_duration_ms.load(Ordering::Relaxed) as f64 / count as f64
        }
    }

    pub fn average_download_duration_ms(&self) -> f64 {
        let count = self.download_count();
        if count == 0 {
            0.0
        } else {
            self.download_duration_ms.load(Ordering::Relaxed) as f64 / count as f64
        }
    }

    pub fn average_validation_duration_ms(&self) -> f64 {
        let count = self.upload_count();
        if count == 0 {
            0.0
        } else {
            self.validation_duration_ms.load(Ordering::Relaxed) as f64 / count as f64
        }
    }

    pub fn document_type_counts(&self) -> HashMap<String, u64> {
        self.document_type_counts.read().clone()
    }

    pub fn document_type_bytes(&self) -> HashMap<String, u64> {
        self.document_type_bytes.read().clone()
    }

    pub fn last_reset(&self) -> DateTime<Utc> {
        *self.last_reset.read()
    }

    /// Reset all metrics
    pub fn reset(&self) {
        self.upload_count.store(0, Ordering::Relaxed);
        self.upload_total_bytes.store(0, Ordering::Relaxed);
        self.upload_errors.store(0, Ordering::Relaxed);
        self.download_count.store(0, Ordering::Relaxed);
        self.download_total_bytes.store(0, Ordering::Relaxed);
        self.download_errors.store(0, Ordering::Relaxed);
        self.validation_errors.store(0, Ordering::Relaxed);
        self.storage_errors.store(0, Ordering::Relaxed);
        self.metadata_errors.store(0, Ordering::Relaxed);
        self.audit_errors.store(0, Ordering::Relaxed);
        self.upload_duration_ms.store(0, Ordering::Relaxed);
        self.download_duration_ms.store(0, Ordering::Relaxed);
        self.validation_duration_ms.store(0, Ordering::Relaxed);
        self.document_type_counts.write().clear();
        self.document_type_bytes.write().clear();
        *self.last_reset.write() = Utc::now();
    }

    /// Get snapshot of all metrics
    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            upload_count: self.upload_count(),
            upload_total_bytes: self.upload_total_bytes(),
            upload_errors: self.upload_errors(),
            download_count: self.download_count(),
            download_total_bytes: self.download_total_bytes(),
            download_errors: self.download_errors(),
            storage_total_bytes: self.storage_total_bytes(),
            document_count: self.document_count(),
            validation_errors: self.validation_errors(),
            storage_errors: self.storage_errors(),
            metadata_errors: self.metadata_errors(),
            audit_errors: self.audit_errors(),
            total_errors: self.total_errors(),
            upload_error_rate: self.upload_error_rate(),
            download_error_rate: self.download_error_rate(),
            average_upload_duration_ms: self.average_upload_duration_ms(),
            average_download_duration_ms: self.average_download_duration_ms(),
            average_validation_duration_ms: self.average_validation_duration_ms(),
            document_type_counts: self.document_type_counts(),
            document_type_bytes: self.document_type_bytes(),
            last_reset: self.last_reset(),
        }
    }
}

impl Default for DocumentMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Snapshot of metrics at a point in time
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MetricsSnapshot {
    pub upload_count: u64,
    pub upload_total_bytes: u64,
    pub upload_errors: u64,
    pub download_count: u64,
    pub download_total_bytes: u64,
    pub download_errors: u64,
    pub storage_total_bytes: u64,
    pub document_count: u64,
    pub validation_errors: u64,
    pub storage_errors: u64,
    pub metadata_errors: u64,
    pub audit_errors: u64,
    pub total_errors: u64,
    pub upload_error_rate: f64,
    pub download_error_rate: f64,
    pub average_upload_duration_ms: f64,
    pub average_download_duration_ms: f64,
    pub average_validation_duration_ms: f64,
    pub document_type_counts: HashMap<String, u64>,
    pub document_type_bytes: HashMap<String, u64>,
    pub last_reset: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let metrics = DocumentMetrics::new();
        assert_eq!(metrics.upload_count(), 0);
        assert_eq!(metrics.document_count(), 0);
        assert_eq!(metrics.total_errors(), 0);
    }

    #[test]
    fn test_record_upload() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        assert_eq!(metrics.upload_count(), 1);
        assert_eq!(metrics.upload_total_bytes(), 1024);
        assert_eq!(metrics.storage_total_bytes(), 1024);
        assert_eq!(metrics.document_count(), 1);
    }

    #[test]
    fn test_record_download() {
        let metrics = DocumentMetrics::new();
        metrics.record_download(2048);
        assert_eq!(metrics.download_count(), 1);
        assert_eq!(metrics.download_total_bytes(), 2048);
    }

    #[test]
    fn test_error_rates() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload(1024);
        metrics.record_upload_error();
        assert_eq!(metrics.upload_count(), 2);
        assert_eq!(metrics.upload_errors(), 1);
        assert!((metrics.upload_error_rate() - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_document_type_metrics() {
        let metrics = DocumentMetrics::new();
        metrics.record_document_type("requirement", 1024);
        metrics.record_document_type("diagram", 2048);
        metrics.record_document_type("requirement", 512);

        let counts = metrics.document_type_counts();
        assert_eq!(counts.get("requirement"), Some(&2));
        assert_eq!(counts.get("diagram"), Some(&1));

        let bytes = metrics.document_type_bytes();
        assert_eq!(bytes.get("requirement"), Some(&1536));
        assert_eq!(bytes.get("diagram"), Some(&2048));
    }

    #[test]
    fn test_metrics_reset() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload_error();
        assert_eq!(metrics.upload_count(), 1);
        assert_eq!(metrics.upload_errors(), 1);

        metrics.reset();
        assert_eq!(metrics.upload_count(), 0);
        assert_eq!(metrics.upload_errors(), 0);
        assert_eq!(metrics.total_errors(), 0);
    }

    #[test]
    fn test_metrics_snapshot() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_download(2048);
        metrics.record_validation_error();

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.upload_count, 1);
        assert_eq!(snapshot.download_count, 1);
        assert_eq!(snapshot.validation_errors, 1);
        assert_eq!(snapshot.total_errors, 1);
    }

    #[test]
    fn test_average_durations() {
        let metrics = DocumentMetrics::new();
        metrics.record_upload(1024);
        metrics.record_upload_duration(100);
        metrics.record_upload(1024);
        metrics.record_upload_duration(200);

        assert!((metrics.average_upload_duration_ms() - 150.0).abs() < 0.01);
    }
}
