//! CLI Progress Feedback implementation
//!
//! Provides real-time progress feedback through console output with status messages
//! and progress indicators.

use crate::llm_integration::executor::RefinementResult;
use crate::llm_integration::feedback::{ProgressFeedback, RefinementStage};
use std::io::Write;

/// CLI-based progress feedback implementation
///
/// Outputs progress updates to stdout with stage-specific messages and formatting.
pub struct CLIProgressFeedback {
    /// Whether to use verbose output
    verbose: bool,
}

impl CLIProgressFeedback {
    /// Create a new CLI progress feedback handler
    ///
    /// # Arguments
    ///
    /// * `verbose` - If true, output detailed messages; if false, output minimal messages
    pub fn new(verbose: bool) -> Self {
        Self { verbose }
    }

    /// Get the stage indicator string
    fn get_stage_indicator(stage: RefinementStage) -> &'static str {
        match stage {
            RefinementStage::Initializing => "⚙️ ",
            RefinementStage::PreparingContext => "📋",
            RefinementStage::SendingToLLM => "📤",
            RefinementStage::ProcessingByLLM => "🔄",
            RefinementStage::ValidatingOutput => "✓ ",
            RefinementStage::Complete => "✅",
        }
    }

    /// Get the stage name
    fn get_stage_name(stage: RefinementStage) -> &'static str {
        match stage {
            RefinementStage::Initializing => "Initializing",
            RefinementStage::PreparingContext => "Preparing Context",
            RefinementStage::SendingToLLM => "Sending to LLM",
            RefinementStage::ProcessingByLLM => "Processing",
            RefinementStage::ValidatingOutput => "Validating",
            RefinementStage::Complete => "Complete",
        }
    }

    /// Format a progress message
    fn format_message(stage: RefinementStage, message: &str) -> String {
        let indicator = Self::get_stage_indicator(stage);
        let stage_name = Self::get_stage_name(stage);
        format!("{} [{}] {}", indicator, stage_name, message)
    }
}

impl ProgressFeedback for CLIProgressFeedback {
    fn report_progress(&self, stage: RefinementStage, message: &str) {
        if self.verbose {
            let formatted = Self::format_message(stage, message);
            let _ = writeln!(std::io::stdout(), "{}", formatted);
            let _ = std::io::stdout().flush();
        }
    }

    fn report_completion(&self, result: &RefinementResult) {
        if self.verbose {
            let status = if result.used_llm {
                format!(
                    "✅ Refinement complete (confidence: {:.0}%)",
                    result.confidence * 100.0
                )
            } else {
                let reason = result
                    .fallback_reason
                    .as_ref()
                    .map(|r| r.as_str())
                    .unwrap_or("Unknown reason");
                format!("⚠️  Fallback to static generation: {}", reason)
            };

            let _ = writeln!(std::io::stdout(), "{}", status);

            if !result.suggestions.is_empty() {
                let _ = writeln!(std::io::stdout(), "💡 Suggestions:");
                for suggestion in &result.suggestions {
                    let _ = writeln!(std::io::stdout(), "  - {}", suggestion);
                }
            }

            if !result.changes_made.is_empty() && result.used_llm {
                let _ = writeln!(std::io::stdout(), "📝 Changes made:");
                for change in &result.changes_made {
                    let _ = writeln!(std::io::stdout(), "  - {}", change);
                }
            }

            let _ = std::io::stdout().flush();
        }
    }

    fn report_error(&self, error: &str) {
        if self.verbose {
            let _ = writeln!(std::io::stderr(), "❌ Error: {}", error);
            let _ = std::io::stderr().flush();
        }
    }
}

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
