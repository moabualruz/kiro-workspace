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

