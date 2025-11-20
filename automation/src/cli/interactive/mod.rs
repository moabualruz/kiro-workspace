//! Interactive Workflows Module
//!
//! Provides a comprehensive interactive command-line interface for guiding developers
//! through complex automation workflows with prompts, validation, progress feedback,
//! and workflow summaries.
//!
//! This module implements the Interactive Workflows feature (M6-2) with:
//! - Input Prompt Engine: Display prompts and collect user input
//! - Input Validation Engine: Validate input against constraints
//! - Progress Feedback Engine: Track and display workflow progress
//! - Workflow Summary Engine: Generate and display workflow summaries

pub mod command_wrapper;
pub mod error_handler;
pub mod errors;
pub mod help_integration;
pub mod loader;
pub mod models;
pub mod orchestrator;
pub mod progress_engine;
pub mod prompt_engine;
pub mod summary_engine;
pub mod validation_engine;
pub mod workflow_registry;

#[cfg(test)]
mod cli_integration_tests;
#[cfg(test)]
mod orchestrator_tests;
#[cfg(test)]
mod property_based_tests;

pub use command_wrapper::{InteractiveCommand, InteractiveCommandWrapper};
pub use help_integration::InteractiveHelpFormatter;
pub use workflow_registry::WorkflowRegistry;
pub use error_handler::{ErrorHandler, ErrorHandlingConfig, RecoveryStrategy};
pub use errors::{ProgressError, PromptError, SummaryError, ValidationError};
pub use loader::{LoaderError, WorkflowDefinitionLoader};
pub use models::{
    Constraints, InputPrompt, InputType, ProgressState, StepResult, StepStatus, ValidationRules,
    WorkflowStatus, WorkflowSummary,
};
pub use orchestrator::{
    InteractiveWorkflowDefinition, InteractiveWorkflowOrchestrator, WorkflowStep,
};
pub use progress_engine::{DefaultProgressEngine, ProgressFeedbackEngine};
pub use prompt_engine::{DefaultPromptEngine, InputPromptEngine, InputReader, PromptRenderer};
pub use summary_engine::{
    DefaultSummaryEngine, RecommendationGenerator, SummaryCollector, SummaryFormatter,
    WorkflowSummaryEngine,
};
pub use validation_engine::{DefaultValidationEngine, InputValidationEngine};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        // Verify all public types are exported
        let _: InputType = InputType::Text;
        let _: StepStatus = StepStatus::Success;
        let _: WorkflowStatus = WorkflowStatus::Success;
    }
}
