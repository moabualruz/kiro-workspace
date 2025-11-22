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

