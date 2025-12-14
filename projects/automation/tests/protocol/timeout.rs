#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_timeout_manager_creation() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        assert_eq!(manager.timeout_duration(), Duration::from_secs(30));
    }

    #[test]
    fn test_start_timeout() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        let result = manager.start_timeout("req-1", Duration::from_secs(30));
        assert!(result.is_ok());
        assert_eq!(manager.active_timeout_count(), 1);
    }

    #[test]
    fn test_cancel_timeout() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        manager.start_timeout("req-1", Duration::from_secs(30)).ok();
        assert_eq!(manager.active_timeout_count(), 1);

        let result = manager.cancel_timeout("req-1");
        assert!(result.is_ok());
        assert_eq!(manager.active_timeout_count(), 0);
    }

    #[test]
    fn test_is_timed_out_not_expired() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        manager.start_timeout("req-1", Duration::from_secs(30)).ok();
        assert!(!manager.is_timed_out("req-1"));
    }

    #[test]
    fn test_is_timed_out_expired() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        manager
            .start_timeout("req-1", Duration::from_millis(100))
            .ok();

        // Wait for timeout to expire
        thread::sleep(Duration::from_millis(150));

        assert!(manager.is_timed_out("req-1"));
    }

    #[test]
    fn test_get_elapsed_time() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        manager.start_timeout("req-1", Duration::from_secs(30)).ok();

        thread::sleep(Duration::from_millis(50));

        let elapsed = manager.get_elapsed_time("req-1");
        assert!(elapsed.is_some());
        assert!(elapsed.unwrap().as_millis() >= 50);
    }

    #[test]
    fn test_get_elapsed_time_nonexistent() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));
        let elapsed = manager.get_elapsed_time("nonexistent");
        assert!(elapsed.is_none());
    }

    #[test]
    fn test_multiple_timeouts() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));

        manager.start_timeout("req-1", Duration::from_secs(30)).ok();
        manager.start_timeout("req-2", Duration::from_secs(30)).ok();
        manager.start_timeout("req-3", Duration::from_secs(30)).ok();

        assert_eq!(manager.active_timeout_count(), 3);

        manager.cancel_timeout("req-2").ok();
        assert_eq!(manager.active_timeout_count(), 2);
    }

    #[test]
    fn test_cleanup_expired() {
        let manager = DefaultTimeoutManager::new(Duration::from_secs(30));

        manager
            .start_timeout("req-1", Duration::from_millis(100))
            .ok();
        manager.start_timeout("req-2", Duration::from_secs(30)).ok();

        assert_eq!(manager.active_timeout_count(), 2);

        thread::sleep(Duration::from_millis(150));

        manager.cleanup_expired();

        // req-1 should be cleaned up, req-2 should remain
        assert_eq!(manager.active_timeout_count(), 1);
    }

    #[test]
    fn test_timeout_state_creation() {
        let state = TimeoutState::new(Duration::from_secs(1));
        assert!(!state.cancelled);
        assert!(!state.is_expired());
    }

    #[test]
    fn test_timeout_state_expiration() {
        let state = TimeoutState::new(Duration::from_millis(100));
        thread::sleep(Duration::from_millis(150));
        assert!(state.is_expired());
    }

    #[test]
    fn test_timeout_state_cancellation() {
        let mut state = TimeoutState::new(Duration::from_millis(100));
        state.cancelled = true;
        thread::sleep(Duration::from_millis(150));
        assert!(!state.is_expired());
    }
}

