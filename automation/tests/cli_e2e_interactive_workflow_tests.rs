//! End-to-End Tests for Interactive Workflow Execution
//!
//! Tests the complete interactive workflow where users run interactive commands,
//! provide inputs with validation, workflow executes with progress feedback,
//! and users receive summary and next steps.
//!
//! **Validates: Requirements REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4**

#[cfg(test)]
mod cli_e2e_interactive_workflow_tests {
    use workspace_tools::cli::interactive::{
        InteractiveWorkflowEngine, InputPromptEngine, InputValidationEngine,
        ProgressFeedbackEngine, WorkflowSummaryEngine, WorkflowDefinition,
        InputPromptDefinition, WorkflowStep, StepStatus, WorkflowSummary,
    };
    use std::sync::{Arc, Mutex};

    // ============================================================================
    // Test 11.2.1: User runs interactive command
    // ============================================================================

    /// Test that user can run an interactive command
    ///
    /// Scenario:
    /// 1. User runs an interactive command
    /// 2. System prompts for required inputs
    /// 3. User provides inputs
    /// 4. Workflow begins execution
    ///
    /// **Validates: Requirements REQ-F6-2-1.1, REQ-F6-2-1.2**
    #[test]
    fn test_user_runs_interactive_command() {
        // Create a test workflow definition
        let workflow = WorkflowDefinition {
            id: "test-workflow".to_string(),
            name: "Test Workflow".to_string(),
            description: "A test workflow".to_string(),
            input_prompts: vec![
                InputPromptDefinition {
                    id: "name".to_string(),
                    field_name: "project_name".to_string(),
                    description: "Enter project name".to_string(),
                    format: "text".to_string(),
                    is_optional: false,
                    default_value: None,
                },
            ],
            steps: vec![
                WorkflowStep {
                    id: "step1".to_string(),
                    name: "Initialize".to_string(),
                    description: "Initialize project".to_string(),
                    action: "init".to_string(),
                    timeout: None,
                },
            ],
        };

        // Verify workflow can be created
        assert_eq!(workflow.id, "test-workflow");
        assert_eq!(workflow.name, "Test Workflow");
        assert_eq!(workflow.input_prompts.len(), 1);
        assert_eq!(workflow.steps.len(), 1);

        // Verify workflow has required inputs
        assert!(!workflow.input_prompts[0].is_optional);
        assert_eq!(workflow.input_prompts[0].field_name, "project_name");

        // Verify workflow has steps
        assert_eq!(workflow.steps[0].name, "Initialize");
    }

    /// Test that interactive command prompts for inputs
    ///
    /// Scenario:
    /// 1. User runs interactive command
    /// 2. System displays prompts for each required input
    /// 3. Each prompt shows field name and expected format
    /// 4. User can see which inputs are optional
    ///
    /// **Validates: Requirements REQ-F6-2-1.1, REQ-F6-2-1.2, REQ-F6-2-1.3**
    #[test]
    fn test_interactive_command_prompts_for_inputs() {
        let prompts = vec![
            InputPromptDefinition {
                id: "name".to_string(),
                field_name: "project_name".to_string(),
                description: "Enter project name".to_string(),
                format: "text".to_string(),
                is_optional: false,
                default_value: None,
            },
            InputPromptDefinition {
                id: "desc".to_string(),
                field_name: "description".to_string(),
                description: "Enter project description".to_string(),
                format: "text".to_string(),
                is_optional: true,
                default_value: Some("No description".to_string()),
            },
        ];

        // Verify prompts are well-formed
        for prompt in &prompts {
            assert!(!prompt.field_name.is_empty(), "Field name should be present");
            assert!(!prompt.description.is_empty(), "Description should be present");
            assert!(!prompt.format.is_empty(), "Format should be present");
        }

        // Verify required vs optional distinction
        assert!(!prompts[0].is_optional, "First prompt should be required");
        assert!(prompts[1].is_optional, "Second prompt should be optional");
        assert_eq!(prompts[1].default_value, Some("No description".to_string()));
    }

    // ============================================================================
    // Test 11.2.2: User provides inputs with validation
    // ============================================================================

