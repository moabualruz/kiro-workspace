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

