//! Test fixtures for boilerplate management

use crate::boilerplate_management::{
    BoilerplateMetadata, EnterpriseFeature, TechnologyStack, GeneratedProject, ProjectStructure,
    BoilerplateGenerationConfig,
};
use std::collections::HashMap;

/// Create a test boilerplate metadata
pub fn create_test_boilerplate() -> BoilerplateMetadata {
    BoilerplateMetadata {
        id: "test-boilerplate".to_string(),
        name: "Test Boilerplate".to_string(),
        description: "A test boilerplate for testing".to_string(),
        version: "1.0.0".to_string(),
        technology_stack: TechnologyStack {
            language: "Rust".to_string(),
            framework: "Axum".to_string(),
            runtime: "Tokio".to_string(),
            package_manager: "Cargo".to_string(),
        },
        included_features: vec!["security".to_string(), "logging".to_string()],
        enterprise_features: vec![
            create_test_security_feature(),
            create_test_logging_feature(),
        ],
        documentation_url: "https://example.com/docs".to_string(),
        path: "/path/to/boilerplate".to_string(),
    }
}

/// Create a test security feature
pub fn create_test_security_feature() -> EnterpriseFeature {
    EnterpriseFeature {
        name: "security".to_string(),
        description: "Security features including authentication and authorization".to_string(),
        enabled_by_default: true,
        dependencies: vec![],
        config: {
            let mut config = HashMap::new();
            config.insert("auth_type".to_string(), "jwt".to_string());
            config.insert("encryption".to_string(), "aes256".to_string());
            config
        },
    }
}

/// Create a test logging feature
pub fn create_test_logging_feature() -> EnterpriseFeature {
    EnterpriseFeature {
        name: "logging".to_string(),
        description: "Structured logging with multiple backends".to_string(),
        enabled_by_default: true,
        dependencies: vec![],
        config: {
            let mut config = HashMap::new();
            config.insert("level".to_string(), "info".to_string());
            config.insert("format".to_string(), "json".to_string());
            config
        },
    }
}

/// Create a test generated project
pub fn create_test_generated_project() -> GeneratedProject {
    GeneratedProject {
        root_path: "./test-project".to_string(),
        structure: ProjectStructure {
            root: "test-project".to_string(),
            directories: vec![
                "src".to_string(),
                "config".to_string(),
                "tests".to_string(),
                "docs".to_string(),
            ],
        },
        configuration_files: vec![],
        source_files: vec![],
        documentation_files: vec![],
        cicd_files: vec![],
        applied_standards: vec!["security".to_string(), "logging".to_string()],
        compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
    }
}

/// Create a test boilerplate generation config
pub fn create_test_generation_config() -> BoilerplateGenerationConfig {
    BoilerplateGenerationConfig {
        boilerplate_id: "test-boilerplate".to_string(),
        project_name: "test-project".to_string(),
        enabled_features: vec!["security".to_string(), "logging".to_string()],
        custom_config: HashMap::new(),
    }
}

/// Create multiple test boilerplates
pub fn create_test_boilerplates(count: usize) -> Vec<BoilerplateMetadata> {
    (0..count)
        .map(|i| {
            let mut boilerplate = create_test_boilerplate();
            boilerplate.id = format!("boilerplate-{}", i);
            boilerplate.name = format!("Test Boilerplate {}", i);
            boilerplate
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_test_boilerplate() {
        let boilerplate = create_test_boilerplate();
        assert_eq!(boilerplate.id, "test-boilerplate");
        assert_eq!(boilerplate.technology_stack.language, "Rust");
        assert_eq!(boilerplate.enterprise_features.len(), 2);
    }

    #[test]
    fn test_create_test_generated_project() {
        let project = create_test_generated_project();
        assert_eq!(project.root_path, "./test-project");
        assert_eq!(project.structure.directories.len(), 4);
    }

    #[test]
    fn test_create_test_boilerplates() {
        let boilerplates = create_test_boilerplates(3);
        assert_eq!(boilerplates.len(), 3);
        assert_eq!(boilerplates[0].id, "boilerplate-0");
        assert_eq!(boilerplates[1].id, "boilerplate-1");
        assert_eq!(boilerplates[2].id, "boilerplate-2");
    }
}
