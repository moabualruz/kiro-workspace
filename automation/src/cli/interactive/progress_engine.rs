//! Progress Feedback Engine
//!
//! Handles tracking and displaying workflow progress during execution.

use super::errors::ProgressError;
use super::models::{ProgressState, StepStatus};
use std::time::SystemTime;

/// Trait for tracking and displaying workflow progress
pub trait ProgressFeedbackEngine {
    /// Initialize a new workflow
    fn start_workflow(&mut self, workflow_name: &str, total_steps: usize) -> Result<(), ProgressError>;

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
        output.push_str(&format!(
            "\n[{}/{}] {}% - ",
            completed, total, percentage
        ));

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
    fn start_workflow(&mut self, workflow_name: &str, total_steps: usize) -> Result<(), ProgressError> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_engine_creation() {
        let engine = DefaultProgressEngine::new();
        assert_eq!(engine.get_progress().total_steps, 0);
        assert_eq!(engine.get_progress().completed_steps, 0);
    }

    #[test]
    fn test_start_workflow() {
        let mut engine = DefaultProgressEngine::new();
        let result = engine.start_workflow("test_workflow", 5);

        assert!(result.is_ok());
        assert_eq!(engine.get_progress().workflow_name, "test_workflow");
        assert_eq!(engine.get_progress().total_steps, 5);
        assert_eq!(engine.get_progress().completed_steps, 0);
    }

