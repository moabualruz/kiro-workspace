//! Progress Feedback trait and types
//!
//! The ProgressFeedback trait defines the interface for providing real-time progress
//! updates during LLM processing.

use crate::infrastructure::llm_integration::executor::RefinementResult;

/// Stage of the refinement process
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefinementStage {
    /// Initializing the refinement process
    Initializing,
    /// Preparing the refinement context
    PreparingContext,
    /// Sending code to the LLM
    SendingToLLM,
    /// LLM is processing the code
    ProcessingByLLM,
    /// Validating the LLM output
    ValidatingOutput,
    /// Refinement is complete
    Complete,
}

/// Trait for providing progress feedback during refinement
///
/// Implementations of this trait provide real-time feedback to the user about
/// the progress of LLM refinement operations. This can be implemented for CLI output,
/// logging, callbacks, or other feedback mechanisms.
pub trait ProgressFeedback: Send + Sync {
    /// Report a progress update
    ///
    /// This method is called to report progress at various stages of refinement.
    ///
    /// # Arguments
    ///
    /// * `stage` - The current stage of refinement
    /// * `message` - A message describing the current progress
    fn report_progress(&self, stage: RefinementStage, message: &str);

    /// Report completion of refinement
    ///
    /// This method is called when refinement is complete.
    ///
    /// # Arguments
    ///
    /// * `result` - The result of the refinement operation
    fn report_completion(&self, result: &RefinementResult);

    /// Report an error during refinement
    ///
    /// This method is called when an error occurs during refinement.
    ///
    /// # Arguments
    ///
    /// * `error` - A description of the error
    fn report_error(&self, error: &str);
}

