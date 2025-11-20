//! Interactive Workflow Orchestrator
//!
//! Orchestrates the complete interactive workflow by integrating all engines
//! (prompt, validation, progress, and summary) into a cohesive system.

use super::errors::SummaryError;
use super::models::{
    InputPrompt, ProgressState, StepResult, StepStatus, WorkflowSummary,
};
use super::progress_engine::{DefaultProgressEngine, ProgressFeedbackEngine};
use super::prompt_engine::{DefaultPromptEngine, InputPromptEngine};
use super::summary_engine::{DefaultSummaryEngine, WorkflowSummaryEngine};
use super::validation_engine::{DefaultValidationEngine, InputValidationEngine};
use std::time::{Duration, SystemTime};

/// Represents a step in an interactive workflow
#[derive(Debug, Clone)]
pub struct WorkflowStep {
    /// Name of the step
    pub name: String,
    /// Description of what the step does
    pub description: String,
    /// Function to execute for this step
    pub action: String,
    /// Optional timeout for the step
    pub timeout: Option<Duration>,
}

/// Represents a complete interactive workflow definition
#[derive(Debug, Clone)]
pub struct InteractiveWorkflowDefinition {
    /// Unique identifier for the workflow
    pub id: String,
    /// Name of the workflow
    pub name: String,
    /// Description of the workflow
    pub description: String,
    /// Input prompts to collect from the user
    pub input_prompts: Vec<InputPrompt>,
    /// Steps to execute in the workflow
    pub steps: Vec<WorkflowStep>,
}

impl InteractiveWorkflowDefinition {
    /// Create a new workflow definition
    pub fn new(id: String, name: String, description: String) -> Self {
        InteractiveWorkflowDefinition {
            id,
            name,
            description,
            input_prompts: Vec::new(),
            steps: Vec::new(),
        }
    }

    /// Add an input prompt to the workflow
    pub fn add_input_prompt(mut self, prompt: InputPrompt) -> Self {
        self.input_prompts.push(prompt);
        self
    }

    /// Add a step to the workflow
    pub fn add_step(mut self, step: WorkflowStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Validate the workflow definition
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Workflow ID cannot be empty".to_string());
        }

        if self.name.is_empty() {
            return Err("Workflow name cannot be empty".to_string());
        }

        if self.steps.is_empty() {
            return Err("Workflow must have at least one step".to_string());
        }

        Ok(())
    }
}

/// Orchestrates the execution of an interactive workflow
pub struct InteractiveWorkflowOrchestrator {
    /// The workflow definition
    definition: InteractiveWorkflowDefinition,
    /// Input prompt engine
    prompt_engine: Box<dyn InputPromptEngine>,
    /// Input validation engine
    validation_engine: Box<dyn InputValidationEngine>,
    /// Progress feedback engine
    progress_engine: DefaultProgressEngine,
    /// Summary engine
    summary_engine: DefaultSummaryEngine,
    /// Collected user inputs
    user_inputs: std::collections::HashMap<String, String>,
}

impl InteractiveWorkflowOrchestrator {
    /// Create a new workflow orchestrator
    pub fn new(definition: InteractiveWorkflowDefinition) -> Result<Self, String> {
        definition.validate()?;

        let start_time = SystemTime::now();
        let summary_engine = DefaultSummaryEngine::new(definition.name.clone(), start_time);

        Ok(InteractiveWorkflowOrchestrator {
            definition,
            prompt_engine: Box::new(DefaultPromptEngine::new()),
            validation_engine: Box::new(DefaultValidationEngine::new()),
            progress_engine: DefaultProgressEngine::new(),
            summary_engine,
            user_inputs: std::collections::HashMap::new(),
        })
    }

    /// Create a new workflow orchestrator with custom engines
    pub fn with_engines(
        definition: InteractiveWorkflowDefinition,
        prompt_engine: Box<dyn InputPromptEngine>,
        validation_engine: Box<dyn InputValidationEngine>,
    ) -> Result<Self, String> {
        definition.validate()?;

        let start_time = SystemTime::now();
        let summary_engine = DefaultSummaryEngine::new(definition.name.clone(), start_time);

        Ok(InteractiveWorkflowOrchestrator {
            definition,
            prompt_engine,
            validation_engine,
            progress_engine: DefaultProgressEngine::new(),
            summary_engine,
            user_inputs: std::collections::HashMap::new(),
        })
    }

    /// Get the workflow definition
    pub fn definition(&self) -> &InteractiveWorkflowDefinition {
        &self.definition
    }

    /// Get the current progress state
    pub fn progress(&self) -> &ProgressState {
        self.progress_engine.get_progress()
    }

    /// Get collected user inputs
    pub fn user_inputs(&self) -> &std::collections::HashMap<String, String> {
        &self.user_inputs
    }