    #[test]
    fn test_start_step() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        let result = engine.start_step("step1", 1);
        assert!(result.is_ok());
        assert_eq!(engine.get_progress().current_step, Some("step1".to_string()));
        assert_eq!(engine.get_progress().current_step_number, 1);
    }

    #[test]
    fn test_start_step_out_of_range() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        let result = engine.start_step("step", 5);
        assert!(result.is_err());
    }

    #[test]
    fn test_complete_step() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();
        engine.start_step("step1", 1).unwrap();

        let result = engine.complete_step(1);
        assert!(result.is_ok());
        assert_eq!(engine.get_progress().completed_steps, 1);
    }

    #[test]
    fn test_progress_monotonicity() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 5).unwrap();

        for i in 1..=5 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();
            assert_eq!(engine.get_progress().completed_steps, i);
        }

        // Verify progress never decreases
        let final_progress = engine.get_progress().completed_steps;
        engine.start_step("step1", 1).unwrap();
        assert_eq!(engine.get_progress().completed_steps, final_progress);
    }

    #[test]
    fn test_update_step_status() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 1).unwrap();
        engine.start_step("step1", 1).unwrap();

        let result = engine.update_step_status(StepStatus::Success);
        assert!(result.is_ok());
        assert_eq!(
            engine.get_progress().current_step_status,
            Some(StepStatus::Success)
        );
    }

    #[test]
    fn test_complete_workflow() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        for i in 1..=3 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();
        }

        let result = engine.complete_workflow();
        assert!(result.is_ok());
        assert!(engine.get_progress().is_complete());
        assert_eq!(engine.get_progress().current_step, None);
    }

    #[test]
    fn test_format_progress() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 5).unwrap();
        engine.start_step("step1", 1).unwrap();
        engine.complete_step(1).unwrap();

        let formatted = engine.format_progress();
        assert!(formatted.contains("[1/5]"));
        assert!(formatted.contains("step1"));
    }

    // **Feature: interactive-workflows, Property 4: Progress Monotonicity**
    // **Validates: Requirements F6-2-3.1, F6-2-3.2**
    // For any workflow execution, the number of completed steps never decreases and only increases as steps complete.
    #[test]
    fn prop_progress_monotonicity_single_workflow() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 5).unwrap();

        // Track completed steps over time
        let mut previous_completed = 0;
        for i in 1..=5 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();
            
            let current_completed = engine.get_progress().completed_steps;
            assert!(
                current_completed >= previous_completed,
                "Progress should be monotonic: {} >= {}",
                current_completed,
                previous_completed
            );
            assert_eq!(
                current_completed, i,
                "Completed steps should equal current step number"
            );
            previous_completed = current_completed;
        }
    }

    // **Feature: interactive-workflows, Property 4: Progress Monotonicity**
    // **Validates: Requirements F6-2-3.1, F6-2-3.2**
    #[test]
    fn prop_progress_monotonicity_never_decreases() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 10).unwrap();

        // Complete steps in order
        for i in 1..=10 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();
        }

        let final_progress = engine.get_progress().completed_steps;

        // Try to start a previous step - progress should not decrease
        let _ = engine.start_step("step1", 1);
        assert_eq!(
            engine.get_progress().completed_steps, final_progress,
            "Progress should not decrease when revisiting earlier steps"
        );
    }

    // **Feature: interactive-workflows, Property 4: Progress Monotonicity**
    // **Validates: Requirements F6-2-3.1, F6-2-3.2**
    #[test]
    fn prop_progress_monotonicity_percentage_increases() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 4).unwrap();

        let mut previous_percentage = 0;
        for i in 1..=4 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();
            
            let current_percentage = engine.get_progress().progress_percentage();
            assert!(
                current_percentage >= previous_percentage,
                "Progress percentage should be monotonic: {} >= {}",
                current_percentage,
                previous_percentage
            );
            previous_percentage = current_percentage;
        }

        // Final percentage should be 100
        assert_eq!(
            engine.get_progress().progress_percentage(),
            100,
            "Final progress should be 100%"
        );
    }

    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    // For any workflow step, the displayed status (success/failure) matches the actual execution result.
    #[test]
    fn prop_step_status_accuracy_success() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        for i in 1..=3 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.update_step_status(StepStatus::Success).unwrap();
            
            let status = engine.get_progress().current_step_status.clone();
            assert_eq!(
                status,
                Some(StepStatus::Success),
                "Step status should be Success after update"
            );
            
            engine.complete_step(i).unwrap();
        }
    }

    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    #[test]
    fn prop_step_status_accuracy_failure() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        engine.start_step("step1", 1).unwrap();
        let error_msg = "Connection timeout".to_string();
        engine.update_step_status(StepStatus::Failure(error_msg.clone())).unwrap();
        
        let status = engine.get_progress().current_step_status.clone();
        match status {
            Some(StepStatus::Failure(msg)) => {
                assert_eq!(msg, error_msg, "Failure message should match");
            }
            _ => panic!("Expected Failure status"),
        }
    }

    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    #[test]
    fn prop_step_status_accuracy_warning() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 2).unwrap();

        engine.start_step("step1", 1).unwrap();
        let warning_msg = "Deprecated API used".to_string();
        engine.update_step_status(StepStatus::Warning(warning_msg.clone())).unwrap();
        
        let status = engine.get_progress().current_step_status.clone();
        match status {
            Some(StepStatus::Warning(msg)) => {
                assert_eq!(msg, warning_msg, "Warning message should match");
            }
            _ => panic!("Expected Warning status"),
        }
    }

    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    #[test]
    fn prop_step_status_accuracy_running() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 1).unwrap();

        engine.start_step("step1", 1).unwrap();
        
        let status = engine.get_progress().current_step_status.clone();
        assert_eq!(
            status,
            Some(StepStatus::Running),
            "Step status should be Running after start_step"
        );
    }

    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    #[test]
    fn prop_step_status_accuracy_consistency() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 2).unwrap();

        // Set status multiple times and verify it's consistent
        engine.start_step("step1", 1).unwrap();
        engine.update_step_status(StepStatus::Success).unwrap();
        
        let status1 = engine.get_progress().current_step_status.clone();
        let status2 = engine.get_progress().current_step_status.clone();
        
        assert_eq!(
            status1, status2,
            "Step status should be consistent across multiple reads"
        );
    }
}
