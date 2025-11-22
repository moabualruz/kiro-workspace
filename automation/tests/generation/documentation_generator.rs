#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enterprise_documentation_creation() {
        let docs = EnterpriseDocumentation::new();
        assert!(docs.architecture_guide.is_empty());
        assert!(docs.feature_guides.is_empty());
    }

    #[test]
    fn test_enterprise_documentation_with_guides() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture content".to_string())
            .with_security_guide("Security content".to_string())
            .with_compliance_guide("Compliance content".to_string())
            .with_deployment_guide("Deployment content".to_string())
            .with_operations_guide("Operations content".to_string())
            .with_troubleshooting_guide("Troubleshooting content".to_string());

        assert!(!docs.architecture_guide.is_empty());
        assert!(!docs.security_guide.is_empty());
        assert!(!docs.compliance_guide.is_empty());
        assert!(!docs.deployment_guide.is_empty());
        assert!(!docs.operations_guide.is_empty());
        assert!(!docs.troubleshooting_guide.is_empty());
    }

    #[test]
    fn test_documentation_generator_config_creation() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        assert_eq!(config.project_name, "MyProject");
        assert_eq!(config.technology_stack, "Spring Boot");
    }

    #[test]
    fn test_documentation_generator_config_validation() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_documentation_generator_config_validation_empty_project() {
        let config = DocumentationGeneratorConfig::new("", "Spring Boot");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_generate_architecture_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_architecture_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Spring Boot"));
        assert!(guide.contains("Architecture"));
    }

    #[test]
    fn test_generate_security_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_security_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Security"));
        assert!(guide.contains("Authentication"));
    }

    #[test]
    fn test_generate_compliance_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_compliance_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Compliance"));
        assert!(guide.contains("Audit"));
    }

    #[test]
    fn test_generate_deployment_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_deployment_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Deployment"));
        assert!(guide.contains("Docker"));
    }

    #[test]
    fn test_generate_operations_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_operations_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Operations"));
        assert!(guide.contains("Monitoring"));
    }

    #[test]
    fn test_generate_troubleshooting_guide() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot");
        let guide = DocumentationGenerator::generate_troubleshooting_guide(&config);
        assert!(guide.contains("MyProject"));
        assert!(guide.contains("Troubleshooting"));
        assert!(guide.contains("Common Issues"));
    }

    #[test]
    fn test_generate_feature_guide() {
        let guide = DocumentationGenerator::generate_feature_guide("Authentication", "OAuth2 authentication");
        assert!(guide.contains("Authentication"));
        assert!(guide.contains("OAuth2 authentication"));
    }

    #[test]
    fn test_documentation_generator_generate() {
        let config = DocumentationGeneratorConfig::new("MyProject", "Spring Boot")
            .with_feature("Authentication")
            .with_feature("Audit Logging");

        let result = DocumentationGenerator::generate(&config);
        assert!(result.is_ok());

        let docs = result.unwrap();
        assert!(!docs.architecture_guide.is_empty());
        assert!(!docs.security_guide.is_empty());
        assert!(!docs.compliance_guide.is_empty());
        assert_eq!(docs.feature_guides.len(), 2);
    }

    #[test]
    fn test_documentation_validation() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture".to_string())
            .with_security_guide("Security".to_string())
            .with_compliance_guide("Compliance".to_string())
            .with_deployment_guide("Deployment".to_string())
            .with_operations_guide("Operations".to_string())
            .with_troubleshooting_guide("Troubleshooting".to_string());

        assert!(docs.validate().is_ok());
    }

    #[test]
    fn test_documentation_validation_missing_guide() {
        let docs = EnterpriseDocumentation::new()
            .with_architecture_guide("Architecture".to_string())
            .with_security_guide("Security".to_string());

        assert!(docs.validate().is_err());
    }
}

