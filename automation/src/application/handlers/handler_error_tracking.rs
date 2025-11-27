//! Handler error tracking and recovery strategies.
//!
//! This module provides error handling for event handlers, including:
//! - Error isolation (one handler's failure doesn't affect others)
//! - Error logging with context
//! - Error recovery strategies
//! - Metrics for handler failures

use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Information about a handler error
#[derive(Debug, Clone)]
pub struct HandlerError {
    /// Name of the handler that failed
    pub handler_name: String,
    /// Event type being processed
    pub event_type: String,
    /// Error message
    pub error_message: String,
    /// When the error occurred
    pub timestamp: DateTime<Utc>,
    /// Error context (additional details)
    pub context: HashMap<String, String>,
}

impl HandlerError {
    /// Creates a new handler error
    pub fn new(
        handler_name: impl Into<String>,
        event_type: impl Into<String>,
        error_message: impl Into<String>,
    ) -> Self {
        Self {
            handler_name: handler_name.into(),
            event_type: event_type.into(),
            error_message: error_message.into(),
            timestamp: Utc::now(),
            context: HashMap::new(),
        }
    }

    /// Adds context to the error
    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.insert(key.into(), value.into());
        self
    }

    /// Gets a formatted error message with context
    pub fn formatted_message(&self) -> String {
        let mut msg = format!(
            "Handler '{}' failed for event type '{}': {}",
            self.handler_name, self.event_type, self.error_message
        );

        if !self.context.is_empty() {
            msg.push_str("\nContext:");
            for (key, value) in &self.context {
                msg.push_str(&format!("\n  {}: {}", key, value));
            }
        }

        msg
    }
}

/// Metrics for handler execution and failures
#[derive(Debug, Clone)]
pub struct HandlerMetrics {
    /// Total number of handler invocations
    pub total_invocations: u64,
    /// Number of successful handler invocations
    pub successful_invocations: u64,
    /// Number of failed handler invocations
    pub failed_invocations: u64,
}

impl HandlerMetrics {
    /// Creates new handler metrics
    pub fn new() -> Self {
        Self {
            total_invocations: 0,
            successful_invocations: 0,
            failed_invocations: 0,
        }
    }

    /// Gets the failure rate as a percentage
    pub fn failure_rate(&self) -> f64 {
        if self.total_invocations == 0 {
            0.0
        } else {
            (self.failed_invocations as f64 / self.total_invocations as f64) * 100.0
        }
    }

    /// Gets the success rate as a percentage
    pub fn success_rate(&self) -> f64 {
        100.0 - self.failure_rate()
    }
}

impl Default for HandlerMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Error tracking and recovery for handlers
///
/// This component tracks handler errors, provides error isolation,
/// and implements recovery strategies.
#[derive(Clone)]
pub struct HandlerErrorTracker {
    /// List of recent errors
    errors: Arc<RwLock<Vec<HandlerError>>>,
    /// Metrics per handler
    metrics: Arc<RwLock<HashMap<String, HandlerMetrics>>>,
    /// Maximum number of errors to track
    max_errors: usize,
}

impl HandlerErrorTracker {
    /// Creates a new error tracker
    pub fn new() -> Self {
        Self::with_capacity(1000)
    }

    /// Creates a new error tracker with specified capacity
    pub fn with_capacity(max_errors: usize) -> Self {
        Self {
            errors: Arc::new(RwLock::new(Vec::new())),
            metrics: Arc::new(RwLock::new(HashMap::new())),
            max_errors,
        }
    }

    /// Records a handler error
    pub fn record_error(&self, error: HandlerError) -> Result<(), String> {
        // Record the error
        {
            let mut errors = self.errors.write().map_err(|e| e.to_string())?;
            errors.push(error.clone());

            // Keep only the most recent errors
            if errors.len() > self.max_errors {
                errors.remove(0);
            }
        }

        // Update metrics
        {
            let mut metrics = self.metrics.write().map_err(|e| e.to_string())?;
            let handler_metrics = metrics
                .entry(error.handler_name.clone())
                .or_insert_with(HandlerMetrics::new);

            handler_metrics.total_invocations += 1;
            handler_metrics.failed_invocations += 1;
        }

        // Log the error
        eprintln!("{}", error.formatted_message());

        Ok(())
    }