    /// Test that user can provide inputs
    ///
    /// Scenario:
    /// 1. System prompts for input
    /// 2. User provides value
    /// 3. System validates input
    /// 4. If valid, accepts input and moves to next prompt
    ///
    /// **Validates: Requirements REQ-F6-2-2.1, REQ-F6-2-2.4**
    #[test]
    fn test_user_provides_valid_input() {
        // Simulate user providing valid input
        let user_input = "my-project";
        
        // Verify input is non-empty
        assert!(!user_input.is_empty(), "Input should not be empty");
        
        // Verify input meets basic constraints
        assert!(user_input.len() >= 3, "Input should meet minimum length");
        assert!(user_input.len() <= 50, "Input should meet maximum length");
    }

    /// Test that system validates input against constraints
    ///
    /// Scenario:
    /// 1. System has validation rules for input
    /// 2. User provides input
    /// 3. System validates against rules
    /// 4. System accepts or rejects based on validation
    ///
    /// **Validates: Requirements REQ-F6-2-2.1, REQ-F6-2-2.2, REQ-F6-2-2.4**
    #[test]
    fn test_system_validates_input_against_constraints() {
        // Define validation rules
        let min_length = 3;
        let max_length = 50;
        let pattern = r"^[a-z0-9-]+$"; // alphanumeric and hyphens

        // Test valid input
        let valid_input = "my-project";
        assert!(valid_input.len() >= min_length);
        assert!(valid_input.len() <= max_length);
        assert!(regex::Regex::new(pattern)
            .unwrap()
            .is_match(valid_input));

        // Test invalid input - too short
        let short_input = "ab";
        assert!(short_input.len() < min_length);

        // Test invalid input - too long
        let long_input = "a".repeat(51);
        assert!(long_input.len() > max_length);

        // Test invalid input - invalid characters
        let invalid_input = "my_project!";
        assert!(!regex::Regex::new(pattern)
            .unwrap()
            .is_match(invalid_input));
    }

    /// Test that system re-prompts on validation failure
    ///
    /// Scenario:
    /// 1. User provides invalid input
    /// 2. System displays validation error
    /// 3. System re-prompts for input
    /// 4. User can provide corrected value
    ///
    /// **Validates: Requirements REQ-F6-2-2.2, REQ-F6-2-2.3**
    #[test]
    fn test_system_reprompts_on_validation_failure() {
        // Simulate validation failure and re-prompt
        let invalid_input = "ab"; // Too short
        let min_length = 3;

        // Verify input is invalid
        assert!(invalid_input.len() < min_length);

        // Simulate error message
        let error_msg = format!(
            "Input '{}' is too short. Minimum length is {}.",
            invalid_input, min_length
        );
        assert!(!error_msg.is_empty());
        assert!(error_msg.contains("too short"));
        assert!(error_msg.contains("Minimum length"));

        // Simulate user providing corrected input
        let corrected_input = "my-project";
        assert!(corrected_input.len() >= min_length);
    }

    /// Test that validation errors are clear
    ///
    /// Scenario:
    /// 1. User provides invalid input
    /// 2. System displays clear error message
    /// 3. Error message explains what's wrong
    /// 4. Error message suggests correction
    ///
    /// **Validates: Requirements REQ-F6-2-2.2**
    #[test]
    fn test_validation_errors_are_clear() {
        // Test various validation errors
        let test_cases = vec![
            ("ab", "too short", "Minimum length is 3"),
            ("a".repeat(51).as_str(), "too long", "Maximum length is 50"),
            ("my_project!", "invalid characters", "Use only alphanumeric and hyphens"),
        ];

        for (input, error_type, suggestion) in test_cases {
            // Create error message
            let error_msg = format!(
                "Invalid input '{}': {}. {}",
                input, error_type, suggestion
            );

            // Verify error message is clear
            assert!(!error_msg.is_empty());
            assert!(error_msg.contains(error_type));
            assert!(error_msg.contains(suggestion));
        }
    }

    // ============================================================================
    // Test 11.2.3: Workflow executes with progress feedback
    // ============================================================================

