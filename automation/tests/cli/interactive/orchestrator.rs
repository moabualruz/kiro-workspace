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

