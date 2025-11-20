//! Integration tests for the Interactive Workflow Orchestrator
//!
//! Tests complete workflows with various scenarios including valid inputs,
//! validation failures, step failures, and error handling.

#[cfg(test)]
mod integration_tests {
    use crate::cli::interactive::{
        DefaultPromptEngine, DefaultValidationEngine, ErrorHandler, ErrorHandlingConfig,
        InputPrompt, InputPromptEngine, InputType, InteractiveWorkflowDefinition,
        InteractiveWorkflowOrchestrator, RecoveryStrategy, ValidationRules, WorkflowStep,
    };
    use std::collections::HashMap;
    use std::time::Duration;

    /// Mock prompt engine for testing
    struct MockPromptEngine {
        inputs: Vec<String>,
        input_index: std::sync::Mutex<usize>,
    }

    impl MockPromptEngine {
        fn new(inputs: Vec<String>) -> Self {
            MockPromptEngine {
                inputs,
                input_index: std::sync::Mutex::new(0),
            }
        }
    }

    impl InputPromptEngine for MockPromptEngine {
        fn prompt_for_input(
            &self,
            _prompt: &InputPrompt,
        ) -> Result<String, crate::cli::interactive::PromptError> {
            let mut index = self.input_index.lock().unwrap();
            if *index < self.inputs.len() {
                let input = self.inputs[*index].clone();
                *index += 1;
                Ok(input)
            } else {
                Err(crate::cli::interactive::PromptError::InputReadFailed(
                    "No more inputs".to_string(),
                ))
            }
        }

        fn display_prompt(
            &self,
            _prompt: &InputPrompt,
        ) -> Result<(), crate::cli::interactive::PromptError> {
            Ok(())
        }

        fn read_input(&self) -> Result<String, crate::cli::interactive::PromptError> {
            let mut index = self.input_index.lock().unwrap();
            if *index < self.inputs.len() {
                let input = self.inputs[*index].clone();
                *index += 1;
                Ok(input)
            } else {
                Err(crate::cli::interactive::PromptError::InputReadFailed(
                    "No more inputs".to_string(),
                ))
            }
        }
    }

