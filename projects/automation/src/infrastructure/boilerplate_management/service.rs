//! Boilerplate management service

use crate::infrastructure::boilerplate_management::{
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
        let validation =
            FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        if !validation.is_valid {
            return Err(BoilerplateError::FeatureCompatibility(format!(
                "Feature compatibility errors: {:?}",
                validation.errors
            )));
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
            compliance_status:
                crate::infrastructure::boilerplate_management::ComplianceStatus::Pending,
        };

        // Inject enabled features
        for feature in &boilerplate.enterprise_features {
            if config.enabled_features.contains(&feature.name) {
                match feature.name.as_str() {
                    "security" => {
                        FeatureConfigurator::inject_security_features(
                            &mut project,
                            &feature.config,
                        )?;
                    },
                    "compliance" => {
                        FeatureConfigurator::inject_compliance_features(
                            &mut project,
                            &feature.config,
                        )?;
                    },
                    "monitoring" => {
                        FeatureConfigurator::inject_monitoring_features(
                            &mut project,
                            &feature.config,
                        )?;
                    },
                    "multi-tenancy" => {
                        FeatureConfigurator::inject_multi_tenancy_features(
                            &mut project,
                            &feature.config,
                        )?;
                    },
                    _ => {},
                }
            }
        }

        // Update compliance status
        project.compliance_status =
            crate::infrastructure::boilerplate_management::ComplianceStatus::Compliant;

        Ok(project)
    }

    /// Validate boilerplate
    pub fn validate_boilerplate(
        &self,
        id: &str,
    ) -> BoilerplateResult<crate::infrastructure::boilerplate_management::ValidationResult> {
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
        let feature_validation =
            FeatureConfigurator::validate_compatibility(&boilerplate.enterprise_features)?;
        errors.extend(feature_validation.errors);
        warnings.extend(feature_validation.warnings);

        Ok(
            crate::infrastructure::boilerplate_management::ValidationResult {
                is_valid: errors.is_empty(),
                errors,
                warnings,
            },
        )
    }

    /// Get features for a boilerplate
    pub fn get_features(
        &self,
        id: &str,
    ) -> BoilerplateResult<Vec<crate::infrastructure::boilerplate_management::EnterpriseFeature>>
    {
        let boilerplate = self.registry.get(id)?;
        Ok(boilerplate.enterprise_features)
    }
}

impl Default for BoilerplateManagementService {
    fn default() -> Self {
        Self::new()
    }
}
