//! Data models for interactive workflows
//!
//! Defines all data structures used throughout the interactive workflows system,
//! including input prompts, validation rules, progress state, and workflow summaries.

use std::time::{Duration, SystemTime};

/// Represents different types of user input
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputType {
    /// Plain text input
    Text,
    /// Numeric input
    Number,
    /// File or directory path
    Path,
    /// Choice from predefined options
    Choice(Vec<String>),
    /// Email address
    Email,
    /// URL
    Url,
}

impl InputType {
    /// Get a human-readable name for this input type
    pub fn name(&self) -> &'static str {
        match self {
            InputType::Text => "text",
            InputType::Number => "number",
            InputType::Path => "path",
            InputType::Choice(_) => "choice",
            InputType::Email => "email",
            InputType::Url => "url",
        }
    }
}

/// Constraints for validating input
#[derive(Debug, Clone, Default)]
pub struct Constraints {
    /// Minimum length for text input
    pub min_length: Option<usize>,
    /// Maximum length for text input
    pub max_length: Option<usize>,
    /// Regex pattern that input must match
    pub pattern: Option<String>,
    /// List of allowed values
    pub allowed_values: Option<Vec<String>>,
}

/// Validation rules for input
#[derive(Debug, Clone)]
pub struct ValidationRules {
    /// Type of input expected
    pub input_type: InputType,
    /// Constraints to apply
    pub constraints: Constraints,
    /// Optional format description for display
    pub format_description: Option<String>,
}

impl ValidationRules {
    /// Create new validation rules with just a type
    pub fn new(input_type: InputType) -> Self {
        ValidationRules {
            input_type,
            constraints: Constraints::default(),
            format_description: None,
        }
    }

    /// Add length constraints
    pub fn with_length(mut self, min: Option<usize>, max: Option<usize>) -> Self {
        self.constraints.min_length = min;
        self.constraints.max_length = max;
        self
    }

    /// Add pattern constraint
    pub fn with_pattern(mut self, pattern: String) -> Self {
        self.constraints.pattern = Some(pattern);
        self
    }

    /// Add allowed values constraint
    pub fn with_allowed_values(mut self, values: Vec<String>) -> Self {
        self.constraints.allowed_values = Some(values);
        self
    }

    /// Add format description
    pub fn with_format_description(mut self, description: String) -> Self {
        self.format_description = Some(description);
        self
    }
}

/// Represents a prompt for user input
#[derive(Debug, Clone)]
pub struct InputPrompt {
    /// Name of the field being prompted for
    pub field_name: String,
    /// Description of what the field is for
    pub description: String,
    /// Expected format or type
    pub format: String,
    /// Whether this field is optional
    pub is_optional: bool,
    /// Default value if not provided
    pub default_value: Option<String>,
    /// Validation rules for this input
    pub validation_rules: ValidationRules,
    /// Optional help text
    pub help_text: Option<String>,
}

impl InputPrompt {
    /// Create a new input prompt
    pub fn new(
        field_name: String,
        description: String,
        format: String,
        validation_rules: ValidationRules,
    ) -> Self {
        InputPrompt {
            field_name,
            description,
            format,
            is_optional: false,
            default_value: None,
            validation_rules,
            help_text: None,
        }
    }

    /// Mark this prompt as optional
    pub fn optional(mut self) -> Self {
        self.is_optional = true;
        self
    }

    /// Set a default value
    pub fn with_default(mut self, default: String) -> Self {
        self.default_value = Some(default);
        self
    }

    /// Set help text
    pub fn with_help(mut self, help: String) -> Self {
        self.help_text = Some(help);
        self
    }
}

/// Status of a workflow step
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepStatus {
    /// Step is currently running
    Running,
    /// Step completed successfully
    Success,
    /// Step failed with error message
    Failure(String),
    /// Step completed with warning
    Warning(String),
    /// Step was skipped
    Skipped,
}

