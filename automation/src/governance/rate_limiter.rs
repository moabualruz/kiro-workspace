//! Rate limiting module
//!
//! Provides rate limiting to prevent abuse and DoS attacks.
//! Implements token bucket algorithm for flexible rate limiting.

use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// Rate limit configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Maximum requests allowed
    pub max_requests: u32,

    /// Time window in seconds
    pub window_seconds: u64,

    /// Whether to enable rate limiting
    pub enabled: bool,

    /// Burst size (for token bucket)
    pub burst_size: u32,

    /// Refill rate (tokens per second)
    pub refill_rate: f64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_requests: 100,
            window_seconds: 60,
            enabled: true,
            burst_size: 100,
            refill_rate: 1.0,
        }
    }
}

/// Rate limit status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitStatus {
    /// Whether the request is allowed
    pub allowed: bool,

    /// Remaining requests in current window
    pub remaining: u32,

    /// Time until limit resets (in seconds)
    pub reset_in_seconds: u64,

    /// Current request count
    pub current_count: u32,

    /// Maximum allowed requests
    pub limit: u32,

    /// Retry after (in seconds) if rate limited
    pub retry_after: Option<u64>,
}

/// Token bucket for rate limiting
#[derive(Debug, Clone)]
struct TokenBucket {
    /// Current tokens available
    tokens: f64,

    /// Last refill time
    last_refill: DateTime<Utc>,

    /// Maximum tokens
    capacity: f64,

    /// Refill rate (tokens per second)
    refill_rate: f64,
}

impl TokenBucket {
    /// Create a new token bucket
    fn new(capacity: f64, refill_rate: f64) -> Self {
        Self {
            tokens: capacity,
            last_refill: Utc::now(),
            capacity,
            refill_rate,
        }
    }

    /// Refill tokens based on elapsed time
    fn refill(&mut self) {
        let now = Utc::now();
        let elapsed = (now - self.last_refill).num_milliseconds() as f64 / 1000.0;
        let new_tokens = elapsed * self.refill_rate;
        self.tokens = (self.tokens + new_tokens).min(self.capacity);
        self.last_refill = now;
    }

    /// Try to consume tokens
    fn try_consume(&mut self, tokens: f64) -> bool {
        self.refill();
        if self.tokens >= tokens {
            self.tokens -= tokens;
            true
        } else {
            false
        }
    }

    /// Get remaining tokens
    fn remaining(&self) -> f64 {
        self.tokens
    }
}

/// Rate limiter using token bucket algorithm
pub struct RateLimiter {
    /// Configuration
    config: RateLimitConfig,

    /// Token buckets per identifier
    buckets: Arc<RwLock<HashMap<String, TokenBucket>>>,

    /// Request counts per identifier (for sliding window)
    request_counts: Arc<RwLock<HashMap<String, Vec<DateTime<Utc>>>>>,
}

impl RateLimiter {
    /// Create a new rate limiter
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            buckets: Arc::new(RwLock::new(HashMap::new())),
            request_counts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a rate limiter with default configuration
    pub fn default_limiter() -> Self {
        Self::new(RateLimitConfig::default())
    }

    /// Check if a request is allowed for an identifier
    pub fn check_rate_limit(&self, identifier: &str) -> RateLimitStatus {
        if !self.config.enabled {
            return RateLimitStatus {
                allowed: true,
                remaining: self.config.max_requests,
                reset_in_seconds: 0,
                current_count: 0,
                limit: self.config.max_requests,
                retry_after: None,
            };
        }

        // Use token bucket algorithm
        let mut buckets = self.buckets.write();
        let bucket = buckets
            .entry(identifier.to_string())
            .or_insert_with(|| {
                TokenBucket::new(
                    self.config.burst_size as f64,
                    self.config.refill_rate,
                )
            });

        let allowed = bucket.try_consume(1.0);
        let remaining = bucket.remaining().max(0.0) as u32;

        if allowed {
            RateLimitStatus {
                allowed: true,
                remaining,
                reset_in_seconds: 0,
                current_count: self.config.max_requests - remaining,
                limit: self.config.max_requests,
                retry_after: None,
            }
        } else {
            let retry_after = (1.0 / self.config.refill_rate).ceil() as u64;
            RateLimitStatus {
                allowed: false,
                remaining: 0,
                reset_in_seconds: self.config.window_seconds,
                current_count: self.config.max_requests,
                limit: self.config.max_requests,
                retry_after: Some(retry_after),
            }
        }
    }

