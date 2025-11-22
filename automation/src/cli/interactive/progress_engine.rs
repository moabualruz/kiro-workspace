//! Progress Feedback Engine
//!
//! Handles tracking and displaying workflow progress during execution.

use super::errors::ProgressError;
use super::models::{ProgressState, StepStatus};
use std::time::SystemTime;

/// Trait for tracking and displaying workflow progress
pub trait ProgressFeedbackEngine {
    /// Initialize a new workflow
    fn start_workflow(
        &mut self,
        workflow_name: &str,
        total_steps: usize,
    ) -> Result<(), ProgressError>;

    /// Start a new step in the workflow
    fn start_step(&mut self, step_name: &str, step_number: usize) -> Result<(), ProgressError>;

    /// Update the status of the current step
    fn update_step_status(&mut self, status: StepStatus) -> Result<(), ProgressError>;

    /// Mark a step as complete
    fn complete_step(&mut self, step_number: usize) -> Result<(), ProgressError>;

    /// Mark the entire workflow as complete
    fn complete_workflow(&mut self) -> Result<(), ProgressError>;

    /// Get the current progress state
    fn get_progress(&self) -> &ProgressState;

    /// Get a mutable reference to the progress state
    fn get_progress_mut(&mut self) -> &mut ProgressState;
}

/// Default implementation of ProgressFeedbackEngine
pub struct DefaultProgressEngine {
    progress: ProgressState,
}

impl DefaultProgressEngine {
    /// Create a new default progress engine
    pub fn new() -> Self {
        DefaultProgressEngine {
            progress: ProgressState::new("".to_string(), 0),
        }
    }

    /// Format progress for display
    fn format_progress(&self) -> String {
        let percentage = self.progress.progress_percentage();
        let completed = self.progress.completed_steps;
        let total = self.progress.total_steps;

        let mut output = String::new();
        output.push_str(&format!("\n[{}/{}] {}% - ", completed, total, percentage));

        if let Some(ref step) = self.progress.current_step {
            output.push_str(&format!("{}", step));
        }

        if let Some(ref status) = self.progress.current_step_status {
            output.push_str(&format!(" [{}]", status.name()));
        }

        output.push('\n');
        output
    }

    /// Display progress to the user
    fn display_progress(&self) -> Result<(), ProgressError> {
        let formatted = self.format_progress();
        print!("{}", formatted);

        // Flush stdout to ensure progress is displayed immediately
        use std::io::Write;
        std::io::stdout()
            .flush()
            .map_err(|e| ProgressError::RenderFailed(e.to_string()))?;

        Ok(())
    }
}

impl Default for DefaultProgressEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgressFeedbackEngine for DefaultProgressEngine {
    fn start_workflow(
        &mut self,
        workflow_name: &str,
        total_steps: usize,
    ) -> Result<(), ProgressError> {
        self.progress = ProgressState::new(workflow_name.to_string(), total_steps);
        self.progress.start_time = Some(SystemTime::now());

        println!("\n=== Starting workflow: {} ===", workflow_name);
        println!("Total steps: {}", total_steps);

        Ok(())
    }

    fn start_step(&mut self, step_name: &str, step_number: usize) -> Result<(), ProgressError> {
        // Validate step number
        if step_number > self.progress.total_steps || step_number == 0 {
            return Err(ProgressError::StepOutOfRange {
                total_steps: self.progress.total_steps,
                attempted_step: step_number,
            });
        }

        self.progress.current_step = Some(step_name.to_string());
        self.progress.current_step_number = step_number;
        self.progress.current_step_status = Some(StepStatus::Running);

        self.display_progress()?;

        Ok(())
    }

    fn update_step_status(&mut self, status: StepStatus) -> Result<(), ProgressError> {
        self.progress.current_step_status = Some(status);
        self.display_progress()?;

        Ok(())
    }

    fn complete_step(&mut self, step_number: usize) -> Result<(), ProgressError> {
        // Validate step number
        if step_number > self.progress.total_steps || step_number == 0 {
            return Err(ProgressError::StepOutOfRange {
                total_steps: self.progress.total_steps,
                attempted_step: step_number,
            });
        }

        // Only increment completed steps if this step hasn't been completed yet
        if step_number > self.progress.completed_steps {
            self.progress.completed_steps = step_number;
        }

        self.display_progress()?;

        Ok(())
    }

    fn complete_workflow(&mut self) -> Result<(), ProgressError> {
        self.progress.completed_steps = self.progress.total_steps;
        self.progress.current_step = None;
        self.progress.current_step_status = None;

        println!("\n=== Workflow completed ===");

        Ok(())
    }

    fn get_progress(&self) -> &ProgressState {
        &self.progress
    }

    fn get_progress_mut(&mut self) -> &mut ProgressState {
        &mut self.progress
    }
}