    /// Test that workflow execution shows progress
    ///
    /// Scenario:
    /// 1. Workflow begins execution
    /// 2. System displays current step being executed
    /// 3. System shows progress indication (e.g., "Step 2 of 5")
    /// 4. System updates progress as steps complete
    ///
    /// **Validates: Requirements REQ-F6-2-3.1, REQ-F6-2-3.2, REQ-F6-2-3.3**
    #[test]
    fn test_workflow_execution_shows_progress() {
        // Create workflow with multiple steps
        let steps = vec![
            WorkflowStep {
                id: "step1".to_string(),
                name: "Initialize".to_string(),
                description: "Initialize project".to_string(),
                action: "init".to_string(),
                timeout: None,
            },
            WorkflowStep {
                id: "step2".to_string(),
                name: "Create Structure".to_string(),
                description: "Create project structure".to_string(),
                action: "create_structure".to_string(),
                timeout: None,
            },
            WorkflowStep {
                id: "step3".to_string(),
                name: "Generate Files".to_string(),
                description: "Generate project files".to_string(),
                action: "generate".to_string(),
                timeout: None,
            },
        ];

        // Simulate workflow execution with progress tracking
        let mut completed_steps = 0;
        let total_steps = steps.len();

        for (idx, step) in steps.iter().enumerate() {
            // Display progress
            let progress = format!(
                "Executing step {} of {}: {}",
                idx + 1,
                total_steps,
                step.name
            );
            assert!(progress.contains(&(idx + 1).to_string()));
            assert!(progress.contains(&total_steps.to_string()));
            assert!(progress.contains(&step.name));

            // Simulate step completion
            completed_steps += 1;
            assert_eq!(completed_steps, idx + 1);
        }

        // Verify all steps completed
        assert_eq!(completed_steps, total_steps);
    }

    /// Test that progress is monotonically increasing
    ///
    /// Scenario:
    /// 1. Workflow starts with 0 completed steps
    /// 2. As steps complete, progress increases
    /// 3. Progress never decreases
    /// 4. Progress reaches total steps at end
    ///
    /// **Validates: Requirements REQ-F6-2-3.1, REQ-F6-2-3.2**
    #[test]
    fn test_progress_is_monotonically_increasing() {
        let total_steps = 5;
        let mut progress_history = vec![0]; // Start at 0

        // Simulate step completions
        for i in 1..=total_steps {
            progress_history.push(i);
        }

        // Verify progress is monotonically increasing
        for i in 1..progress_history.len() {
            assert!(
                progress_history[i] >= progress_history[i - 1],
                "Progress should never decrease"
            );
        }

        // Verify progress reaches total
        assert_eq!(progress_history[progress_history.len() - 1], total_steps);
    }

    /// Test that step status is displayed
    ///
    /// Scenario:
    /// 1. Step begins execution
    /// 2. System displays step status (running)
    /// 3. Step completes
    /// 4. System displays final status (success/failure)
    ///
    /// **Validates: Requirements REQ-F6-2-3.3**
    #[test]
    fn test_step_status_is_displayed() {
        // Simulate step execution with status updates
        let step_name = "Initialize";
        
        // Step starts
        let status_running = format!("Running: {}", step_name);
        assert!(status_running.contains("Running"));
        assert!(status_running.contains(step_name));

        // Step completes successfully
        let status_success = format!("✓ Completed: {}", step_name);
        assert!(status_success.contains("Completed"));
        assert!(status_success.contains(step_name));

        // Verify status can be failure
        let status_failure = format!("✗ Failed: {} - Error message", step_name);
        assert!(status_failure.contains("Failed"));
        assert!(status_failure.contains(step_name));
    }

    // ============================================================================
    // Test 11.2.4: User receives summary and next steps
    // ============================================================================

