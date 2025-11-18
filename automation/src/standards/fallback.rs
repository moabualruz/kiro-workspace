use super::types::{NamingConventions, FolderStructures, CodingStandards, TemplateConventions};

/// Provides fallback/default standards when files are missing
pub struct FallbackProvider;

impl FallbackProvider {
    /// Get minimal default naming conventions
    pub fn default_naming_conventions(language: &str) -> NamingConventions {
        let mut conventions = NamingConventions::default();
        conventions.language = language.to_string();

        // Set language-specific defaults
        match language {
            "typescript" | "javascript" => {
                conventions.entity_file_pattern = "{name}.entity.ts".to_string();
                conventions.service_file_pattern = "{name}.service.ts".to_string();
                conventions.controller_file_pattern = "{name}.controller.ts".to_string();
                conventions.repository_file_pattern = "{name}.repository.ts".to_string();
                conventions.test_file_pattern = "{name}.test.ts".to_string();
                conventions.variable_case = "camelCase".to_string();
                conventions.function_case = "camelCase".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["ts".to_string(), "js".to_string()];
            }
            "python" => {
                conventions.entity_file_pattern = "{name}_entity.py".to_string();
                conventions.service_file_pattern = "{name}_service.py".to_string();
                conventions.controller_file_pattern = "{name}_controller.py".to_string();
                conventions.repository_file_pattern = "{name}_repository.py".to_string();
                conventions.test_file_pattern = "{name}_test.py".to_string();
                conventions.variable_case = "snake_case".to_string();
                conventions.function_case = "snake_case".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["py".to_string()];
            }
            "rust" => {
                conventions.entity_file_pattern = "{name}.rs".to_string();
                conventions.service_file_pattern = "{name}.rs".to_string();
                conventions.controller_file_pattern = "{name}.rs".to_string();
                conventions.repository_file_pattern = "{name}.rs".to_string();
                conventions.test_file_pattern = "{name}.rs".to_string();
                conventions.variable_case = "snake_case".to_string();
                conventions.function_case = "snake_case".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["rs".to_string()];
            }
            "kotlin" => {
                conventions.entity_file_pattern = "{name}.kt".to_string();
                conventions.service_file_pattern = "{name}Service.kt".to_string();
                conventions.controller_file_pattern = "{name}Controller.kt".to_string();
                conventions.repository_file_pattern = "{name}Repository.kt".to_string();
                conventions.test_file_pattern = "{name}Test.kt".to_string();
                conventions.variable_case = "camelCase".to_string();
                conventions.function_case = "camelCase".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["kt".to_string()];
            }
            "go" => {
                conventions.entity_file_pattern = "{name}.go".to_string();
                conventions.service_file_pattern = "{name}.go".to_string();
                conventions.controller_file_pattern = "{name}.go".to_string();
                conventions.repository_file_pattern = "{name}.go".to_string();
                conventions.test_file_pattern = "{name}_test.go".to_string();
                conventions.variable_case = "camelCase".to_string();
                conventions.function_case = "PascalCase".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["go".to_string()];
            }
            "java" => {
                conventions.entity_file_pattern = "{name}.java".to_string();
                conventions.service_file_pattern = "{name}Service.java".to_string();
                conventions.controller_file_pattern = "{name}Controller.java".to_string();
                conventions.repository_file_pattern = "{name}Repository.java".to_string();
                conventions.test_file_pattern = "{name}Test.java".to_string();
                conventions.variable_case = "camelCase".to_string();
                conventions.function_case = "camelCase".to_string();
                conventions.class_case = "PascalCase".to_string();
                conventions.constant_case = "SCREAMING_SNAKE_CASE".to_string();
                conventions.file_extensions = vec!["java".to_string()];
            }
            _ => {
                // Generic defaults
                conventions.entity_file_pattern = "{name}.entity".to_string();
                conventions.service_file_pattern = "{name}.service".to_string();
                conventions.controller_file_pattern = "{name}.controller".to_string();
                conventions.repository_file_pattern = "{name}.repository".to_string();
                conventions.test_file_pattern = "{name}.test".to_string();
            }
        }

        conventions
    }

