//! Timeout management for AI-Automation Protocol

use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::logger::InteractionLogger;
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

