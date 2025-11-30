use crate::infrastructure::standards::validation_config_manager::{
    ConfigValidationResult, StandardsConfig, StandardsConfigurationManager,
};
use crate::infrastructure::standards::validation_models::ViolationReport;
use crate::infrastructure::standards::validator_factory::ValidatorFactory;
use crate::infrastructure::standards::validator_registry::ValidatorRegistry;
use anyhow::{anyhow, Result};
use std::sync::Arc;

/// Result type for validation service operations
pub type ValidationServiceResult<T> = Result<T>;

/// Public service interface for standards validation
pub trait StandardsValidationService: Send + Sync {
    /// Validate code against standards for a specific language
    ///
    /// # Arguments
    /// * `code` - The code to validate
    /// * `language` - The programming language (e.g., "typescript", "python")
    /// * `file_path` - The file path for location tracking
    ///
    /// # Returns
    /// A ViolationReport containing all detected violations
    fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> ValidationServiceResult<ViolationReport>;

    /// Validate code with a custom configuration
    ///
    /// # Arguments
    /// * `code` - The code to validate
    /// * `language` - The programming language
    /// * `file_path` - The file path for location tracking
    /// * `config` - Custom standards configuration to use
    ///
    /// # Returns
    /// A ViolationReport containing all detected violations
    fn validate_with_config(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        config: &StandardsConfig,
    ) -> ValidationServiceResult<ViolationReport>;

    /// Get the current standards configuration
    ///
    /// # Arguments
    /// * `workspace_id` - The workspace identifier
    ///
    /// # Returns
    /// The current StandardsConfig
    fn get_standards_config(&self, workspace_id: &str) -> ValidationServiceResult<StandardsConfig>;

    /// Update the standards configuration (hot-reload)
    ///
    /// # Arguments
    /// * `workspace_id` - The workspace identifier
    /// * `config` - The new configuration to apply
    ///
    /// # Returns
    /// Ok(()) if successful
    fn update_standards_config(
        &self,
        workspace_id: &str,
        config: StandardsConfig,
    ) -> ValidationServiceResult<()>;

    /// Validate a configuration without loading it
    ///
    /// # Arguments
    /// * `config` - The configuration to validate
    ///
    /// # Returns
    /// A ConfigValidationResult with any errors or warnings
    fn validate_config(
        &self,
        config: &StandardsConfig,
    ) -> ValidationServiceResult<ConfigValidationResult>;
}

/// Default implementation of StandardsValidationService
pub struct DefaultStandardsValidationService {
    config_manager: Arc<StandardsConfigurationManager>,
    validator_registry: Arc<ValidatorRegistry>,
    validator_factory: Arc<ValidatorFactory>,
}

impl DefaultStandardsValidationService {
    /// Create a new Standards Validation Service
    pub fn new() -> Self {
        let config_manager = Arc::new(StandardsConfigurationManager::new());
        let validator_registry = Arc::new(ValidatorRegistry::new());
        let validator_factory = Arc::new(ValidatorFactory::new());

        // Register default validators
        if let Err(e) = validator_factory.register_default_validators() {
            eprintln!("Warning: Failed to register default validators: {}", e);
        }

        Self {
            config_manager,
            validator_registry,
            validator_factory,
        }
    }

    /// Create a new service with custom components
    pub fn with_components(
        config_manager: Arc<StandardsConfigurationManager>,
        validator_registry: Arc<ValidatorRegistry>,
        validator_factory: Arc<ValidatorFactory>,
    ) -> Self {
        Self {
            config_manager,
            validator_registry,
            validator_factory,
        }
    }

    /// Get the configuration manager
    pub fn config_manager(&self) -> &StandardsConfigurationManager {
        &self.config_manager
    }

    /// Get the validator registry
    pub fn validator_registry(&self) -> &ValidatorRegistry {
        &self.validator_registry
    }

    /// Get the validator factory
    pub fn validator_factory(&self) -> &ValidatorFactory {
        &self.validator_factory
    }

    /// Validate code against a specific configuration
    fn validate_code_internal(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        config: &StandardsConfig,
    ) -> ValidationServiceResult<ViolationReport> {
        // Check if language is supported
        let language_standards = config
            .standards
            .get(language)
            .ok_or_else(|| anyhow!("No standards configured for language: {}", language))?;

        if !language_standards.enabled {
            return Ok(ViolationReport::new());
        }

        // Get validators for this language
        let validators = self
            .validator_registry
            .get_validators(language)
            .or_else(|_| {
                // If no validators registered, try to get them from factory
                self.validator_factory.get_validators(language)
            })?;

        let mut report = ViolationReport::new();

        // Run each rule through all applicable validators
        for rule in &language_standards.rules {
            if !rule.enabled {
                continue;
            }

            for validator in &validators {
                match validator.validate(code, rule, file_path) {
                    Ok(violations) => {
                        for violation in violations {
                            report.add_violation(violation);
                        }
                    },
                    Err(e) => {
                        // Log error but continue with other validators
                        eprintln!(
                            "Validator {} failed for rule {}: {}",
                            validator.name(),
                            rule.id,
                            e
                        );
                    },
                }
            }
        }

        // Sort violations by severity and location
        report.sort_by_severity_and_location();

        Ok(report)
    }
}

impl Default for DefaultStandardsValidationService {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardsValidationService for DefaultStandardsValidationService {
    fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> ValidationServiceResult<ViolationReport> {
        let config = self.config_manager.get_config()?;
        self.validate_code_internal(code, language, file_path, &config)
    }

    fn validate_with_config(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
        config: &StandardsConfig,
    ) -> ValidationServiceResult<ViolationReport> {
        self.validate_code_internal(code, language, file_path, config)
    }

    fn get_standards_config(
        &self,
        _workspace_id: &str,
    ) -> ValidationServiceResult<StandardsConfig> {
        self.config_manager.get_config()
    }

    fn update_standards_config(
        &self,
        _workspace_id: &str,
        config: StandardsConfig,
    ) -> ValidationServiceResult<()> {
        self.config_manager.update_config(config)
    }

    fn validate_config(
        &self,
        config: &StandardsConfig,
    ) -> ValidationServiceResult<ConfigValidationResult> {
        let result = self.config_manager.validate_configuration(config);
        Ok(result)
    }
}