    /// Get minimal default folder structures
    pub fn default_folder_structures(language: &str, framework: Option<&str>) -> FolderStructures {
        let mut structures = FolderStructures::default();
        structures.language = language.to_string();
        structures.framework = framework.map(|s| s.to_string());

        // Set language-specific defaults
        match language {
            "typescript" | "javascript" => {
                structures.entity_folder = "src/entities".to_string();
                structures.service_folder = "src/services".to_string();
                structures.controller_folder = "src/controllers".to_string();
                structures.repository_folder = "src/repositories".to_string();
                structures.test_folder = "tests".to_string();
                structures.migration_folder = "migrations".to_string();
                structures.config_folder = "src/config".to_string();
                structures.utils_folder = "src/utils".to_string();
            }
            "python" => {
                structures.entity_folder = "src/entities".to_string();
                structures.service_folder = "src/services".to_string();
                structures.controller_folder = "src/controllers".to_string();
                structures.repository_folder = "src/repositories".to_string();
                structures.test_folder = "tests".to_string();
                structures.migration_folder = "migrations".to_string();
                structures.config_folder = "src/config".to_string();
                structures.utils_folder = "src/utils".to_string();
            }
            "rust" => {
                structures.entity_folder = "src/entities".to_string();
                structures.service_folder = "src/services".to_string();
                structures.controller_folder = "src/handlers".to_string();
                structures.repository_folder = "src/repositories".to_string();
                structures.test_folder = "tests".to_string();
                structures.migration_folder = "migrations".to_string();
                structures.config_folder = "src/config".to_string();
                structures.utils_folder = "src/utils".to_string();
            }
            "kotlin" => {
                structures.entity_folder = "src/main/kotlin/entities".to_string();
                structures.service_folder = "src/main/kotlin/services".to_string();
                structures.controller_folder = "src/main/kotlin/controllers".to_string();
                structures.repository_folder = "src/main/kotlin/repositories".to_string();
                structures.test_folder = "src/test/kotlin".to_string();
                structures.migration_folder = "src/main/resources/db/migration".to_string();
                structures.config_folder = "src/main/kotlin/config".to_string();
                structures.utils_folder = "src/main/kotlin/utils".to_string();
            }
            "go" => {
                structures.entity_folder = "internal/entities".to_string();
                structures.service_folder = "internal/services".to_string();
                structures.controller_folder = "internal/handlers".to_string();
                structures.repository_folder = "internal/repositories".to_string();
                structures.test_folder = "tests".to_string();
                structures.migration_folder = "migrations".to_string();
                structures.config_folder = "internal/config".to_string();
                structures.utils_folder = "internal/utils".to_string();
            }
            "java" => {
                structures.entity_folder = "src/main/java/entities".to_string();
                structures.service_folder = "src/main/java/services".to_string();
                structures.controller_folder = "src/main/java/controllers".to_string();
                structures.repository_folder = "src/main/java/repositories".to_string();
                structures.test_folder = "src/test/java".to_string();
                structures.migration_folder = "src/main/resources/db/migration".to_string();
                structures.config_folder = "src/main/java/config".to_string();
                structures.utils_folder = "src/main/java/utils".to_string();
            }
            _ => {
                // Generic defaults
                structures.entity_folder = "src/entities".to_string();
                structures.service_folder = "src/services".to_string();
                structures.controller_folder = "src/controllers".to_string();
                structures.repository_folder = "src/repositories".to_string();
            }
        }

        structures
    }

    /// Get minimal default coding standards
    pub fn default_coding_standards(language: &str) -> CodingStandards {
        let mut standards = CodingStandards::default();
        standards.language = language.to_string();

        // Add minimal quality rules
        standards.quality_rules = vec![
            "Use consistent naming conventions".to_string(),
            "Keep functions small and focused".to_string(),
            "Add comments for complex logic".to_string(),
            "Avoid deeply nested code".to_string(),
        ];

        // Add minimal security rules
        standards.security_rules = vec![
            "Validate all inputs".to_string(),
            "Use parameterized queries".to_string(),
            "Never hardcode secrets".to_string(),
            "Use HTTPS for external communication".to_string(),
        ];

        // Add minimal API design rules
        standards.api_design_rules = vec![
            "Use consistent HTTP methods".to_string(),
            "Return appropriate status codes".to_string(),
            "Document all endpoints".to_string(),
            "Version your APIs".to_string(),
        ];

        standards
    }

    /// Get minimal default template conventions
    pub fn default_template_conventions() -> TemplateConventions {
        TemplateConventions {
            placeholder_prefix: "{{".to_string(),
            placeholder_suffix: "}}".to_string(),
            template_extensions: vec![
                "template.ts".to_string(),
                "template.py".to_string(),
                "template.rs".to_string(),
                "template.kt".to_string(),
                "template.go".to_string(),
                "template.java".to_string(),
            ],
            template_directories: vec!["templates".to_string()],
            usage_rules: vec![
                "Use {{name}} for component names".to_string(),
                "Use {{type}} for type names".to_string(),
                "Use {{description}} for documentation".to_string(),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_typescript_conventions() {
        let conventions = FallbackProvider::default_naming_conventions("typescript");
        assert_eq!(conventions.language, "typescript");
        assert_eq!(conventions.entity_file_pattern, "{name}.entity.ts");
        assert_eq!(conventions.variable_case, "camelCase");
    }

    #[test]
    fn test_default_python_conventions() {
        let conventions = FallbackProvider::default_naming_conventions("python");
        assert_eq!(conventions.language, "python");
        assert_eq!(conventions.entity_file_pattern, "{name}_entity.py");
        assert_eq!(conventions.variable_case, "snake_case");
    }

    #[test]
    fn test_default_folder_structures() {
        let structures = FallbackProvider::default_folder_structures("typescript", None);
        assert_eq!(structures.language, "typescript");
        assert_eq!(structures.entity_folder, "src/entities");
    }

    #[test]
    fn test_default_coding_standards() {
        let standards = FallbackProvider::default_coding_standards("typescript");
        assert_eq!(standards.language, "typescript");
        assert!(!standards.quality_rules.is_empty());
        assert!(!standards.security_rules.is_empty());
    }
}
