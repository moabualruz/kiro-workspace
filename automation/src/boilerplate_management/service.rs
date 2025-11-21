//! Boilerplate management service

use crate::boilerplate_management::{
    BoilerplateError, BoilerplateGenerationConfig, BoilerplateMetadata, BoilerplateRegistry,
    BoilerplateResult, FeatureConfigurator, GeneratedProject, ProjectStructure,
};

/// Service for managing enterprise boilerplates
pub struct BoilerplateManagementService {
    registry: BoilerplateRegistry,
}

impl BoilerplateManagementService {
    /// Create a new boilerplate management service
    pub fn new() -> Self {
        Self {
            registry: BoilerplateRegistry::new(),
        }
    }

    /// List all available boilerplates
    pub fn list_boilerplates(&self) -> Vec<BoilerplateMetadata> {
        self.registry.list()
    }

    /// Get boilerplate by ID
    pub fn get_boilerplate(&self, id: &str) -> BoilerplateResult<BoilerplateMetadata> {
        self.registry.get(id)
    }

    /// Register a new boilerplate
    pub fn register_boilerplate(&mut self, metadata: BoilerplateMetadata) -> BoilerplateResult<()> {
        self.registry.register(metadata)
    }

    /// Generate a project from boilerplate
    pub fn generate_project(
        &self,
        config: BoilerplateGenerationConfig,
    ) -> BoilerplateResult<GeneratedProject> {
        // Get boilerplate metadata
        let boilerplate = self.registry.get(&config.boilerplate_id)?;

        // Validate feature compatibility
        let validation = FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        if !validation.is_valid {
            return Err(BoilerplateError::FeatureCompatibility(
                format!("Feature compatibility errors: {:?}", validation.errors),
            ));
        }

        // Create project structure
        let mut project = GeneratedProject {
            root_path: format!("./{}", config.project_name),
            structure: ProjectStructure {
                root: config.project_name.clone(),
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
            applied_standards: boilerplate.included_features.clone(),
            compliance_status: crate::boilerplate_management::ComplianceStatus::Pending,
        };

        // Inject enabled features
        for feature in &boilerplate.enterprise_features {
            if config.enabled_features.contains(&feature.name) {
                match feature.name.as_str() {
                    "security" => {
                        FeatureConfigurator::inject_security_features(&mut project, &feature.config)?;
                    }
                    "compliance" => {
                        FeatureConfigurator::inject_compliance_features(&mut project, &feature.config)?;
                    }
                    "monitoring" => {
                        FeatureConfigurator::inject_monitoring_features(&mut project, &feature.config)?;
                    }
                    "multi-tenancy" => {
                        FeatureConfigurator::inject_multi_tenancy_features(&mut project, &feature.config)?;
                    }
                    _ => {}
                }
            }
        }

        // Update compliance status
        project.compliance_status = crate::boilerplate_management::ComplianceStatus::Compliant;

        Ok(project)
    }

    /// Validate boilerplate
    pub fn validate_boilerplate(&self, id: &str) -> BoilerplateResult<crate::boilerplate_management::ValidationResult> {
        let boilerplate = self.registry.get(id)?;

        // Validate boilerplate structure
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        if boilerplate.name.is_empty() {
            errors.push("Boilerplate name cannot be empty".to_string());
        }

        if boilerplate.technology_stack.language.is_empty() {
            errors.push("Technology stack language cannot be empty".to_string());
        }

        if boilerplate.path.is_empty() {
            errors.push("Boilerplate path cannot be empty".to_string());
        }

        // Validate features
        let feature_validation = FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        errors.extend(feature_validation.errors);
        warnings.extend(feature_validation.warnings);

        Ok(crate::boilerplate_management::ValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    /// Get features for a boilerplate
    pub fn get_features(&self, id: &str) -> BoilerplateResult<Vec<crate::boilerplate_management::EnterpriseFeature>> {
        let boilerplate = self.registry.get(id)?;
        Ok(boilerplate.enterprise_features)
    }
}

impl Default for BoilerplateManagementService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_list_boilerplates() {
        let service = BoilerplateManagementService::new();
        let list = service.list_boilerplates();
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_register_and_get_boilerplate() {
        let mut service = BoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        assert!(service.register_boilerplate(metadata).is_ok());
        assert!(service.get_boilerplate(&id).is_ok());
    }

    #[test]
    fn test_generate_project() {
        let mut service = BoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        service.register_boilerplate(metadata).unwrap();

        let config = BoilerplateGenerationConfig {
            boilerplate_id: id,
            project_name: "my-project".to_string(),
            enabled_features: vec![],
            custom_config: HashMap::new(),
        };

        let project = service.generate_project(config).unwrap();
        assert_eq!(project.root_path, "./my-project");
        assert_eq!(project.structure.root, "my-project");
    }

    fn create_test_boilerplate() -> BoilerplateMetadata {
        BoilerplateMetadata {
            id: "test-boilerplate".to_string(),
            name: "Test Boilerplate".to_string(),
            description: "A test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec!["security".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}
