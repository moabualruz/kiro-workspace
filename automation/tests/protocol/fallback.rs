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