    #[test]
    fn test_orchestrator_complete_workflow_with_valid_inputs() {
        // Create a simple workflow
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_input_prompt(InputPrompt::new(
            "username".to_string(),
            "Enter username".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        ))
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        });

        // Create orchestrator with mock engines
        let prompt_engine = Box::new(MockPromptEngine::new(vec!["testuser".to_string()]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute the workflow
        let result = orchestrator.run(|step, inputs| {
            // Simulate step execution
            assert!(inputs.contains_key("username"));
            Ok(format!("Executed {}", step.name))
        });

        assert!(result.is_ok());
        let summary = result.unwrap();
        assert_eq!(summary.total_steps, 2);
        assert_eq!(summary.successful_steps, 2);
        assert_eq!(summary.failed_steps, 0);
    }

    #[test]
    fn test_orchestrator_workflow_with_validation_failure() {
        // Create a workflow with validation constraints
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_input_prompt(
            InputPrompt::new(
                "age".to_string(),
                "Enter age".to_string(),
                "number".to_string(),
                ValidationRules::new(InputType::Number),
            )
            .optional(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        // Create orchestrator with mock engines that provide invalid input
        let prompt_engine = Box::new(MockPromptEngine::new(vec!["not_a_number".to_string()]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Try to collect inputs - should fail validation
        let result = orchestrator.collect_inputs();
        assert!(result.is_err());
    }

    #[test]
    fn test_orchestrator_workflow_with_step_failure() {
        // Create a simple workflow
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow with step failure
        let result = orchestrator.run(|step, _inputs| {
            if step.name == "step2" {
                Err("Step 2 failed".to_string())
            } else {
                Ok(format!("Executed {}", step.name))
            }
        });

        assert!(result.is_ok());
        let summary = result.unwrap();
        assert_eq!(summary.total_steps, 2);
        assert_eq!(summary.successful_steps, 1);
        assert_eq!(summary.failed_steps, 1);
    }

    #[test]
    fn test_orchestrator_workflow_with_optional_inputs() {
        // Create a workflow with optional inputs
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_input_prompt(
            InputPrompt::new(
                "name".to_string(),
                "Enter name".to_string(),
                "text".to_string(),
                ValidationRules::new(InputType::Text),
            )
            .optional()
            .with_default("DefaultName".to_string()),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        // Create orchestrator with empty input (should use default)
        let prompt_engine = Box::new(MockPromptEngine::new(vec!["".to_string()]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Collect inputs
        let result = orchestrator.collect_inputs();
        assert!(result.is_ok());

        // Verify default value was used
        let inputs = orchestrator.user_inputs();
        assert_eq!(inputs.get("name"), Some(&"DefaultName".to_string()));
    }

    #[test]
    fn test_orchestrator_workflow_with_multiple_steps() {
        // Create a workflow with multiple steps
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step3".to_string(),
            description: "Third step".to_string(),
            action: "action3".to_string(),
            timeout: None,
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow
        let result = orchestrator.run(|step, _inputs| {
            Ok(format!("Executed {}", step.name))
        });

        assert!(result.is_ok());
        let summary = result.unwrap();
        assert_eq!(summary.total_steps, 3);
        assert_eq!(summary.successful_steps, 3);
        assert_eq!(summary.failed_steps, 0);
    }

    #[test]
    fn test_orchestrator_workflow_with_step_timeout() {
        // Create a workflow with timeout
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: Some(Duration::from_secs(5)),
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow
        let result = orchestrator.run(|step, _inputs| {
            Ok(format!("Executed {}", step.name))
        });

        assert!(result.is_ok());
        let summary = result.unwrap();
        assert_eq!(summary.total_steps, 1);
        assert_eq!(summary.successful_steps, 1);
    }

    #[test]
    fn test_orchestrator_error_handler_integration() {
        // Create error handler with custom config
        let config = ErrorHandlingConfig::new()
            .with_max_retries(5)
            .with_validation_error_strategy(RecoveryStrategy::Abort);

        let handler = ErrorHandler::with_config(config);

        // Test error handling
        let error = crate::cli::interactive::ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let strategy = handler.handle_validation_error(&error);
        assert_eq!(strategy, RecoveryStrategy::Abort);
    }

    #[test]
    fn test_orchestrator_progress_tracking() {
        // Create a workflow
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow
        let _ = orchestrator.run(|step, _inputs| {
            Ok(format!("Executed {}", step.name))
        });

        // Check progress
        let progress = orchestrator.progress();
        assert_eq!(progress.total_steps, 2);
        assert_eq!(progress.completed_steps, 2);
    }

    #[test]
    fn test_orchestrator_user_inputs_collection() {
        // Create a workflow with multiple inputs
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_input_prompt(InputPrompt::new(
            "username".to_string(),
            "Enter username".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        ))
        .add_input_prompt(InputPrompt::new(
            "email".to_string(),
            "Enter email".to_string(),
            "email".to_string(),
            ValidationRules::new(InputType::Email),
        ))
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        // Create orchestrator with mock inputs
        let prompt_engine = Box::new(MockPromptEngine::new(vec![
            "testuser".to_string(),
            "test@example.com".to_string(),
        ]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Collect inputs
        let result = orchestrator.collect_inputs();
        assert!(result.is_ok());

        // Verify inputs were collected
        let inputs = orchestrator.user_inputs();
        assert_eq!(inputs.get("username"), Some(&"testuser".to_string()));
        assert_eq!(inputs.get("email"), Some(&"test@example.com".to_string()));
    }

    #[test]
    fn test_orchestrator_workflow_summary_generation() {
        // Create a workflow
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow
        let result = orchestrator.run(|step, _inputs| {
            Ok(format!("Executed {}", step.name))
        });

        assert!(result.is_ok());
        let summary = result.unwrap();

        // Verify summary
        assert_eq!(summary.workflow_name, "Test Workflow");
        assert_eq!(summary.total_steps, 2);
        assert_eq!(summary.successful_steps, 2);
        assert_eq!(summary.failed_steps, 0);
        assert_eq!(summary.step_results.len(), 2);
    }

    #[test]
    fn test_orchestrator_partial_failure_workflow() {
        // Create a workflow
        let definition = InteractiveWorkflowDefinition::new(
            "test_workflow".to_string(),
            "Test Workflow".to_string(),
            "A test workflow".to_string(),
        )
        .add_step(WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        })
        .add_step(WorkflowStep {
            name: "step3".to_string(),
            description: "Third step".to_string(),
            action: "action3".to_string(),
            timeout: None,
        });

        // Create orchestrator
        let prompt_engine = Box::new(MockPromptEngine::new(vec![]));
        let validation_engine = Box::new(DefaultValidationEngine::new());

        let mut orchestrator =
            InteractiveWorkflowOrchestrator::with_engines(definition, prompt_engine, validation_engine)
                .expect("Failed to create orchestrator");

        // Execute workflow with one failure
        let result = orchestrator.run(|step, _inputs| {
            if step.name == "step2" {
                Err("Step 2 failed".to_string())
            } else {
                Ok(format!("Executed {}", step.name))
            }
        });

        assert!(result.is_ok());
        let summary = result.unwrap();
        assert_eq!(summary.total_steps, 3);
        assert_eq!(summary.successful_steps, 2);
        assert_eq!(summary.failed_steps, 1);
    }
}