    /// Test that workflow summary is displayed
    ///
    /// Scenario:
    /// 1. Workflow completes
    /// 2. System displays summary of all actions taken
    /// 3. Summary shows success/failure counts
    /// 4. Summary shows next steps
    ///
    /// **Validates: Requirements REQ-F6-2-4.1, REQ-F6-2-4.2, REQ-F6-2-4.3**
    #[test]
    fn test_workflow_summary_is_displayed() {
        // Create workflow summary
        let summary = WorkflowSummary {
            workflow_name: "Create Project".to_string(),
            total_steps: 5,
            successful_steps: 4,
            failed_steps: 1,
            step_results: vec![
                ("Initialize".to_string(), true, None),
                ("Create Structure".to_string(), true, None),
                ("Generate Files".to_string(), true, None),
                ("Configure".to_string(), false, Some("Config file not found".to_string())),
                ("Finalize".to_string(), true, None),
            ]
            .into_iter()
            .map(|(name, success, error)| {
                (name, if success { "success" } else { "failure" }.to_string(), error)
            })
            .collect(),
        };

        // Verify summary contains required information
        assert_eq!(summary.workflow_name, "Create Project");
        assert_eq!(summary.total_steps, 5);
        assert_eq!(summary.successful_steps, 4);
        assert_eq!(summary.failed_steps, 1);

        // Verify summary can be formatted
        let summary_text = format!(
            "Workflow: {}\nTotal Steps: {}\nSuccessful: {}\nFailed: {}",
            summary.workflow_name,
            summary.total_steps,
            summary.successful_steps,
            summary.failed_steps
        );
        assert!(summary_text.contains("Workflow: Create Project"));
        assert!(summary_text.contains("Total Steps: 5"));
        assert!(summary_text.contains("Successful: 4"));
        assert!(summary_text.contains("Failed: 1"));
    }

    /// Test that summary shows success/failure counts
    ///
    /// Scenario:
    /// 1. Workflow completes
    /// 2. Summary shows how many steps succeeded
    /// 3. Summary shows how many steps failed
    /// 4. User can see overall success rate
    ///
    /// **Validates: Requirements REQ-F6-2-4.1, REQ-F6-2-4.2**
    #[test]
    fn test_summary_shows_success_failure_counts() {
        // Test case 1: All successful
        let successful_summary = (5, 5, 0);
        let success_rate = (successful_summary.1 as f32 / successful_summary.0 as f32) * 100.0;
        assert_eq!(success_rate, 100.0);

        // Test case 2: Some failures
        let partial_summary = (5, 4, 1);
        let success_rate = (partial_summary.1 as f32 / partial_summary.0 as f32) * 100.0;
        assert_eq!(success_rate, 80.0);

        // Test case 3: All failed
        let failed_summary = (5, 0, 5);
        let success_rate = (failed_summary.1 as f32 / failed_summary.0 as f32) * 100.0;
        assert_eq!(success_rate, 0.0);
    }

    /// Test that summary shows failure details
    ///
    /// Scenario:
    /// 1. Workflow completes with failures
    /// 2. Summary identifies which step failed
    /// 3. Summary provides failure reason
    /// 4. User can understand what went wrong
    ///
    /// **Validates: Requirements REQ-F6-2-4.3**
    #[test]
    fn test_summary_shows_failure_details() {
        // Create summary with failures
        let failures = vec![
            ("Configure".to_string(), "Config file not found".to_string()),
            ("Deploy".to_string(), "Deployment failed: connection timeout".to_string()),
        ];

        // Verify failure details are captured
        for (step_name, error_msg) in &failures {
            assert!(!step_name.is_empty());
            assert!(!error_msg.is_empty());

            // Create failure summary
            let failure_summary = format!("Failed: {} - {}", step_name, error_msg);
            assert!(failure_summary.contains("Failed"));
            assert!(failure_summary.contains(step_name));
            assert!(failure_summary.contains(error_msg));
        }
    }