    /// Get mutable reference to user inputs
    pub fn user_inputs_mut(&mut self) -> &mut std::collections::HashMap<String, String> {
        &mut self.user_inputs
    }

    /// Execute the input collection phase
    pub fn collect_inputs(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== Collecting Inputs ===");
        println!("Workflow: {}", self.definition.name);
        println!("Description: {}\n", self.definition.description);

        let prompts = self.definition.input_prompts.clone();
        for prompt in prompts {
            self.collect_single_input(&prompt)?;
        }

        println!("\n=== Inputs Collected ===\n");
        Ok(())
    }

    /// Collect a single input with validation and re-prompting
    fn collect_single_input(&mut self, prompt: &InputPrompt) -> Result<(), Box<dyn std::error::Error>> {
        let max_attempts = 3;
        let mut attempts = 0;

        loop {
            attempts += 1;

            // Display the prompt
            self.prompt_engine.display_prompt(prompt)?;

            // Read input
            let input = self.prompt_engine.read_input()?;

            // Handle empty input for optional fields
            let input_to_validate = if input.is_empty() {
                if let Some(ref default) = prompt.default_value {
                    default.clone()
                } else if prompt.is_optional {
                    // Skip optional fields with no input and no default
                    self.user_inputs
                        .insert(prompt.field_name.clone(), String::new());
                    return Ok(());
                } else {
                    // Required field with no input
                    println!("Error: This field is required. Please provide a value.\n");
                    if attempts >= max_attempts {
                        return Err(format!(
                            "Failed to collect input for '{}' after {} attempts",
                            prompt.field_name, max_attempts
                        )
                        .into());
                    }
                    continue;
                }
            } else {
                input
            };

            // Validate the input
            match self
                .validation_engine
                .validate_input(&input_to_validate, &prompt.validation_rules)
            {
                Ok(validated_input) => {
                    self.user_inputs
                        .insert(prompt.field_name.clone(), validated_input);
                    return Ok(());
                }
                Err(error) => {
                    let error_message = self.validation_engine.format_error_message(&error);
                    println!("Error: {}\n", error_message);

                    if attempts >= max_attempts {
                        return Err(format!(
                            "Failed to collect valid input for '{}' after {} attempts",
                            prompt.field_name, max_attempts
                        )
                        .into());
                    }
                }
            }
        }
    }