    /// Records a successful handler invocation
    pub fn record_success(&self, handler_name: &str) -> Result<(), String> {
        let mut metrics = self.metrics.write().map_err(|e| e.to_string())?;
        let handler_metrics = metrics
            .entry(handler_name.to_string())
            .or_insert_with(HandlerMetrics::new);

        handler_metrics.total_invocations += 1;
        handler_metrics.successful_invocations += 1;

        Ok(())
    }

    /// Gets all recorded errors
    pub fn get_errors(&self) -> Result<Vec<HandlerError>, String> {
        let errors = self.errors.read().map_err(|e| e.to_string())?;
        Ok(errors.clone())
    }

    /// Gets errors for a specific handler
    pub fn get_handler_errors(&self, handler_name: &str) -> Result<Vec<HandlerError>, String> {
        let errors = self.errors.read().map_err(|e| e.to_string())?;
        Ok(errors
            .iter()
            .filter(|e| e.handler_name == handler_name)
            .cloned()
            .collect())
    }

    /// Gets errors for a specific event type
    pub fn get_event_type_errors(&self, event_type: &str) -> Result<Vec<HandlerError>, String> {
        let errors = self.errors.read().map_err(|e| e.to_string())?;
        Ok(errors
            .iter()
            .filter(|e| e.event_type == event_type)
            .cloned()
            .collect())
    }

    /// Gets the count of recorded errors
    pub fn error_count(&self) -> Result<usize, String> {
        let errors = self.errors.read().map_err(|e| e.to_string())?;
        Ok(errors.len())
    }

    /// Gets metrics for a specific handler
    pub fn get_handler_metrics(
        &self,
        handler_name: &str,
    ) -> Result<Option<HandlerMetrics>, String> {
        let metrics = self.metrics.read().map_err(|e| e.to_string())?;
        Ok(metrics.get(handler_name).cloned())
    }

    /// Gets all handler metrics
    pub fn get_all_metrics(&self) -> Result<HashMap<String, HandlerMetrics>, String> {
        let metrics = self.metrics.read().map_err(|e| e.to_string())?;
        Ok(metrics.clone())
    }

    /// Gets the total number of handler invocations
    pub fn total_invocations(&self) -> Result<u64, String> {
        let metrics = self.metrics.read().map_err(|e| e.to_string())?;
        Ok(metrics.values().map(|m| m.total_invocations).sum())
    }

    /// Gets the total number of failed invocations
    pub fn total_failures(&self) -> Result<u64, String> {
        let metrics = self.metrics.read().map_err(|e| e.to_string())?;
        Ok(metrics.values().map(|m| m.failed_invocations).sum())
    }

    /// Gets the overall failure rate
    pub fn overall_failure_rate(&self) -> Result<f64, String> {
        let metrics = self.metrics.read().map_err(|e| e.to_string())?;
        let total_invocations: u64 = metrics.values().map(|m| m.total_invocations).sum();
        let total_failures: u64 = metrics.values().map(|m| m.failed_invocations).sum();

        if total_invocations == 0 {
            Ok(0.0)
        } else {
            Ok((total_failures as f64 / total_invocations as f64) * 100.0)
        }
    }

    /// Clears all recorded errors
    pub fn clear_errors(&self) -> Result<(), String> {
        self.errors.write().map_err(|e| e.to_string())?.clear();
        Ok(())
    }

    /// Clears all metrics
    pub fn clear_metrics(&self) -> Result<(), String> {
        self.metrics.write().map_err(|e| e.to_string())?.clear();
        Ok(())
    }

    /// Clears all errors and metrics
    pub fn clear_all(&self) -> Result<(), String> {
        self.clear_errors()?;
        self.clear_metrics()?;
        Ok(())
    }
}

