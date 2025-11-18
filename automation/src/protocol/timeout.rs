//! Timeout management for AI-Automation Protocol

use crate::protocol::error::{ProtocolError, ProtocolResult};
use crate::protocol::logger::InteractionLogger;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Trait for timeout management
pub trait TimeoutManager: Send + Sync {
    /// Starts a timeout for a request
    fn start_timeout(&self, request_id: &str, duration: Duration) -> ProtocolResult<()>;

    /// Cancels a timeout
    fn cancel_timeout(&self, request_id: &str) -> ProtocolResult<()>;

    /// Checks if a request has timed out
    fn is_timed_out(&self, request_id: &str) -> bool;

    /// Gets the elapsed time for a request
    fn get_elapsed_time(&self, request_id: &str) -> Option<Duration>;
}

/// Tracks timeout state for a request
#[derive(Debug, Clone)]
struct TimeoutState {
    start_time: Instant,
    duration: Duration,
    cancelled: bool,
}

impl TimeoutState {
    /// Creates a new timeout state
    fn new(duration: Duration) -> Self {
        Self {
            start_time: Instant::now(),
            duration,
            cancelled: false,
        }
    }

    /// Checks if the timeout has expired
    fn is_expired(&self) -> bool {
        !self.cancelled && self.start_time.elapsed() >= self.duration
    }

    /// Gets the elapsed time
    fn elapsed(&self) -> Duration {
        self.start_time.elapsed()
    }
}

/// Default timeout manager implementation
pub struct DefaultTimeoutManager {
    timeout_duration: Duration,
    active_timeouts: Arc<Mutex<HashMap<String, TimeoutState>>>,
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl DefaultTimeoutManager {
    /// Creates a new timeout manager with default duration
    pub fn new(timeout_duration: Duration) -> Self {
        Self {
            timeout_duration,
            active_timeouts: Arc::new(Mutex::new(HashMap::new())),
            logger: None,
        }
    }

    /// Creates a new timeout manager with logger
    pub fn with_logger(timeout_duration: Duration, logger: Arc<dyn InteractionLogger>) -> Self {
        Self {
            timeout_duration,
            active_timeouts: Arc::new(Mutex::new(HashMap::new())),
            logger: Some(logger),
        }
    }

    /// Gets the timeout duration
    pub fn timeout_duration(&self) -> Duration {
        self.timeout_duration
    }

    /// Gets the number of active timeouts
    pub fn active_timeout_count(&self) -> usize {
        self.active_timeouts
            .lock()
            .map(|timeouts| timeouts.len())
            .unwrap_or(0)
    }

    /// Cleans up expired timeouts
    pub fn cleanup_expired(&self) {
        if let Ok(mut timeouts) = self.active_timeouts.lock() {
            timeouts.retain(|_, state| !state.is_expired());
        }
    }
}

impl TimeoutManager for DefaultTimeoutManager {
    fn start_timeout(&self, request_id: &str, duration: Duration) -> ProtocolResult<()> {
        let timeout_state = TimeoutState::new(duration);

        self.active_timeouts
            .lock()
            .map_err(|e| ProtocolError::TimeoutError(format!("Failed to acquire lock: {}", e)))?
            .insert(request_id.to_string(), timeout_state);

        Ok(())
    }

    fn cancel_timeout(&self, request_id: &str) -> ProtocolResult<()> {
        let mut timeouts = self
            .active_timeouts
            .lock()
            .map_err(|e| ProtocolError::TimeoutError(format!("Failed to acquire lock: {}", e)))?;

        if let Some(state) = timeouts.get_mut(request_id) {
            state.cancelled = true;
        }

        timeouts.remove(request_id);
        Ok(())
    }

    fn is_timed_out(&self, request_id: &str) -> bool {
        if let Ok(timeouts) = self.active_timeouts.lock() {
            if let Some(state) = timeouts.get(request_id) {
                return state.is_expired();
            }
        }
        false
    }

    fn get_elapsed_time(&self, request_id: &str) -> Option<Duration> {
        self.active_timeouts
            .lock()
            .ok()
            .and_then(|timeouts| timeouts.get(request_id).map(|state| state.elapsed()))
    }
}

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