impl StepStatus {
    /// Check if this status represents a successful completion
    pub fn is_success(&self) -> bool {
        matches!(self, StepStatus::Success)
    }

    /// Check if this status represents a failure
    pub fn is_failure(&self) -> bool {
        matches!(self, StepStatus::Failure(_))
    }

    /// Get a human-readable name for this status
    pub fn name(&self) -> &'static str {
        match self {
            StepStatus::Running => "running",
            StepStatus::Success => "success",
            StepStatus::Failure(_) => "failure",
            StepStatus::Warning(_) => "warning",
            StepStatus::Skipped => "skipped",
        }
    }
}

/// Tracks the progress of a workflow
#[derive(Debug, Clone)]
pub struct ProgressState {
    /// Name of the workflow
    pub workflow_name: String,
    /// Total number of steps in the workflow
    pub total_steps: usize,
    /// Number of completed steps
    pub completed_steps: usize,
    /// Name of the current step
    pub current_step: Option<String>,
    /// Number of the current step (1-indexed)
    pub current_step_number: usize,
    /// Status of the current step
    pub current_step_status: Option<StepStatus>,
    /// Time when the workflow started
    pub start_time: Option<SystemTime>,
}

impl ProgressState {
    /// Create a new progress state
    pub fn new(workflow_name: String, total_steps: usize) -> Self {
        ProgressState {
            workflow_name,
            total_steps,
            completed_steps: 0,
            current_step: None,
            current_step_number: 0,
            current_step_status: None,
            start_time: None,
        }
    }

    /// Get the progress percentage (0-100)
    pub fn progress_percentage(&self) -> u32 {
        if self.total_steps == 0 {
            0
        } else {
            ((self.completed_steps as f64 / self.total_steps as f64) * 100.0) as u32
        }
    }

    /// Check if the workflow is complete
    pub fn is_complete(&self) -> bool {
        self.completed_steps >= self.total_steps
    }
}

/// Result of a single workflow step
#[derive(Debug, Clone)]
pub struct StepResult {
    /// Name of the step
    pub step_name: String,
    /// Status of the step
    pub status: StepStatus,
    /// Duration of the step execution
    pub duration: Duration,
    /// Optional details about the step result
    pub details: Option<String>,
}

impl StepResult {
    /// Create a new step result
    pub fn new(step_name: String, status: StepStatus, duration: Duration) -> Self {
        StepResult {
            step_name,
            status,
            duration,
            details: None,
        }
    }

    /// Add details to the step result
    pub fn with_details(mut self, details: String) -> Self {
        self.details = Some(details);
        self
    }
}

/// Overall status of a workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowStatus {
    /// All steps completed successfully
    Success,
    /// Some steps failed
    PartialSuccess,
    /// Workflow failed
    Failure,
    /// Workflow was cancelled
    Cancelled,
}

impl WorkflowStatus {
    /// Get a human-readable name for this status
    pub fn name(&self) -> &'static str {
        match self {
            WorkflowStatus::Success => "success",
            WorkflowStatus::PartialSuccess => "partial_success",
            WorkflowStatus::Failure => "failure",
            WorkflowStatus::Cancelled => "cancelled",
        }
    }
}

/// Summary of a completed workflow
#[derive(Debug, Clone)]
pub struct WorkflowSummary {
    /// Name of the workflow
    pub workflow_name: String,
    /// Time when the workflow started
    pub start_time: SystemTime,
    /// Time when the workflow ended
    pub end_time: SystemTime,
    /// Total number of steps
    pub total_steps: usize,
    /// Number of successful steps
    pub successful_steps: usize,
    /// Number of failed steps
    pub failed_steps: usize,
    /// Number of skipped steps
    pub skipped_steps: usize,
    /// Results of each step
    pub step_results: Vec<StepResult>,
    /// Overall workflow status
    pub overall_status: WorkflowStatus,
    /// Optional recommendations for next steps
    pub recommendations: Vec<String>,
}