impl Default for HandlerErrorTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handler_error_creation() {
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error");
        assert_eq!(error.handler_name, "TestHandler");
        assert_eq!(error.event_type, "UserCreated");
        assert_eq!(error.error_message, "Test error");
    }

    #[test]
    fn test_handler_error_with_context() {
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error")
            .with_context("user_id", "123")
            .with_context("email", "test@example.com");

        assert_eq!(error.context.len(), 2);
        assert_eq!(error.context.get("user_id"), Some(&"123".to_string()));
        assert_eq!(
            error.context.get("email"),
            Some(&"test@example.com".to_string())
        );
    }

    #[test]
    fn test_handler_error_formatted_message() {
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error")
            .with_context("user_id", "123");

        let msg = error.formatted_message();
        assert!(msg.contains("TestHandler"));
        assert!(msg.contains("UserCreated"));
        assert!(msg.contains("Test error"));
        assert!(msg.contains("user_id"));
        assert!(msg.contains("123"));
    }

    #[test]
    fn test_handler_metrics_creation() {
        let metrics = HandlerMetrics::new();
        assert_eq!(metrics.total_invocations, 0);
        assert_eq!(metrics.successful_invocations, 0);
        assert_eq!(metrics.failed_invocations, 0);
    }

    #[test]
    fn test_handler_metrics_failure_rate() {
        let mut metrics = HandlerMetrics::new();
        metrics.total_invocations = 10;
        metrics.failed_invocations = 2;

        assert_eq!(metrics.failure_rate(), 20.0);
        assert_eq!(metrics.success_rate(), 80.0);
    }

    #[test]
    fn test_handler_metrics_zero_invocations() {
        let metrics = HandlerMetrics::new();
        assert_eq!(metrics.failure_rate(), 0.0);
        assert_eq!(metrics.success_rate(), 100.0);
    }

    #[test]
    fn test_error_tracker_creation() {
        let tracker = HandlerErrorTracker::new();
        assert_eq!(tracker.error_count().unwrap(), 0);
    }

    #[test]
    fn test_error_tracker_record_error() {
        let tracker = HandlerErrorTracker::new();
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error");

        assert!(tracker.record_error(error).is_ok());
        assert_eq!(tracker.error_count().unwrap(), 1);
    }

    #[test]
    fn test_error_tracker_record_success() {
        let tracker = HandlerErrorTracker::new();

        assert!(tracker.record_success("TestHandler").is_ok());
        let metrics = tracker.get_handler_metrics("TestHandler").unwrap();
        assert!(metrics.is_some());
        assert_eq!(metrics.unwrap().successful_invocations, 1);
    }

    #[test]
    fn test_error_tracker_get_errors() {
        let tracker = HandlerErrorTracker::new();
        let error1 = HandlerError::new("Handler1", "UserCreated", "Error 1");
        let error2 = HandlerError::new("Handler2", "ProjectCreated", "Error 2");

        tracker.record_error(error1).unwrap();
        tracker.record_error(error2).unwrap();

        let errors = tracker.get_errors().unwrap();
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn test_error_tracker_get_handler_errors() {
        let tracker = HandlerErrorTracker::new();
        let error1 = HandlerError::new("Handler1", "UserCreated", "Error 1");
        let error2 = HandlerError::new("Handler1", "ProjectCreated", "Error 2");
        let error3 = HandlerError::new("Handler2", "UserCreated", "Error 3");

        tracker.record_error(error1).unwrap();
        tracker.record_error(error2).unwrap();
        tracker.record_error(error3).unwrap();

        let handler1_errors = tracker.get_handler_errors("Handler1").unwrap();
        assert_eq!(handler1_errors.len(), 2);

        let handler2_errors = tracker.get_handler_errors("Handler2").unwrap();
        assert_eq!(handler2_errors.len(), 1);
    }

    #[test]
    fn test_error_tracker_get_event_type_errors() {
        let tracker = HandlerErrorTracker::new();
        let error1 = HandlerError::new("Handler1", "UserCreated", "Error 1");
        let error2 = HandlerError::new("Handler2", "UserCreated", "Error 2");
        let error3 = HandlerError::new("Handler3", "ProjectCreated", "Error 3");

        tracker.record_error(error1).unwrap();
        tracker.record_error(error2).unwrap();
        tracker.record_error(error3).unwrap();

        let user_created_errors = tracker.get_event_type_errors("UserCreated").unwrap();
        assert_eq!(user_created_errors.len(), 2);

        let project_created_errors = tracker.get_event_type_errors("ProjectCreated").unwrap();
        assert_eq!(project_created_errors.len(), 1);
    }

    #[test]
    fn test_error_tracker_get_handler_metrics() {
        let tracker = HandlerErrorTracker::new();
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error");

        tracker.record_error(error).unwrap();
        tracker.record_success("TestHandler").unwrap();

        let metrics = tracker.get_handler_metrics("TestHandler").unwrap();
        assert!(metrics.is_some());
        let m = metrics.unwrap();
        assert_eq!(m.total_invocations, 2);
        assert_eq!(m.failed_invocations, 1);
        assert_eq!(m.successful_invocations, 1);
    }

    #[test]
    fn test_error_tracker_total_invocations() {
        let tracker = HandlerErrorTracker::new();

        tracker.record_success("Handler1").unwrap();
        tracker.record_success("Handler1").unwrap();
        tracker.record_success("Handler2").unwrap();

        assert_eq!(tracker.total_invocations().unwrap(), 3);
    }

    #[test]
    fn test_error_tracker_total_failures() {
        let tracker = HandlerErrorTracker::new();
        let error1 = HandlerError::new("Handler1", "UserCreated", "Error 1");
        let error2 = HandlerError::new("Handler2", "ProjectCreated", "Error 2");

        tracker.record_error(error1).unwrap();
        tracker.record_error(error2).unwrap();
        tracker.record_success("Handler1").unwrap();

        assert_eq!(tracker.total_failures().unwrap(), 2);
    }

    #[test]
    fn test_error_tracker_overall_failure_rate() {
        let tracker = HandlerErrorTracker::new();
        let error = HandlerError::new("Handler1", "UserCreated", "Error 1");

        tracker.record_error(error).unwrap();
        tracker.record_success("Handler1").unwrap();
        tracker.record_success("Handler1").unwrap();

        let failure_rate = tracker.overall_failure_rate().unwrap();
        assert!((failure_rate - 33.33).abs() < 0.1); // Approximately 33.33%
    }

    #[test]
    fn test_error_tracker_clear_errors() {
        let tracker = HandlerErrorTracker::new();
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error");

        tracker.record_error(error).unwrap();
        assert_eq!(tracker.error_count().unwrap(), 1);

        tracker.clear_errors().unwrap();
        assert_eq!(tracker.error_count().unwrap(), 0);
    }

    #[test]
    fn test_error_tracker_clear_metrics() {
        let tracker = HandlerErrorTracker::new();

        tracker.record_success("Handler1").unwrap();
        assert_eq!(tracker.total_invocations().unwrap(), 1);

        tracker.clear_metrics().unwrap();
        assert_eq!(tracker.total_invocations().unwrap(), 0);
    }

    #[test]
    fn test_error_tracker_clear_all() {
        let tracker = HandlerErrorTracker::new();
        let error = HandlerError::new("TestHandler", "UserCreated", "Test error");

        tracker.record_error(error).unwrap();
        tracker.record_success("Handler1").unwrap();

        assert_eq!(tracker.error_count().unwrap(), 1);
        assert_eq!(tracker.total_invocations().unwrap(), 2);

        tracker.clear_all().unwrap();

        assert_eq!(tracker.error_count().unwrap(), 0);
        assert_eq!(tracker.total_invocations().unwrap(), 0);
    }

    #[test]
    fn test_error_tracker_capacity() {
        let tracker = HandlerErrorTracker::with_capacity(3);

        for i in 0..5 {
            let error = HandlerError::new("Handler", "Event", format!("Error {}", i));
            tracker.record_error(error).unwrap();
        }

        // Should only keep the last 3 errors
        assert_eq!(tracker.error_count().unwrap(), 3);
    }

    #[test]
    fn test_error_tracker_get_all_metrics() {
        let tracker = HandlerErrorTracker::new();

        tracker.record_success("Handler1").unwrap();
        tracker.record_success("Handler2").unwrap();

        let metrics = tracker.get_all_metrics().unwrap();
        assert_eq!(metrics.len(), 2);
        assert!(metrics.contains_key("Handler1"));
        assert!(metrics.contains_key("Handler2"));
    }
}