    /// Check rate limit using sliding window algorithm
    pub fn check_rate_limit_sliding_window(&self, identifier: &str) -> RateLimitStatus {
        if !self.config.enabled {
            return RateLimitStatus {
                allowed: true,
                remaining: self.config.max_requests,
                reset_in_seconds: 0,
                current_count: 0,
                limit: self.config.max_requests,
                retry_after: None,
            };
        }

        let now = Utc::now();
        let window_start = now - Duration::seconds(self.config.window_seconds as i64);

        let mut counts = self.request_counts.write();
        let requests = counts.entry(identifier.to_string()).or_insert_with(Vec::new);

        // Remove old requests outside the window
        requests.retain(|&req_time| req_time > window_start);

        let current_count = requests.len() as u32;
        let allowed = current_count < self.config.max_requests;

        if allowed {
            requests.push(now);
        }

        let remaining = if allowed {
            self.config.max_requests - current_count - 1
        } else {
            0
        };

        let reset_in_seconds = if let Some(&oldest) = requests.first() {
            let reset_time = oldest + Duration::seconds(self.config.window_seconds as i64);
            ((reset_time - now).num_seconds() as u64).max(1)
        } else {
            0
        };

        RateLimitStatus {
            allowed,
            remaining,
            reset_in_seconds,
            current_count,
            limit: self.config.max_requests,
            retry_after: if allowed { None } else { Some(reset_in_seconds) },
        }
    }

    /// Reset rate limit for an identifier
    pub fn reset(&self, identifier: &str) {
        let mut buckets = self.buckets.write();
        buckets.remove(identifier);

        let mut counts = self.request_counts.write();
        counts.remove(identifier);
    }

    /// Reset all rate limits
    pub fn reset_all(&self) {
        let mut buckets = self.buckets.write();
        buckets.clear();

        let mut counts = self.request_counts.write();
        counts.clear();
    }

    /// Get current statistics
    pub fn get_stats(&self, identifier: &str) -> Option<RateLimitStats> {
        let buckets = self.buckets.read();
        if let Some(bucket) = buckets.get(identifier) {
            Some(RateLimitStats {
                identifier: identifier.to_string(),
                tokens_available: bucket.remaining(),
                capacity: bucket.capacity,
                refill_rate: bucket.refill_rate,
            })
        } else {
            None
        }
    }

    /// Update configuration
    pub fn update_config(&mut self, config: RateLimitConfig) {
        self.config = config;
        self.reset_all();
    }
}

/// Rate limit statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitStats {
    /// Identifier
    pub identifier: String,

    /// Tokens currently available
    pub tokens_available: f64,

    /// Bucket capacity
    pub capacity: f64,

    /// Refill rate (tokens per second)
    pub refill_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiter_creation() {
        let limiter = RateLimiter::default_limiter();
        assert!(limiter.config.enabled);
    }

    #[test]
    fn test_rate_limit_allowed() {
        let limiter = RateLimiter::default_limiter();
        let status = limiter.check_rate_limit("user-1");
        assert!(status.allowed);
    }

    #[test]
    fn test_rate_limit_disabled() {
        let config = RateLimitConfig {
            enabled: false,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);
        let status = limiter.check_rate_limit("user-1");
        assert!(status.allowed);
    }

    #[test]
    fn test_rate_limit_reset() {
        let limiter = RateLimiter::default_limiter();
        limiter.check_rate_limit("user-1");
        limiter.reset("user-1");
        let status = limiter.check_rate_limit("user-1");
        assert!(status.allowed);
    }

    #[test]
    fn test_sliding_window_rate_limit() {
        let config = RateLimitConfig {
            max_requests: 3,
            window_seconds: 60,
            enabled: true,
            burst_size: 3,
            refill_rate: 0.05,
        };
        let limiter = RateLimiter::new(config);

        // First 3 requests should be allowed
        assert!(limiter.check_rate_limit_sliding_window("user-1").allowed);
        assert!(limiter.check_rate_limit_sliding_window("user-1").allowed);
        assert!(limiter.check_rate_limit_sliding_window("user-1").allowed);

        // 4th request should be denied
        let status = limiter.check_rate_limit_sliding_window("user-1");
        assert!(!status.allowed);
        assert!(status.retry_after.is_some());
    }

    #[test]
    fn test_rate_limit_stats() {
        let limiter = RateLimiter::default_limiter();
        limiter.check_rate_limit("user-1");
        let stats = limiter.get_stats("user-1");
        assert!(stats.is_some());
        let stats = stats.unwrap();
        assert_eq!(stats.identifier, "user-1");
    }

    #[test]
    fn test_rate_limit_reset_all() {
        let limiter = RateLimiter::default_limiter();
        limiter.check_rate_limit("user-1");
        limiter.check_rate_limit("user-2");
        limiter.reset_all();
        assert!(limiter.get_stats("user-1").is_none());
        assert!(limiter.get_stats("user-2").is_none());
    }
}
