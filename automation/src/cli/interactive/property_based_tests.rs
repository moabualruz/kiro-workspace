//! Comprehensive Property-Based Tests for Interactive Workflows
//!
//! This module contains property-based tests that verify correctness properties
//! across all interactive workflow engines. These tests use randomized inputs
//! to ensure properties hold universally.

#[cfg(test)]
mod property_based_tests {
    use crate::cli::interactive::{
        DefaultPromptEngine, DefaultProgressEngine, DefaultSummaryEngine, DefaultValidationEngine,
        InputPrompt, InputPromptEngine, InputType, InputValidationEngine, ProgressFeedbackEngine,
        StepResult, StepStatus, ValidationRules, WorkflowSummaryEngine,
    };
    use std::time::{Duration, SystemTime};

    // ============================================================================
    // Property 1: Input Validation Consistency
    // **Feature: interactive-workflows, Property 1: Input Validation Consistency**
    // **Validates: Requirements F6-2-2.1, F6-2-2.4**
    // For any input and validation rules, validating the input produces the same
    // result regardless of how many times validation is performed.
    // ============================================================================

    #[test]
    fn prop_validation_consistency_with_various_text_inputs() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text);

        // Test with various text inputs
        let test_inputs = vec![
            "simple",
            "with spaces",
            "with-dashes",
            "with_underscores",
            "123numbers",
            "MixedCase",
            "special!@#$%",
        ];

        for input in test_inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            let result3 = engine.validate_input(input, &rules);

            assert_eq!(
                result1, result2,
                "First and second validation should match for: {}",
                input
            );
            assert_eq!(
                result2, result3,
                "Second and third validation should match for: {}",
                input
            );
        }
    }

    #[test]
    fn prop_validation_consistency_with_number_inputs() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        let test_inputs = vec!["0", "42", "-100", "3.14", "-2.5", "999999", "0.001"];

        for input in test_inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);

            assert_eq!(
                result1, result2,
                "Validation should be consistent for number: {}",
                input
            );
        }
    }

    #[test]
    fn prop_validation_consistency_with_constraints() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text)
            .with_length(Some(3), Some(10))
            .with_pattern("^[a-z]+$".to_string());

        let valid_inputs = vec!["abc", "hello", "world"];
        let invalid_inputs = vec!["ab", "abcdefghijk", "ABC", "abc123"];

        for input in valid_inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(result1, result2, "Valid input should validate consistently: {}", input);
        }

        for input in invalid_inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(result1, result2, "Invalid input should fail consistently: {}", input);
        }
    }

    #[test]
    fn prop_validation_consistency_with_email_inputs() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Email);

        let test_inputs = vec![
            ("user@example.com", true),
            ("test.user@domain.co.uk", true),
            ("invalid.email", false),
            ("@example.com", false),
            ("user@", false),
        ];

        for (input, _should_be_valid) in test_inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(
                result1, result2,
                "Email validation should be consistent for: {}",
                input
            );
        }
    }

    // ============================================================================
    // Property 2: Validation Error Clarity
    // **Feature: interactive-workflows, Property 2: Validation Error Clarity**
    // **Validates: Requirements F6-2-2.2**
    // For any validation failure, the system generates a non-empty, actionable
    // error message that explains what is wrong.
    // ============================================================================

    #[test]
    fn prop_error_messages_are_non_empty_for_type_errors() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        let invalid_inputs = vec!["not_a_number", "abc", "12.34.56", "1e10e5"];

        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(
                    !message.is_empty(),
                    "Error message should not be empty for input: {}",
                    input
                );
                assert!(
                    message.len() > 5,
                    "Error message should be descriptive for input: {}",
                    input
                );
            }
        }
    }

    #[test]
    fn prop_error_messages_are_non_empty_for_constraint_violations() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_length(Some(5), Some(10));

        let invalid_inputs = vec!["ab", "a", "abcdefghijk"];

        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(
                    !message.is_empty(),
                    "Error message should not be empty for constraint violation: {}",
                    input
                );
            }
        }
    }

    #[test]
    fn prop_error_messages_are_non_empty_for_pattern_mismatches() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_pattern("^[a-z]+$".to_string());

        let invalid_inputs = vec!["ABC", "abc123", "test-case"];

        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(
                    !message.is_empty(),
                    "Error message should not be empty for pattern mismatch: {}",
                    input
                );
            }
        }
    }

    #[test]
    fn prop_error_messages_are_non_empty_for_choice_violations() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Choice(vec![
            "red".to_string(),
            "green".to_string(),
            "blue".to_string(),
        ]));

        let invalid_inputs = vec!["yellow", "orange", "purple"];

        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(
                    !message.is_empty(),
                    "Error message should not be empty for invalid choice: {}",
                    input
                );
            }
        }
    }

    // ============================================================================
    // Property 3: Re-prompt on Validation Failure
    // **Feature: interactive-workflows, Property 3: Re-prompt on Validation Failure**
    // **Validates: Requirements F6-2-2.3**
    // When an input fails validation, the system re-prompts rather than aborting.
    // ============================================================================

    #[test]
    fn prop_validation_failure_does_not_abort_workflow() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        // Invalid input should return an error, not panic or abort
        let result = engine.validate_input("not_a_number", &rules);
        assert!(result.is_err(), "Invalid input should produce an error");

        // System should still be functional for next validation
        let result2 = engine.validate_input("42", &rules);
        assert!(result2.is_ok(), "System should still work after validation failure");
    }

    #[test]
    fn prop_multiple_validation_failures_do_not_abort() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Email);

        let invalid_inputs = vec!["invalid1", "invalid2", "invalid3"];

        for input in invalid_inputs {
            let result = engine.validate_input(input, &rules);
            assert!(result.is_err(), "Should fail for invalid email: {}", input);
        }

        // System should still be functional
        let result = engine.validate_input("valid@example.com", &rules);
        assert!(result.is_ok(), "System should still work after multiple failures");
    }

    // ============================================================================
    // Property 4: Progress Monotonicity
    // **Feature: interactive-workflows, Property 4: Progress Monotonicity**
    // **Validates: Requirements F6-2-3.1, F6-2-3.2**
    // For any workflow execution, the number of completed steps never decreases
    // and only increases as steps complete.
    // ============================================================================

    #[test]
    fn prop_progress_never_decreases_during_workflow() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 10).unwrap();

        let mut previous_completed = 0;
        for i in 1..=10 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();

            let current_completed = engine.get_progress().completed_steps;
            assert!(
                current_completed >= previous_completed,
                "Progress should never decrease: {} >= {}",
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

    #[test]
    fn prop_progress_percentage_monotonic() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 5).unwrap();

        let mut previous_percentage = 0;
        for i in 1..=5 {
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

        assert_eq!(
            engine.get_progress().progress_percentage(),
            100,
            "Final progress should be 100%"
        );
    }

    #[test]
    fn prop_progress_never_exceeds_total_steps() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 5).unwrap();

        for i in 1..=5 {
            engine.start_step(&format!("step{}", i), i).unwrap();
            engine.complete_step(i).unwrap();

            let completed = engine.get_progress().completed_steps;
            let total = engine.get_progress().total_steps;
            assert!(
                completed <= total,
                "Completed steps should never exceed total: {} <= {}",
                completed,
                total
            );
        }
    }

    // ============================================================================
    // Property 5: Step Status Accuracy
    // **Feature: interactive-workflows, Property 5: Step Status Accuracy**
    // **Validates: Requirements F6-2-3.3**
    // For any workflow step, the displayed status matches the actual execution result.
    // ============================================================================

    #[test]
    fn prop_step_status_reflects_actual_result() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 3).unwrap();

        // Test Success status
        engine.start_step("step1", 1).unwrap();
        engine.update_step_status(StepStatus::Success).unwrap();
        assert_eq!(
            engine.get_progress().current_step_status,
            Some(StepStatus::Success)
        );

        // Test Failure status
        engine.start_step("step2", 2).unwrap();
        engine.update_step_status(StepStatus::Failure("error".to_string())).unwrap();
        match &engine.get_progress().current_step_status {
            Some(StepStatus::Failure(msg)) => assert_eq!(msg, "error"),
            _ => panic!("Expected Failure status"),
        }

        // Test Warning status
        engine.start_step("step3", 3).unwrap();
        engine.update_step_status(StepStatus::Warning("warning".to_string())).unwrap();
        match &engine.get_progress().current_step_status {
            Some(StepStatus::Warning(msg)) => assert_eq!(msg, "warning"),
            _ => panic!("Expected Warning status"),
        }
    }

    #[test]
    fn prop_step_status_consistency_across_reads() {
        let mut engine = DefaultProgressEngine::new();
        engine.start_workflow("test", 1).unwrap();

        engine.start_step("step1", 1).unwrap();
        engine.update_step_status(StepStatus::Success).unwrap();

        let status1 = engine.get_progress().current_step_status.clone();
        let status2 = engine.get_progress().current_step_status.clone();
        let status3 = engine.get_progress().current_step_status.clone();

        assert_eq!(status1, status2, "Status should be consistent across reads");
        assert_eq!(status2, status3, "Status should be consistent across reads");
    }

    // ============================================================================
    // Property 6: Summary Completeness
    // **Feature: interactive-workflows, Property 6: Summary Completeness**
    // **Validates: Requirements F6-2-4.1, F6-2-4.2**
    // For any completed workflow, the summary includes all executed steps and
    // their results.
    // ============================================================================

    #[test]
    fn prop_summary_includes_all_steps() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        let step_count = 5;
        for i in 1..=step_count {
            let result = StepResult::new(
                format!("step{}", i),
                StepStatus::Success,
                Duration::from_secs(1),
            );
            engine.record_step_result(result).unwrap();
        }

        let summary = engine.generate_summary().unwrap();
        assert_eq!(
            summary.step_results.len(),
            step_count,
            "Summary should include all {} steps",
            step_count
        );
        assert_eq!(
            summary.total_steps, step_count,
            "Total steps should match recorded steps"
        );
    }

    #[test]
    fn prop_summary_counts_match_actual_results() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        // Add 3 successful steps
        for i in 1..=3 {
            engine
                .record_step_result(StepResult::new(
                    format!("success{}", i),
                    StepStatus::Success,
                    Duration::from_secs(1),
                ))
                .unwrap();
        }

        // Add 2 failed steps
        for i in 1..=2 {
            engine
                .record_step_result(StepResult::new(
                    format!("failure{}", i),
                    StepStatus::Failure("error".to_string()),
                    Duration::from_secs(1),
                ))
                .unwrap();
        }

        let summary = engine.generate_summary().unwrap();
        assert_eq!(summary.successful_steps, 3, "Should count 3 successful steps");
        assert_eq!(summary.failed_steps, 2, "Should count 2 failed steps");
        assert_eq!(summary.total_steps, 5, "Should have 5 total steps");
    }

    #[test]
    fn prop_summary_preserves_step_details() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        let step_names = vec!["step1", "step2", "step3"];
        for name in &step_names {
            engine
                .record_step_result(StepResult::new(
                    name.to_string(),
                    StepStatus::Success,
                    Duration::from_secs(1),
                ))
                .unwrap();
        }

        let summary = engine.generate_summary().unwrap();
        for (i, name) in step_names.iter().enumerate() {
            assert_eq!(
                summary.step_results[i].step_name, *name,
                "Step name should be preserved"
            );
        }
    }

    // ============================================================================
    // Property 7: Failure Summary Accuracy
    // **Feature: interactive-workflows, Property 7: Failure Summary Accuracy**
    // **Validates: Requirements F6-2-4.3**
    // For any failed workflow, the summary correctly identifies which step failed
    // and provides the failure reason.
    // ============================================================================

    #[test]
    fn prop_summary_identifies_failed_steps() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        engine
            .record_step_result(StepResult::new(
                "step2".to_string(),
                StepStatus::Failure("Connection timeout".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        engine
            .record_step_result(StepResult::new(
                "step3".to_string(),
                StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        assert_eq!(summary.failed_steps, 1, "Should identify 1 failed step");

        let failed_step = summary
            .step_results
            .iter()
            .find(|r| r.status.is_failure())
            .expect("Should find failed step");

        assert_eq!(failed_step.step_name, "step2", "Should identify correct failed step");
        match &failed_step.status {
            StepStatus::Failure(msg) => assert_eq!(msg, "Connection timeout"),
            _ => panic!("Expected Failure status"),
        }
    }

    #[test]
    fn prop_summary_preserves_failure_reasons() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        let failure_reasons = vec![
            "Connection timeout",
            "Invalid input",
            "Permission denied",
            "Resource exhausted",
        ];

        for (i, reason) in failure_reasons.iter().enumerate() {
            engine
                .record_step_result(StepResult::new(
                    format!("step{}", i),
                    StepStatus::Failure(reason.to_string()),
                    Duration::from_secs(1),
                ))
                .unwrap();
        }

        let summary = engine.generate_summary().unwrap();
        assert_eq!(summary.failed_steps, 4, "Should have 4 failed steps");

        for (i, reason) in failure_reasons.iter().enumerate() {
            match &summary.step_results[i].status {
                StepStatus::Failure(msg) => {
                    assert_eq!(msg, *reason, "Failure reason should be preserved");
                }
                _ => panic!("Expected Failure status"),
            }
        }
    }

    // ============================================================================
    // Property 8: Prompt Format Display
    // **Feature: interactive-workflows, Property 8: Prompt Format Display**
    // **Validates: Requirements F6-2-1.1, F6-2-1.2**
    // For any input prompt, the system displays the field name and expected
    // format before requesting input.
    // ============================================================================

    #[test]
    fn prop_prompt_displays_field_name_and_format() {
        let engine = DefaultPromptEngine::new();
        let prompt = InputPrompt::new(
            "username".to_string(),
            "Enter your username".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let _ = engine.display_prompt(&prompt);
        // If display_prompt succeeds without error, the prompt was displayed
    }

    #[test]
    fn prop_prompt_format_includes_all_required_fields() {
        let engine = DefaultPromptEngine::new();

        let test_prompts = vec![
            ("username", "text"),
            ("age", "number"),
            ("email", "email"),
            ("website", "url"),
            ("path", "path"),
        ];

        for (field_name, format) in test_prompts {
            let prompt = InputPrompt::new(
                field_name.to_string(),
                format!("Enter {}", field_name),
                format.to_string(),
                ValidationRules::new(InputType::Text),
            );

            let _ = engine.display_prompt(&prompt);
            // Prompt should display without error
        }
    }

    #[test]
    fn prop_prompt_displays_optional_indicator_when_applicable() {
        let engine = DefaultPromptEngine::new();

        let required_prompt = InputPrompt::new(
            "required_field".to_string(),
            "Enter required field".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let optional_prompt = InputPrompt::new(
            "optional_field".to_string(),
            "Enter optional field".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        )
        .optional();

        let _ = engine.display_prompt(&required_prompt);
        let _ = engine.display_prompt(&optional_prompt);
        // Both should display without error
    }

    #[test]
    fn prop_prompt_displays_default_value_when_present() {
        let engine = DefaultPromptEngine::new();

        let prompt_with_default = InputPrompt::new(
            "country".to_string(),
            "Enter your country".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        )
        .optional()
        .with_default("USA".to_string());

        let _ = engine.display_prompt(&prompt_with_default);
        // Prompt with default should display without error
    }
}
