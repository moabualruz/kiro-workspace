#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_feedback_creation() {
        let feedback = CLIProgressFeedback::new(true);
        assert!(feedback.verbose);

        let feedback = CLIProgressFeedback::new(false);
        assert!(!feedback.verbose);
    }

    #[test]
    fn test_stage_indicator() {
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::Initializing), "⚙️ ");
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::PreparingContext), "📋");
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::SendingToLLM), "📤");
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::ProcessingByLLM), "🔄");
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::ValidatingOutput), "✓ ");
        assert_eq!(CLIProgressFeedback::get_stage_indicator(RefinementStage::Complete), "✅");
    }

    #[test]
    fn test_stage_name() {
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::Initializing), "Initializing");
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::PreparingContext), "Preparing Context");
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::SendingToLLM), "Sending to LLM");
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::ProcessingByLLM), "Processing");
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::ValidatingOutput), "Validating");
        assert_eq!(CLIProgressFeedback::get_stage_name(RefinementStage::Complete), "Complete");
    }

    #[test]
    fn test_format_message() {
        let message = CLIProgressFeedback::format_message(
            RefinementStage::Initializing,
            "Starting refinement",
        );
        assert!(message.contains("Initializing"));
        assert!(message.contains("Starting refinement"));
    }

    #[test]
    fn test_report_progress_verbose() {
        let feedback = CLIProgressFeedback::new(true);
        // Should not panic
        feedback.report_progress(RefinementStage::Initializing, "Test message");
    }

    #[test]
    fn test_report_progress_silent() {
        let feedback = CLIProgressFeedback::new(false);
        // Should not panic and should not output
        feedback.report_progress(RefinementStage::Initializing, "Test message");
    }

    #[test]
    fn test_report_completion_with_llm() {
        let feedback = CLIProgressFeedback::new(true);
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
        let feedback = CLIProgressFeedback::new(true);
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
        let feedback = CLIProgressFeedback::new(true);
        // Should not panic
        feedback.report_error("Test error");
    }

    #[test]
    fn test_report_error_silent() {
        let feedback = CLIProgressFeedback::new(false);
        // Should not panic and should not output
        feedback.report_error("Test error");
    }
}

