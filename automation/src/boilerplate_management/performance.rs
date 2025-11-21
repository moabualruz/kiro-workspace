//! Boilerplate generation performance optimization

use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::Instant;

/// Boilerplate generation performance metrics
#[derive(Debug, Clone)]
pub struct GenerationMetrics {
    /// Total generations performed
    pub total_generations: u64,
    /// Total time spent (in milliseconds)
    pub total_time_ms: u64,
    /// Average time per generation (in milliseconds)
    pub avg_time_ms: f64,
    /// Minimum time (in milliseconds)
    pub min_time_ms: u64,
    /// Maximum time (in milliseconds)
    pub max_time_ms: u64,
    /// Number of errors
    pub error_count: u64,
}

impl Default for GenerationMetrics {
    fn default() -> Self {
        GenerationMetrics {
            total_generations: 0,
            total_time_ms: 0,
            avg_time_ms: 0.0,
            min_time_ms: u64::MAX,
            max_time_ms: 0,
            error_count: 0,
        }
    }
}

/// Boilerplate performance tracker
pub struct BoilerplatePerformanceTracker {
    generation_metrics: Arc<RwLock<GenerationMetrics>>,
    registry_lookup_metrics: Arc<RwLock<GenerationMetrics>>,
    feature_injection_metrics: Arc<RwLock<GenerationMetrics>>,
}

impl BoilerplatePerformanceTracker {
    /// Create new performance tracker
    pub fn new() -> Self {
        BoilerplatePerformanceTracker {
            generation_metrics: Arc::new(RwLock::new(GenerationMetrics::default())),
            registry_lookup_metrics: Arc::new(RwLock::new(GenerationMetrics::default())),
            feature_injection_metrics: Arc::new(RwLock::new(GenerationMetrics::default())),
        }
    }

    /// Record generation timing
    pub async fn record_generation(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.generation_metrics.write().await;
        metrics.total_generations += 1;
        metrics.total_time_ms += duration_ms;
        metrics.min_time_ms = metrics.min_time_ms.min(duration_ms);
        metrics.max_time_ms = metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.error_count += 1;
        }
        metrics.avg_time_ms = metrics.total_time_ms as f64 / metrics.total_generations as f64;
    }

    /// Record registry lookup timing
    pub async fn record_registry_lookup(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.registry_lookup_metrics.write().await;
        metrics.total_generations += 1;
        metrics.total_time_ms += duration_ms;
        metrics.min_time_ms = metrics.min_time_ms.min(duration_ms);
        metrics.max_time_ms = metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.error_count += 1;
        }
        metrics.avg_time_ms = metrics.total_time_ms as f64 / metrics.total_generations as f64;
    }

    /// Record feature injection timing
    pub async fn record_feature_injection(&self, duration_ms: u64, success: bool) {
        let mut metrics = self.feature_injection_metrics.write().await;
        metrics.total_generations += 1;
        metrics.total_time_ms += duration_ms;
        metrics.min_time_ms = metrics.min_time_ms.min(duration_ms);
        metrics.max_time_ms = metrics.max_time_ms.max(duration_ms);
        if !success {
            metrics.error_count += 1;
        }
        metrics.avg_time_ms = metrics.total_time_ms as f64 / metrics.total_generations as f64;
    }

    /// Get generation metrics
    pub async fn get_generation_metrics(&self) -> GenerationMetrics {
        self.generation_metrics.read().await.clone()
    }

    /// Get registry lookup metrics
    pub async fn get_registry_lookup_metrics(&self) -> GenerationMetrics {
        self.registry_lookup_metrics.read().await.clone()
    }

    /// Get feature injection metrics
    pub async fn get_feature_injection_metrics(&self) -> GenerationMetrics {
        self.feature_injection_metrics.read().await.clone()
    }

    /// Get performance report
    pub async fn get_report(&self) -> String {
        let gen = self.generation_metrics.read().await;
        let reg = self.registry_lookup_metrics.read().await;
        let feat = self.feature_injection_metrics.read().await;

        format!(
            "Boilerplate Performance Report:\n\
             Generation: {} ops (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})\n\
             Registry Lookup: {} ops (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})\n\
             Feature Injection: {} ops (avg: {:.2}ms, min: {}ms, max: {}ms, errors: {})",
            gen.total_generations, gen.avg_time_ms, gen.min_time_ms, gen.max_time_ms, gen.error_count,
            reg.total_generations, reg.avg_time_ms, reg.min_time_ms, reg.max_time_ms, reg.error_count,
            feat.total_generations, feat.avg_time_ms, feat.min_time_ms, feat.max_time_ms, feat.error_count,
        )
    }

    /// Reset metrics
    pub async fn reset(&self) {
        *self.generation_metrics.write().await = GenerationMetrics::default();
        *self.registry_lookup_metrics.write().await = GenerationMetrics::default();
        *self.feature_injection_metrics.write().await = GenerationMetrics::default();
    }
}

impl Default for BoilerplatePerformanceTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Timer for measuring operation duration
pub struct GenerationTimer {
    start: Instant,
}

impl GenerationTimer {
    /// Create new timer
    pub fn start() -> Self {
        GenerationTimer {
            start: Instant::now(),
        }
    }

    /// Get elapsed time in milliseconds
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_record_generation() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.record_generation(150, true).await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.total_generations, 2);
        assert_eq!(metrics.total_time_ms, 250);
        assert_eq!(metrics.min_time_ms, 100);
        assert_eq!(metrics.max_time_ms, 150);
    }

    #[tokio::test]
    async fn test_record_error() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.record_generation(150, false).await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.error_count, 1);
    }

    #[tokio::test]
    async fn test_reset() {
        let tracker = BoilerplatePerformanceTracker::new();
        tracker.record_generation(100, true).await;
        tracker.reset().await;

        let metrics = tracker.get_generation_metrics().await;
        assert_eq!(metrics.total_generations, 0);
    }
}
