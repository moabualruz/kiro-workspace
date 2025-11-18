//! Fallback mechanism for AI-Automation Protocol

use crate::protocol::error::ProtocolResult;
use crate::protocol::logger::InteractionLogger;
use std::sync::{Arc, Mutex};

/// Fallback trigger reason
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    /// AI request timed out
    Timeout,
    /// AI service returned an error
    AiError,
    /// AI service is unavailable
    Unavailable,
}

impl FallbackReason {
    /// Gets the reason as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            FallbackReason::Timeout => "timeout",
            FallbackReason::AiError => "ai_error",
            FallbackReason::Unavailable => "unavailable",
        }
    }
}

/// Fallback statistics
#[derive(Debug, Clone)]
pub struct FallbackStats {
    /// Total number of fallbacks triggered
    pub total_fallbacks: u64,
    /// Number of fallbacks due to timeout
    pub timeout_fallbacks: u64,
    /// Number of fallbacks due to AI errors
    pub error_fallbacks: u64,
    /// Number of fallbacks due to unavailability
    pub unavailable_fallbacks: u64,
}

impl FallbackStats {
    /// Creates new fallback statistics
    pub fn new() -> Self {
        Self {
            total_fallbacks: 0,
            timeout_fallbacks: 0,
            error_fallbacks: 0,
            unavailable_fallbacks: 0,
        }
    }

    /// Records a fallback event
    fn record_fallback(&mut self, reason: FallbackReason) {
        self.total_fallbacks += 1;
        match reason {
            FallbackReason::Timeout => self.timeout_fallbacks += 1,
            FallbackReason::AiError => self.error_fallbacks += 1,
            FallbackReason::Unavailable => self.unavailable_fallbacks += 1,
        }
    }

    /// Gets the fallback rate (percentage)
    pub fn fallback_rate(&self) -> f64 {
        if self.total_fallbacks == 0 {
            0.0
        } else {
            (self.total_fallbacks as f64 / (self.total_fallbacks as f64 + 1.0)) * 100.0
        }
    }
}

impl Default for FallbackStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for fallback handling
pub trait FallbackHandler: Send + Sync {
    /// Triggers fallback mechanism on timeout
    fn trigger_fallback_on_timeout(&self, request_id: &str) -> ProtocolResult<String>;

    /// Triggers fallback mechanism on AI error
    fn trigger_fallback_on_error(&self, request_id: &str, error: &str) -> ProtocolResult<String>;

    /// Triggers fallback mechanism on unavailability
    fn trigger_fallback_on_unavailable(&self, request_id: &str) -> ProtocolResult<String>;

    /// Generates static response
    fn generate_static_response(&self, request_id: &str) -> ProtocolResult<String>;

    /// Gets fallback statistics
    fn get_statistics(&self) -> FallbackStats;

    /// Resets fallback statistics
    fn reset_statistics(&self);
}

/// Default fallback handler with statistics tracking
pub struct DefaultFallbackHandler {
    stats: Arc<Mutex<FallbackStats>>,
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl DefaultFallbackHandler {
    /// Creates a new fallback handler
    pub fn new() -> Self {
        Self {
            stats: Arc::new(Mutex::new(FallbackStats::new())),
            logger: None,
        }
    }

    /// Creates a new fallback handler with logger
    pub fn with_logger(logger: Arc<dyn InteractionLogger>) -> Self {
        Self {
            stats: Arc::new(Mutex::new(FallbackStats::new())),
            logger: Some(logger),
        }
    }

    /// Records a fallback event and logs it
    fn record_and_log_fallback(
        &self,
        request_id: &str,
        reason: FallbackReason,
    ) -> ProtocolResult<()> {
        // Update statistics
        if let Ok(mut stats) = self.stats.lock() {
            stats.record_fallback(reason);
        }

        // Log the fallback event
        if let Some(logger) = &self.logger {
            logger.log_fallback(request_id, reason.as_str()).ok();
        }

        eprintln!(
            "[WARN] Fallback triggered for request {}: {}",
            request_id,
            reason.as_str()
        );

        Ok(())
    }
}

impl Default for DefaultFallbackHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl FallbackHandler for DefaultFallbackHandler {
    fn trigger_fallback_on_timeout(&self, request_id: &str) -> ProtocolResult<String> {
        self.record_and_log_fallback(request_id, FallbackReason::Timeout)?;
        self.generate_static_response(request_id)
    }

    fn trigger_fallback_on_error(&self, request_id: &str, error: &str) -> ProtocolResult<String> {
        self.record_and_log_fallback(request_id, FallbackReason::AiError)?;

        // Log the error details
        if let Some(logger) = &self.logger {
            logger
                .log_error(request_id, &format!("AI error: {}", error))
                .ok();
        }

        self.generate_static_response(request_id)
    }

    fn trigger_fallback_on_unavailable(&self, request_id: &str) -> ProtocolResult<String> {
        self.record_and_log_fallback(request_id, FallbackReason::Unavailable)?;
        self.generate_static_response(request_id)
    }

    fn generate_static_response(&self, _request_id: &str) -> ProtocolResult<String> {
        // Static generation will be implemented with actual logic
        Ok("Static response generated".to_string())
    }

    fn get_statistics(&self) -> FallbackStats {
        self.stats
            .lock()
            .map(|stats| stats.clone())
            .unwrap_or_else(|_| FallbackStats::new())
    }

