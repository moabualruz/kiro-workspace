use crate::generation::{GenerationError, GenerationResult, TemplateContext};
use crate::standards::WorkspaceStandardsLoader;
use std::path::PathBuf;

/// Integrates workspace standards with code generation
pub struct StandardsIntegration {
    loader: WorkspaceStandardsLoader,
}

impl StandardsIntegration {
    /// Create a new standards integration
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            loader: WorkspaceStandardsLoader::new(workspace_root),
        }
    }

    /// Get naming conventions for a language and apply to template context
    pub fn apply_naming_conventions(
        &self,
        language: &str,
        context: &mut TemplateContext,
    ) -> GenerationResult<()> {
        let conventions = self.loader.load_naming_conventions(language).map_err(|e| {
            GenerationError::validation_failed(format!("Failed to load naming conventions: {}", e))
        })?;

        // Add naming patterns to context
        context.variables.insert(
            "entity_file_pattern".to_string(),
            conventions.entity_file_pattern,
        );
        context.variables.insert(
            "service_file_pattern".to_string(),
            conventions.service_file_pattern,
        );
        context.variables.insert(
            "controller_file_pattern".to_string(),
            conventions.controller_file_pattern,
        );
        context.variables.insert(
            "repository_file_pattern".to_string(),
            conventions.repository_file_pattern,
        );
        context.variables.insert(
            "test_file_pattern".to_string(),
            conventions.test_file_pattern,
        );
        context.variables.insert(
            "migration_file_pattern".to_string(),
            conventions.migration_file_pattern,
        );

        // Add naming cases to context
        context
            .variables
            .insert("variable_case".to_string(), conventions.variable_case);
        context
            .variables
            .insert("function_case".to_string(), conventions.function_case);
        context
            .variables
            .insert("class_case".to_string(), conventions.class_case);
        context
            .variables
            .insert("constant_case".to_string(), conventions.constant_case);

        Ok(())
    }

    /// Get folder structures for a language and apply to template context
    pub fn apply_folder_structures(
        &self,
        language: &str,
        framework: Option<&str>,
        context: &mut TemplateContext,
    ) -> GenerationResult<()> {
        let structures = self
            .loader
            .load_folder_structures(language, framework)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Failed to load folder structures: {}",
                    e
                ))
            })?;

        // Add folder paths to context
        context
            .variables
            .insert("entity_folder".to_string(), structures.entity_folder);
        context
            .variables
            .insert("service_folder".to_string(), structures.service_folder);
        context.variables.insert(
            "controller_folder".to_string(),
            structures.controller_folder,
        );
        context.variables.insert(
            "repository_folder".to_string(),
            structures.repository_folder,
        );
        context
            .variables
            .insert("test_folder".to_string(), structures.test_folder);
        context
            .variables
            .insert("migration_folder".to_string(), structures.migration_folder);
        context
            .variables
            .insert("config_folder".to_string(), structures.config_folder);
        context
            .variables
            .insert("utils_folder".to_string(), structures.utils_folder);

        Ok(())
    }

    /// Get coding standards for a language and apply to template context
    pub fn apply_coding_standards(
        &self,
        language: &str,
        context: &mut TemplateContext,
    ) -> GenerationResult<()> {
        let standards = self.loader.load_coding_standards(language).map_err(|e| {
            GenerationError::validation_failed(format!("Failed to load coding standards: {}", e))
        })?;

        // Add quality rules to context
        context.variables.insert(
            "quality_rules".to_string(),
            standards.quality_rules.join("\n"),
        );

        // Add security rules to context
        context.variables.insert(
            "security_rules".to_string(),
            standards.security_rules.join("\n"),
        );

        // Add API design rules to context
        context.variables.insert(
            "api_design_rules".to_string(),
            standards.api_design_rules.join("\n"),
        );

        // Add testing rules to context
        context.variables.insert(
            "testing_rules".to_string(),
            standards.testing_rules.join("\n"),
        );

        Ok(())
    }

    /// Apply all standards to template context
    pub fn apply_all_standards(
        &self,
        language: &str,
        framework: Option<&str>,
        context: &mut TemplateContext,
    ) -> GenerationResult<()> {
        self.apply_naming_conventions(language, context)?;
        self.apply_folder_structures(language, framework, context)?;
        self.apply_coding_standards(language, context)?;
        Ok(())
    }

    /// Generate entity file name based on standards
    pub fn generate_entity_filename(
        &self,
        entity_name: &str,
        language: &str,
    ) -> GenerationResult<String> {
        let conventions = self.loader.load_naming_conventions(language).map_err(|e| {
            GenerationError::validation_failed(format!("Failed to load naming conventions: {}", e))
        })?;

        let filename = conventions
            .entity_file_pattern
            .replace("{name}", entity_name)
            .replace(
                "{ext}",
                conventions
                    .file_extensions
                    .first()
                    .map(|s| s.as_str())
                    .unwrap_or(""),
            );

        Ok(filename)
    }

    /// Generate service file name based on standards
    pub fn generate_service_filename(
        &self,
        service_name: &str,
        language: &str,
    ) -> GenerationResult<String> {
        let conventions = self.loader.load_naming_conventions(language).map_err(|e| {
            GenerationError::validation_failed(format!("Failed to load naming conventions: {}", e))
        })?;

        let filename = conventions
            .service_file_pattern
            .replace("{name}", service_name)
            .replace(
                "{ext}",
                conventions
                    .file_extensions
                    .first()
                    .map(|s| s.as_str())
                    .unwrap_or(""),
            );

        Ok(filename)
    }

    /// Generate controller file name based on standards
    pub fn generate_controller_filename(
        &self,
        controller_name: &str,
        language: &str,
    ) -> GenerationResult<String> {
        let conventions = self.loader.load_naming_conventions(language).map_err(|e| {
            GenerationError::validation_failed(format!("Failed to load naming conventions: {}", e))
        })?;

        let filename = conventions
            .controller_file_pattern
            .replace("{name}", controller_name)
            .replace(
                "{ext}",
                conventions
                    .file_extensions
                    .first()
                    .map(|s| s.as_str())
                    .unwrap_or(""),
            );

        Ok(filename)
    }

    /// Get entity folder path based on standards
    pub fn get_entity_folder(
        &self,
        language: &str,
        framework: Option<&str>,
    ) -> GenerationResult<String> {
        let structures = self
            .loader
            .load_folder_structures(language, framework)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Failed to load folder structures: {}",
                    e
                ))
            })?;

        Ok(structures.entity_folder)
    }

    /// Get service folder path based on standards
    pub fn get_service_folder(
        &self,
        language: &str,
        framework: Option<&str>,
    ) -> GenerationResult<String> {
        let structures = self
            .loader
            .load_folder_structures(language, framework)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Failed to load folder structures: {}",
                    e
                ))
            })?;

        Ok(structures.service_folder)
    }

    /// Get controller folder path based on standards
    pub fn get_controller_folder(
        &self,
        language: &str,
        framework: Option<&str>,
    ) -> GenerationResult<String> {
        let structures = self
            .loader
            .load_folder_structures(language, framework)
            .map_err(|e| {
                GenerationError::validation_failed(format!(
                    "Failed to load folder structures: {}",
                    e
                ))
            })?;

        Ok(structures.controller_folder)
    }

    /// Reload standards from workspace files
    pub fn reload_standards(&self) -> GenerationResult<()> {
        self.loader.reload_standards().map_err(|e| {
            GenerationError::validation_failed(format!("Failed to reload standards: {}", e))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_apply_naming_conventions() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());
        let mut context = TemplateContext::new();

        let result = integration.apply_naming_conventions("typescript", &mut context);
        assert!(result.is_ok());
        assert!(context.variables.contains_key("entity_file_pattern"));
    }

    #[test]
    fn test_generate_entity_filename() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());

        let filename = integration
            .generate_entity_filename("User", "typescript")
            .unwrap();
        assert!(filename.contains("User"));
        assert!(filename.contains("entity"));
    }

    #[test]
    fn test_get_entity_folder() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());

        let folder = integration.get_entity_folder("typescript", None).unwrap();
        assert_eq!(folder, "src/entities");
    }
}
