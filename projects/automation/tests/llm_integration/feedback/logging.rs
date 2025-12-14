#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_feedback_creation() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        assert_eq!(feedback.logger_name, "test_logger");
    }

    #[test]
    fn test_get_log_level() {
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::Initializing), "INFO");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::PreparingContext), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::SendingToLLM), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::ProcessingByLLM), "INFO");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::ValidatingOutput), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::Complete), "INFO");
    }

    #[test]
    fn test_get_stage_name() {
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::Initializing), "INITIALIZING");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::PreparingContext), "PREPARING_CONTEXT");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::SendingToLLM), "SENDING_TO_LLM");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::ProcessingByLLM), "PROCESSING_BY_LLM");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::ValidatingOutput), "VALIDATING_OUTPUT");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::Complete), "COMPLETE");
    }

    #[test]
    fn test_format_log_entry() {
        let entry = LogProgressFeedback::format_log_entry(
            "test_logger",
            "INFO",
            "INITIALIZING",
            "Starting refinement",
            "1234567890.123",
        );
        assert!(entry.contains("test_logger"));
        assert!(entry.contains("INFO"));
        assert!(entry.contains("INITIALIZING"));
        assert!(entry.contains("Starting refinement"));
        assert!(entry.contains("1234567890.123"));
    }

    #[test]
    fn test_report_progress() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        // Should not panic
        feedback.report_progress(RefinementStage::Initializing, "Test message");
    }

    #[test]
    fn test_report_completion_with_llm() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec!["Add documentation".to_string()],
            changes_made: vec!["Formatted code".to_string()],
        };
        // Should not panic
        feedback.report_completion(&result);
    }

    #[test]
    fn test_report_completion_with_fallback() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: false,
            fallback_reason: Some("LLM unavailable".to_string()),
            confidence: 0.8,
            suggestions: vec![],
            changes_made: vec![],
        };
        // Should not panic
        feedback.report_completion(&result);
    }

    #[test]
    fn test_report_error() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        // Should not panic
        feedback.report_error("Test error");
    }

    #[test]
    fn test_timestamp_format() {
        let timestamp = LogProgressFeedback::get_timestamp();
        // Should contain a dot for milliseconds
        assert!(timestamp.contains(".") || timestamp == "unknown");
    }
}

