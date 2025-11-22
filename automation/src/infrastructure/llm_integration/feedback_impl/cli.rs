//! CLI Progress Feedback implementation
//!
//! Provides real-time progress feedback through console output with status messages
//! and progress indicators.

use crate::infrastructure::llm_integration::executor::RefinementResult;
use crate::infrastructure::llm_integration::feedback::{ProgressFeedback, RefinementStage};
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

