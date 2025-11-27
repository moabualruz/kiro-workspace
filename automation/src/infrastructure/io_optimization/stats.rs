//! I/O Statistics Tracking
//!
//! Tracks I/O operation metrics including total operations, batched operations,
//! system calls, and cache hit/miss rates.

/// Statistics for I/O operations
#[derive(Debug, Clone, Default)]
pub struct IOStats {
    /// Total number of I/O operations queued
    pub total_operations: u64,
    /// Number of operations that were batched
    pub batched_operations: u64,
    /// Number of system calls made
    pub system_calls: u64,
    /// Baseline system calls for comparison
    pub baseline_calls: u64,
    /// Number of cache hits
    pub cache_hits: u64,
    /// Number of cache misses
    pub cache_misses: u64,
}

impl IOStats {
    /// Creates a new IOStats instance
    pub fn new() -> Self {
        Self::default()
    }

    /// Calculates the improvement percentage compared to baseline
    ///
    /// Returns the percentage reduction in system calls.
    /// If baseline is 0, returns 0.0.
    pub fn improvement_percent(&self) -> f64 {
        if self.baseline_calls == 0 {
            return 0.0;
        }

        let reduction = self.baseline_calls as f64 - self.system_calls as f64;
        (reduction / self.baseline_calls as f64) * 100.0
    }

    /// Calculates the cache hit rate
    ///
    /// Returns the percentage of cache hits out of total cache accesses.
    /// If no cache accesses, returns 0.0.
    pub fn cache_hit_rate(&self) -> f64 {
        let total_accesses = self.cache_hits + self.cache_misses;
        if total_accesses == 0 {
            return 0.0;
        }

        (self.cache_hits as f64 / total_accesses as f64) * 100.0
    }

    /// Resets all statistics to zero
    pub fn reset(&mut self) {
        self.total_operations = 0;
        self.batched_operations = 0;
        self.system_calls = 0;
        self.baseline_calls = 0;
        self.cache_hits = 0;
        self.cache_misses = 0;
    }

    /// Sets the baseline for comparison
    pub fn set_baseline(&mut self, baseline: u64) {
        self.baseline_calls = baseline;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_improvement_percent_with_baseline() {
        let mut stats = IOStats::new();
        stats.baseline_calls = 100;
        stats.system_calls = 70;

        assert_eq!(stats.improvement_percent(), 30.0);
    }

    #[test]
    fn test_improvement_percent_no_improvement() {
        let mut stats = IOStats::new();
        stats.baseline_calls = 100;
        stats.system_calls = 100;

        assert_eq!(stats.improvement_percent(), 0.0);
    }

    #[test]
    fn test_improvement_percent_zero_baseline() {
        let stats = IOStats::new();
        assert_eq!(stats.improvement_percent(), 0.0);
    }

    #[test]
    fn test_cache_hit_rate() {
        let mut stats = IOStats::new();
        stats.cache_hits = 80;
        stats.cache_misses = 20;

        assert_eq!(stats.cache_hit_rate(), 80.0);
    }

    #[test]
    fn test_cache_hit_rate_no_accesses() {
        let stats = IOStats::new();
        assert_eq!(stats.cache_hit_rate(), 0.0);
    }

    #[test]
    fn test_reset() {
        let mut stats = IOStats {
            total_operations: 100,
            batched_operations: 50,
            system_calls: 30,
            baseline_calls: 100,
            cache_hits: 80,
            cache_misses: 20,
        };

        stats.reset();

        assert_eq!(stats.total_operations, 0);
        assert_eq!(stats.batched_operations, 0);
        assert_eq!(stats.system_calls, 0);
        assert_eq!(stats.baseline_calls, 0);
        assert_eq!(stats.cache_hits, 0);
        assert_eq!(stats.cache_misses, 0);
    }
}