    fn reset_statistics(&self) {
        if let Ok(mut stats) = self.stats.lock() {
            *stats = FallbackStats::new();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_reason_as_str() {
        assert_eq!(FallbackReason::Timeout.as_str(), "timeout");
        assert_eq!(FallbackReason::AiError.as_str(), "ai_error");
        assert_eq!(FallbackReason::Unavailable.as_str(), "unavailable");
    }

    #[test]
    fn test_fallback_stats_creation() {
        let stats = FallbackStats::new();
        assert_eq!(stats.total_fallbacks, 0);
        assert_eq!(stats.timeout_fallbacks, 0);
        assert_eq!(stats.error_fallbacks, 0);
        assert_eq!(stats.unavailable_fallbacks, 0);
    }

    #[test]
    fn test_fallback_stats_record_timeout() {
        let mut stats = FallbackStats::new();
        stats.record_fallback(FallbackReason::Timeout);
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.timeout_fallbacks, 1);
        assert_eq!(stats.error_fallbacks, 0);
        assert_eq!(stats.unavailable_fallbacks, 0);
    }

    #[test]
    fn test_fallback_stats_record_error() {
        let mut stats = FallbackStats::new();
        stats.record_fallback(FallbackReason::AiError);
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.timeout_fallbacks, 0);
        assert_eq!(stats.error_fallbacks, 1);
        assert_eq!(stats.unavailable_fallbacks, 0);
    }

    #[test]
    fn test_fallback_stats_record_unavailable() {
        let mut stats = FallbackStats::new();
        stats.record_fallback(FallbackReason::Unavailable);
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.timeout_fallbacks, 0);
        assert_eq!(stats.error_fallbacks, 0);
        assert_eq!(stats.unavailable_fallbacks, 1);
    }

    #[test]
    fn test_fallback_stats_multiple_records() {
        let mut stats = FallbackStats::new();
        stats.record_fallback(FallbackReason::Timeout);
        stats.record_fallback(FallbackReason::Timeout);
        stats.record_fallback(FallbackReason::AiError);
        stats.record_fallback(FallbackReason::Unavailable);

        assert_eq!(stats.total_fallbacks, 4);
        assert_eq!(stats.timeout_fallbacks, 2);
        assert_eq!(stats.error_fallbacks, 1);
        assert_eq!(stats.unavailable_fallbacks, 1);
    }

    #[test]
    fn test_fallback_handler_creation() {
        let _handler = DefaultFallbackHandler::new();
    }

    #[test]
    fn test_trigger_fallback_on_timeout() {
        let handler = DefaultFallbackHandler::new();
        let result = handler.trigger_fallback_on_timeout("req-1");
        assert!(result.is_ok());

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.timeout_fallbacks, 1);
    }

    #[test]
    fn test_trigger_fallback_on_error() {
        let handler = DefaultFallbackHandler::new();
        let result = handler.trigger_fallback_on_error("req-1", "Connection refused");
        assert!(result.is_ok());

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.error_fallbacks, 1);
    }

    #[test]
    fn test_trigger_fallback_on_unavailable() {
        let handler = DefaultFallbackHandler::new();
        let result = handler.trigger_fallback_on_unavailable("req-1");
        assert!(result.is_ok());

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 1);
        assert_eq!(stats.unavailable_fallbacks, 1);
    }

    #[test]
    fn test_generate_static_response() {
        let handler = DefaultFallbackHandler::new();
        let result = handler.generate_static_response("req-1");
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_get_statistics() {
        let handler = DefaultFallbackHandler::new();
        handler.trigger_fallback_on_timeout("req-1").ok();
        handler.trigger_fallback_on_error("req-2", "Error").ok();

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 2);
        assert_eq!(stats.timeout_fallbacks, 1);
        assert_eq!(stats.error_fallbacks, 1);
    }

    #[test]
    fn test_reset_statistics() {
        let handler = DefaultFallbackHandler::new();
        handler.trigger_fallback_on_timeout("req-1").ok();
        handler.trigger_fallback_on_error("req-2", "Error").ok();

        let stats_before = handler.get_statistics();
        assert_eq!(stats_before.total_fallbacks, 2);

        handler.reset_statistics();

        let stats_after = handler.get_statistics();
        assert_eq!(stats_after.total_fallbacks, 0);
        assert_eq!(stats_after.timeout_fallbacks, 0);
        assert_eq!(stats_after.error_fallbacks, 0);
    }

    #[test]
    fn test_fallback_handler_with_logger() {
        use crate::protocol::logger::AuditTrailLogger;
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());

        let handler = DefaultFallbackHandler::with_logger(logger);
        let result = handler.trigger_fallback_on_timeout("req-1");
        assert!(result.is_ok());

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 1);
    }

    #[test]
    fn test_multiple_fallback_triggers() {
        let handler = DefaultFallbackHandler::new();

        handler.trigger_fallback_on_timeout("req-1").ok();
        handler.trigger_fallback_on_timeout("req-2").ok();
        handler.trigger_fallback_on_error("req-3", "Error 1").ok();
        handler.trigger_fallback_on_error("req-4", "Error 2").ok();
        handler.trigger_fallback_on_unavailable("req-5").ok();

        let stats = handler.get_statistics();
        assert_eq!(stats.total_fallbacks, 5);
        assert_eq!(stats.timeout_fallbacks, 2);
        assert_eq!(stats.error_fallbacks, 2);
        assert_eq!(stats.unavailable_fallbacks, 1);
    }
}
