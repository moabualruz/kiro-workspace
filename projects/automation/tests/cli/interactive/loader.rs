#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loader_error_display() {
        let err = LoaderError::FileNotFound("test.json".to_string());
        assert_eq!(err.to_string(), "File not found: test.json");
    }

    #[test]
    fn test_load_from_json_valid() {
        let json = r#"{
            "id": "test_workflow",
            "name": "Test Workflow",
            "description": "A test workflow",
            "input_prompts": [],
            "steps": [
                {
                    "name": "step1",
                    "description": "First step",
                    "action": "execute_step1",
                    "timeout_secs": 30
                }
            ]
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_ok());

        let definition = result.unwrap();
        assert_eq!(definition.id, "test_workflow");
        assert_eq!(definition.name, "Test Workflow");
        assert_eq!(definition.steps.len(), 1);
    }

    #[test]
    fn test_load_from_json_missing_id() {
        let json = r#"{
            "name": "Test Workflow",
            "description": "A test workflow",
            "steps": []
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_from_json_missing_name() {
        let json = r#"{
            "id": "test",
            "description": "A test workflow",
            "steps": []
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_from_json_missing_description() {
        let json = r#"{
            "id": "test",
            "name": "Test",
            "steps": []
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_from_json_missing_steps() {
        let json = r#"{
            "id": "test",
            "name": "Test",
            "description": "Test"
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_from_json_empty_steps() {
        let json = r#"{
            "id": "test",
            "name": "Test",
            "description": "Test",
            "steps": []
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_err()); // Validation should fail - no steps
    }

    #[test]
    fn test_load_from_json_with_input_prompts() {
        let json = r#"{
            "id": "test",
            "name": "Test",
            "description": "Test",
            "input_prompts": [
                {
                    "field_name": "username",
                    "description": "Enter username",
                    "format": "text",
                    "input_type": "text",
                    "is_optional": false
                }
            ],
            "steps": [
                {
                    "name": "step1",
                    "description": "Step 1",
                    "action": "action1"
                }
            ]
        }"#;

        let result = WorkflowDefinitionLoader::load_from_json(json);
        assert!(result.is_ok());

        let definition = result.unwrap();
        assert_eq!(definition.input_prompts.len(), 1);
    }

    #[test]
    fn test_parse_input_type_text() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("text", &obj);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), InputType::Text);
    }

    #[test]
    fn test_parse_input_type_number() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("number", &obj);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), InputType::Number);
    }

    #[test]
    fn test_parse_input_type_email() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("email", &obj);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), InputType::Email);
    }

    #[test]
    fn test_parse_input_type_url() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("url", &obj);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), InputType::Url);
    }

    #[test]
    fn test_parse_input_type_path() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("path", &obj);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), InputType::Path);
    }

    #[test]
    fn test_parse_input_type_choice() {
        let mut obj = serde_json::Map::new();
        let choices = vec![
            serde_json::Value::String("option1".to_string()),
            serde_json::Value::String("option2".to_string()),
        ];
        obj.insert("choices".to_string(), serde_json::Value::Array(choices));

        let result = WorkflowDefinitionLoader::parse_input_type("choice", &obj);
        assert!(result.is_ok());

        match result.unwrap() {
            InputType::Choice(choices) => {
                assert_eq!(choices.len(), 2);
                assert!(choices.contains(&"option1".to_string()));
            }
            _ => panic!("Expected Choice type"),
        }
    }

    #[test]
    fn test_parse_input_type_invalid() {
        let obj = serde_json::Map::new();
        let result = WorkflowDefinitionLoader::parse_input_type("invalid", &obj);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_validation_rules_with_constraints() {
        let mut obj = serde_json::Map::new();
        obj.insert("min_length".to_string(), serde_json::Value::Number(3.into()));
        obj.insert("max_length".to_string(), serde_json::Value::Number(50.into()));

        let result = WorkflowDefinitionLoader::parse_validation_rules(&InputType::Text, &obj);
        assert!(result.is_ok());

        let rules = result.unwrap();
        assert_eq!(rules.constraints.min_length, Some(3));
        assert_eq!(rules.constraints.max_length, Some(50));
    }

    #[test]
    fn test_parse_validation_rules_with_pattern() {
        let mut obj = serde_json::Map::new();
        obj.insert("pattern".to_string(), serde_json::Value::String("^[a-z]+$".to_string()));

        let result = WorkflowDefinitionLoader::parse_validation_rules(&InputType::Text, &obj);
        assert!(result.is_ok());

        let rules = result.unwrap();
        assert_eq!(rules.constraints.pattern, Some("^[a-z]+$".to_string()));
    }

    #[test]
    fn test_parse_workflow_step() {
        let json = r#"{
            "name": "step1",
            "description": "First step",
            "action": "execute_step1",
            "timeout_secs": 30
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_ok());
        let step = result.unwrap();
        assert_eq!(step.name, "step1");
        assert_eq!(step.description, "First step");
        assert_eq!(step.action, "execute_step1");
        assert_eq!(step.timeout, Some(Duration::from_secs(30)));
    }

    #[test]
    fn test_parse_workflow_step_missing_name() {
        let json = r#"{
            "description": "First step",
            "action": "execute_step1"
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_workflow_step_missing_description() {
        let json = r#"{
            "name": "step1",
            "action": "execute_step1"
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_workflow_step_missing_action() {
        let json = r#"{
            "name": "step1",
            "description": "First step"
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_workflow_step_with_timeout() {
        let json = r#"{
            "name": "step1",
            "description": "First step",
            "action": "execute_step1",
            "timeout_secs": 60
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_ok());
        let step = result.unwrap();
        assert_eq!(step.timeout, Some(Duration::from_secs(60)));
    }

    #[test]
    fn test_parse_workflow_step_without_timeout() {
        let json = r#"{
            "name": "step1",
            "description": "First step",
            "action": "execute_step1"
        }"#;

        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        let result = WorkflowDefinitionLoader::parse_workflow_step(&value);

        assert!(result.is_ok());
        let step = result.unwrap();
        assert_eq!(step.timeout, None);
    }
}

