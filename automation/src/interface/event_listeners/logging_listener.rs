//! Logging event listener.
//!
//! This module provides an event listener that logs domain events for debugging and auditing.

use super::EventListener;

/// Logging event listener
pub struct LoggingEventListener;

impl EventListener for LoggingEventListener {
    fn on_event(&self, event_type: &str, event_data: &str) -> Result<(), String> {
        // Log the event
        println!("[EVENT] {}: {}", event_type, event_data);
        Ok(())
    }
}

impl LoggingEventListener {
    /// Create a new logging event listener
    pub fn new() -> Self {
        Self
    }
}

impl Default for LoggingEventListener {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_on_event() {
        let listener = LoggingEventListener::new();
        let result = listener.on_event("TestEvent", "test data");
        assert!(result.is_ok());
    }
}