impl WorkflowSummary {
    /// Create a new workflow summary
    pub fn new(
        workflow_name: String,
        start_time: SystemTime,
        end_time: SystemTime,
        total_steps: usize,
    ) -> Self {
        WorkflowSummary {
            workflow_name,
            start_time,
            end_time,
            total_steps,
            successful_steps: 0,
            failed_steps: 0,
            skipped_steps: 0,
            step_results: Vec::new(),
            overall_status: WorkflowStatus::Success,
            recommendations: Vec::new(),
        }
    }

    /// Get the total duration of the workflow
    pub fn duration(&self) -> Duration {
        self.end_time
            .duration_since(self.start_time)
            .unwrap_or(Duration::ZERO)
    }

    /// Add a step result to the summary
    pub fn add_step_result(&mut self, result: StepResult) {
        match result.status {
            StepStatus::Success => self.successful_steps += 1,
            StepStatus::Failure(_) => self.failed_steps += 1,
            StepStatus::Skipped => self.skipped_steps += 1,
            _ => {}
        }
        self.step_results.push(result);
    }

    /// Update the overall status based on results
    pub fn update_overall_status(&mut self) {
        if self.failed_steps > 0 {
            if self.successful_steps > 0 {
                self.overall_status = WorkflowStatus::PartialSuccess;
            } else {
                self.overall_status = WorkflowStatus::Failure;
            }
        } else {
            self.overall_status = WorkflowStatus::Success;
        }
    }

    /// Add a recommendation
    pub fn add_recommendation(&mut self, recommendation: String) {
        self.recommendations.push(recommendation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_type_name() {
        assert_eq!(InputType::Text.name(), "text");
        assert_eq!(InputType::Number.name(), "number");
        assert_eq!(InputType::Email.name(), "email");
    }

    #[test]
    fn test_validation_rules_builder() {
        let rules = ValidationRules::new(InputType::Text)
            .with_length(Some(3), Some(50))
            .with_format_description("A short text".to_string());

        assert_eq!(rules.input_type, InputType::Text);
        assert_eq!(rules.constraints.min_length, Some(3));
        assert_eq!(rules.constraints.max_length, Some(50));
        assert_eq!(
            rules.format_description,
            Some("A short text".to_string())
        );
    }

    #[test]
    fn test_input_prompt_builder() {
        let prompt = InputPrompt::new(
            "name".to_string(),
            "Enter your name".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        )
        .optional()
        .with_default("John".to_string());

        assert!(prompt.is_optional);
        assert_eq!(prompt.default_value, Some("John".to_string()));
    }

    #[test]
    fn test_step_status_checks() {
        assert!(StepStatus::Success.is_success());
        assert!(!StepStatus::Success.is_failure());
        assert!(StepStatus::Failure("error".to_string()).is_failure());
        assert!(!StepStatus::Failure("error".to_string()).is_success());
    }

    #[test]
    fn test_progress_state_percentage() {
        let mut progress = ProgressState::new("test".to_string(), 10);
        assert_eq!(progress.progress_percentage(), 0);

        progress.completed_steps = 5;
        assert_eq!(progress.progress_percentage(), 50);

        progress.completed_steps = 10;
        assert_eq!(progress.progress_percentage(), 100);
    }

    #[test]
    fn test_workflow_summary_status_update() {
        let mut summary = WorkflowSummary::new(
            "test".to_string(),
            SystemTime::now(),
            SystemTime::now(),
            3,
        );

        summary.add_step_result(StepResult::new(
            "step1".to_string(),
            StepStatus::Success,
            Duration::from_secs(1),
        ));
        summary.add_step_result(StepResult::new(
            "step2".to_string(),
            StepStatus::Failure("error".to_string()),
            Duration::from_secs(1),
        ));

        summary.update_overall_status();
        assert_eq!(summary.overall_status, WorkflowStatus::PartialSuccess);
        assert_eq!(summary.successful_steps, 1);
        assert_eq!(summary.failed_steps, 1);
    }
}