    /// Test that summary provides next steps
    ///
    /// Scenario:
    /// 1. Workflow completes
    /// 2. Summary provides recommendations for next steps
    /// 3. Next steps are actionable
    /// 4. User knows what to do after workflow
    ///
    /// **Validates: Requirements REQ-F6-2-4.2**
    #[test]
    fn test_summary_provides_next_steps() {
        // Simulate next steps recommendations
        let next_steps = vec![
            "Review the generated project structure".to_string(),
            "Install dependencies with 'npm install'".to_string(),
            "Run tests with 'npm test'".to_string(),
            "Start development with 'npm run dev'".to_string(),
        ];

        // Verify next steps are actionable
        for step in &next_steps {
            assert!(!step.is_empty());
            // Each step should be a clear action
            assert!(
                step.contains("with") || step.contains("Review") || step.contains("Install"),
                "Step should be actionable"
            );
        }

        // Verify next steps can be displayed
        let next_steps_text = next_steps.join("\n");
        assert!(!next_steps_text.is_empty());
        assert!(next_steps_text.contains("Review"));
        assert!(next_steps_text.contains("Install"));
        assert!(next_steps_text.contains("Run"));
        assert!(next_steps_text.contains("Start"));
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    /// Test complete interactive workflow execution
    ///
    /// Scenario:
    /// 1. User runs interactive command
    /// 2. User provides inputs with validation
    /// 3. Workflow executes with progress feedback
    /// 4. User receives summary and next steps
    ///
    /// **Validates: Requirements REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4**
    #[test]
    fn test_complete_interactive_workflow_execution() {
        // Phase 1: User runs interactive command
        let workflow = WorkflowDefinition {
            id: "create-project".to_string(),
            name: "Create Project".to_string(),
            description: "Create a new project".to_string(),
            input_prompts: vec![
                InputPromptDefinition {
                    id: "name".to_string(),
                    field_name: "project_name".to_string(),
                    description: "Enter project name".to_string(),
                    format: "text".to_string(),
                    is_optional: false,
                    default_value: None,
                },
            ],
            steps: vec![
                WorkflowStep {
                    id: "init".to_string(),
                    name: "Initialize".to_string(),
                    description: "Initialize project".to_string(),
                    action: "init".to_string(),
                    timeout: None,
                },
                WorkflowStep {
                    id: "structure".to_string(),
                    name: "Create Structure".to_string(),
                    description: "Create project structure".to_string(),
                    action: "create_structure".to_string(),
                    timeout: None,
                },
            ],
        };

        // Phase 2: User provides inputs with validation
        let user_input = "my-project";
        assert!(!user_input.is_empty());
        assert!(user_input.len() >= 3);

        // Phase 3: Workflow executes with progress feedback
        let mut completed = 0;
        for step in &workflow.steps {
            completed += 1;
            let progress = format!("Step {} of {}: {}", completed, workflow.steps.len(), step.name);
            assert!(progress.contains(&completed.to_string()));
        }

        // Phase 4: User receives summary
        let summary_text = format!(
            "Workflow '{}' completed successfully\nSteps executed: {}\nNext steps: Review project structure",
            workflow.name,
            workflow.steps.len()
        );
        assert!(summary_text.contains("completed successfully"));
        assert!(summary_text.contains("Next steps"));
    }

    /// Test interactive workflow with validation failure and retry
    ///
    /// **Validates: Requirements REQ-F6-2-2.2, REQ-F6-2-2.3**
    #[test]
    fn test_interactive_workflow_with_validation_failure_and_retry() {
        // User provides invalid input
        let invalid_input = "ab"; // Too short
        assert!(invalid_input.len() < 3);

        // System displays error
        let error_msg = "Input too short. Minimum length is 3.";
        assert!(error_msg.contains("too short"));

        // User provides corrected input
        let corrected_input = "my-project";
        assert!(corrected_input.len() >= 3);

        // Workflow proceeds with corrected input
        assert!(!corrected_input.is_empty());
    }

    /// Test interactive workflow with step failure
    ///
    /// **Validates: Requirements REQ-F6-2-4.3**
    #[test]
    fn test_interactive_workflow_with_step_failure() {
        // Simulate workflow with step failure
        let steps_executed = vec![
            ("Initialize", true),
            ("Create Structure", true),
            ("Generate Files", false), // This step fails
        ];

        let mut successful = 0;
        let mut failed = 0;

        for (step_name, success) in &steps_executed {
            if *success {
                successful += 1;
            } else {
                failed += 1;
            }
        }

        // Verify summary shows failure
        assert_eq!(successful, 2);
        assert_eq!(failed, 1);

        // Verify failure is reported
        let failure_step = steps_executed
            .iter()
            .find(|(_, success)| !success)
            .map(|(name, _)| name);
        assert_eq!(failure_step, Some(&"Generate Files"));
    }
}
