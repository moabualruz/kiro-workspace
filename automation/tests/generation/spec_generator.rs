#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> SpecGeneratorConfig {
        let mut tech_stack = HashMap::new();
        tech_stack.insert("language".to_string(), "rust".to_string());
        tech_stack.insert("framework".to_string(), "axum".to_string());
        tech_stack.insert("database".to_string(), "postgresql".to_string());

        SpecGeneratorConfig {
            project_name: "test-project".to_string(),
            project_description: "A test project".to_string(),
            architecture: "microservices".to_string(),
            technology_stack: tech_stack,
            business_documents_path: None,
            compliance_requirements: vec!["HIPAA".to_string()],
            security_requirements: vec!["JWT authentication".to_string()],
        }
    }

    #[test]
    fn test_requirements_generator() {
        let config = create_test_config();
        let gen = RequirementsGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let requirements = result.unwrap();
        assert!(requirements.contains("test-project"));
        assert!(requirements.contains("Requirement 1"));
        assert!(requirements.contains("HIPAA"));
    }

    #[test]
    fn test_design_generator() {
        let config = create_test_config();
        let gen = DesignGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let design = result.unwrap();
        assert!(design.contains("test-project"));
        assert!(design.contains("microservices"));
        assert!(design.contains("axum"));
    }

    #[test]
    fn test_task_list_generator() {
        let config = create_test_config();
        let gen = TaskListGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let tasks = result.unwrap();
        assert!(tasks.contains("test-project"));
        assert!(tasks.contains("Phase 1"));
        assert!(tasks.contains("[ ]"));
    }

    #[test]
    fn test_specification_generator() {
        let config = create_test_config();
        let gen = SpecificationGenerator::new(config);
        let result = gen.generate();

        assert!(result.is_ok());
        let spec = result.unwrap();
        assert!(!spec.requirements.is_empty());
        assert!(!spec.design.is_empty());
        assert!(!spec.tasks.is_empty());
        assert!(spec.metadata.requirements_count > 0);
        assert!(spec.metadata.design_sections_count > 0);
        assert!(spec.metadata.tasks_count > 0);
    }
}