    /// Execute the workflow
    pub fn execute_workflow<F>(&mut self, step_executor: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(&WorkflowStep, &std::collections::HashMap<String, String>) -> Result<String, String>,
    {
        // Initialize progress tracking
        self.progress_engine.start_workflow(
            &self.definition.name,
            self.definition.steps.len(),
        )?;

        // Execute each step
        for (index, step) in self.definition.steps.iter().enumerate() {
            let step_number = index + 1;

            // Start the step
            self.progress_engine
                .start_step(&step.name, step_number)?;

            // Execute the step
            let step_start = SystemTime::now();
            let result = match step_executor(step, &self.user_inputs) {
                Ok(output) => {
                    self.progress_engine
                        .update_step_status(StepStatus::Success)?;
                    Ok(output)
                }
                Err(error) => {
                    self.progress_engine
                        .update_step_status(StepStatus::Failure(error.clone()))?;
                    Err(error)
                }
            };

            let step_duration = step_start.elapsed().unwrap_or(Duration::ZERO);

            // Record the step result
            let step_result = match result {
                Ok(output) => StepResult::new(
                    step.name.clone(),
                    StepStatus::Success,
                    step_duration,
                )
                .with_details(output),
                Err(error) => StepResult::new(
                    step.name.clone(),
                    StepStatus::Failure(error),
                    step_duration,
                ),
            };

            self.summary_engine.record_step_result(step_result)?;

            // Complete the step
            self.progress_engine.complete_step(step_number)?;
        }

        // Complete the workflow
        self.progress_engine.complete_workflow()?;

        Ok(())
    }

    /// Display the workflow summary
    pub fn display_summary(&self) -> Result<(), Box<dyn std::error::Error>> {
        let summary = self.summary_engine.generate_summary()?;
        let formatted = self.summary_engine.format_summary(&summary);
        println!("{}", formatted);

        // Display recommendations
        let recommendations = self.summary_engine.generate_recommendations(&summary);
        if !recommendations.is_empty() {
            println!("=== Recommendations ===");
            for rec in recommendations {
                println!("- {}", rec);
            }
            println!();
        }

        Ok(())
    }

    /// Get the final workflow summary
    pub fn get_summary(&self) -> Result<WorkflowSummary, SummaryError> {
        self.summary_engine.generate_summary()
    }

    /// Run the complete interactive workflow
    pub fn run<F>(&mut self, step_executor: F) -> Result<WorkflowSummary, Box<dyn std::error::Error>>
    where
        F: Fn(&WorkflowStep, &std::collections::HashMap<String, String>) -> Result<String, String>,
    {
        // Phase 1: Collect inputs
        self.collect_inputs()?;

        // Phase 2: Execute workflow
        self.execute_workflow(step_executor)?;

        // Phase 3: Display summary
        self.display_summary()?;

        // Return the summary
        Ok(self.get_summary()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::interactive::models::InputType;

    #[test]
    fn test_workflow_step_creation() {
        let step = WorkflowStep {
            name: "test_step".to_string(),
            description: "A test step".to_string(),
            action: "execute_test".to_string(),
            timeout: Some(Duration::from_secs(30)),
        };

        assert_eq!(step.name, "test_step");
        assert_eq!(step.description, "A test step");
    }

    #[test]
    fn test_workflow_definition_creation() {
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        );

        assert_eq!(definition.id, "test_workflow");
        assert_eq!(definition.name, "Test Workflow");
        assert_eq!(definition.input_prompts.len(), 0);
        assert_eq!(definition.steps.len(), 0);
    }

    #[test]
    fn test_workflow_definition_builder() {
        let step = WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        };

        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(step);

        assert_eq!(definition.steps.len(), 1);
    }

    #[test]
    fn test_workflow_definition_validation_empty_id() {
        let definition = InteractiveWorkflowDefinition {
            id: String::new(),
            name: "Test".to_string(),
            description: "Test".to_string(),
            input_prompts: vec![],
            steps: vec![WorkflowStep {
                name: "step1".to_string(),
                description: "Step 1".to_string(),
                action: "action1".to_string(),
                timeout: None,
            }],
        };

        assert!(definition.validate().is_err());
    }

    #[test]
    fn test_workflow_definition_validation_empty_name() {
        let definition = InteractiveWorkflowDefinition {
            id: "test".to_string(),
            name: String::new(),
            description: "Test".to_string(),
            input_prompts: vec![],
            steps: vec![WorkflowStep {
                name: "step1".to_string(),
                description: "Step 1".to_string(),
                action: "action1".to_string(),
                timeout: None,
            }],
        };

        assert!(definition.validate().is_err());
    }

    #[test]
    fn test_workflow_definition_validation_no_steps() {
        let definition = InteractiveWorkflowDefinition {
            id: "test".to_string(),
            name: "Test".to_string(),
            description: "Test".to_string(),
            input_prompts: vec![],
            steps: vec![],
        };

        assert!(definition.validate().is_err());
    }

    #[test]
    fn test_workflow_definition_validation_valid() {
        let definition = InteractiveWorkflowDefinition {
            id: "test".to_string(),
            name: "Test".to_string(),
            description: "Test".to_string(),
            input_prompts: vec![],
            steps: vec![WorkflowStep {
                name: "step1".to_string(),
                description: "Step 1".to_string(),
                action: "action1".to_string(),
                timeout: None,
            }],
        };

        assert!(definition.validate().is_ok());
    }

    #[test]
    fn test_orchestrator_creation() {
        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "Step 1".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let orchestrator = InteractiveWorkflowOrchestrator::new(definition);
        assert!(orchestrator.is_ok());
    }

    #[test]
    fn test_orchestrator_creation_invalid_definition() {
        let definition = InteractiveWorkflowDefinition {
            id: String::new(),
            name: "Test".to_string(),
            description: "Test".to_string(),
            input_prompts: vec![],
            steps: vec![],
        };

        let orchestrator = InteractiveWorkflowOrchestrator::new(definition);
        assert!(orchestrator.is_err());
    }

    #[test]
    fn test_orchestrator_get_definition() {
        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "Step 1".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let orchestrator = InteractiveWorkflowOrchestrator::new(definition).unwrap();
        assert_eq!(orchestrator.definition().name, "Test");
    }

    #[test]
    fn test_orchestrator_get_progress() {
        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "Step 1".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let orchestrator = InteractiveWorkflowOrchestrator::new(definition).unwrap();
        let progress = orchestrator.progress();
        assert_eq!(progress.total_steps, 0); // Not started yet
    }

    #[test]
    fn test_orchestrator_user_inputs() {
        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "Step 1".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let orchestrator = InteractiveWorkflowOrchestrator::new(definition).unwrap();
        assert_eq!(orchestrator.user_inputs().len(), 0);
    }

    #[test]
    fn test_orchestrator_with_custom_engines() {
        let definition = InteractiveWorkflowDefinition::new(
            "test".to_string(),
            "Test".to_string(),
            "Test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "Step 1".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let prompt_engine = Box::new(DefaultPromptEngine::new());
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine);
        assert!(orchestrator.is_ok());
    }
}

