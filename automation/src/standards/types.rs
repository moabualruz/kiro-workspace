use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Naming conventions for a specific language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamingConventions {
    pub language: String,
    pub entity_file_pattern: String,
    pub service_file_pattern: String,
    pub controller_file_pattern: String,
    pub repository_file_pattern: String,
    pub test_file_pattern: String,
    pub migration_file_pattern: String,
    pub variable_case: String,
    pub function_case: String,
    pub class_case: String,
    pub constant_case: String,
    pub file_extensions: Vec<String>,
    pub custom_patterns: HashMap<String, String>,
}

impl Default for NamingConventions {
    fn default() -> Self {
        Self {
            language: "unknown".to_string(),
            entity_file_pattern: "{name}.entity.{ext}".to_string(),
            service_file_pattern: "{name}.service.{ext}".to_string(),
            controller_file_pattern: "{name}.controller.{ext}".to_string(),
            repository_file_pattern: "{name}.repository.{ext}".to_string(),
            test_file_pattern: "{name}.test.{ext}".to_string(),
            migration_file_pattern: "{timestamp}_{description}.{ext}".to_string(),
            variable_case: "camelCase".to_string(),
            function_case: "camelCase".to_string(),
            class_case: "PascalCase".to_string(),
            constant_case: "SCREAMING_SNAKE_CASE".to_string(),
            file_extensions: vec!["ts".to_string()],
            custom_patterns: HashMap::new(),
        }
    }
}

/// Folder structure patterns for a specific language/framework
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderStructures {
    pub language: String,
    pub framework: Option<String>,
    pub root_folders: HashMap<String, FolderInfo>,
    pub entity_folder: String,
    pub service_folder: String,
    pub controller_folder: String,
    pub repository_folder: String,
    pub test_folder: String,
    pub migration_folder: String,
    pub config_folder: String,
    pub utils_folder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderInfo {
    pub path: String,
    pub purpose: String,
    pub naming_convention: String,
}

impl Default for FolderStructures {
    fn default() -> Self {
        let mut root_folders = HashMap::new();
        root_folders.insert(
            "src".to_string(),
            FolderInfo {
                path: "src".to_string(),
                purpose: "Source code".to_string(),
                naming_convention: "kebab-case".to_string(),
            },
        );
        root_folders.insert(
            "tests".to_string(),
            FolderInfo {
                path: "tests".to_string(),
                purpose: "Test files".to_string(),
                naming_convention: "kebab-case".to_string(),
            },
        );

        Self {
            language: "unknown".to_string(),
            framework: None,
            root_folders,
            entity_folder: "src/entities".to_string(),
            service_folder: "src/services".to_string(),
            controller_folder: "src/controllers".to_string(),
            repository_folder: "src/repositories".to_string(),
            test_folder: "tests".to_string(),
            migration_folder: "migrations".to_string(),
            config_folder: "src/config".to_string(),
            utils_folder: "src/utils".to_string(),
        }
    }
}

/// Coding standards for a specific language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodingStandards {
    pub language: String,
    pub formatting_rules: HashMap<String, String>,
    pub quality_rules: Vec<String>,
    pub security_rules: Vec<String>,
    pub api_design_rules: Vec<String>,
    pub testing_rules: Vec<String>,
    pub documentation_rules: Vec<String>,
    pub performance_rules: Vec<String>,
}

impl Default for CodingStandards {
    fn default() -> Self {
        Self {
            language: "unknown".to_string(),
            formatting_rules: HashMap::new(),
            quality_rules: vec![],
            security_rules: vec![],
            api_design_rules: vec![],
            testing_rules: vec![],
            documentation_rules: vec![],
            performance_rules: vec![],
        }
    }
}

/// Template conventions and patterns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateConventions {
    pub placeholder_prefix: String,
    pub placeholder_suffix: String,
    pub template_extensions: Vec<String>,
    pub template_directories: Vec<String>,
    pub usage_rules: Vec<String>,
}

impl Default for TemplateConventions {
    fn default() -> Self {
        Self {
            placeholder_prefix: "{{".to_string(),
            placeholder_suffix: "}}".to_string(),
            template_extensions: vec!["template.ts".to_string(), "template.py".to_string()],
            template_directories: vec!["templates".to_string()],
            usage_rules: vec![],
        }
    }
}

/// Standards file metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsMetadata {
    pub version: String,
    pub compatible_with: String,
    pub last_updated: String,
    pub file_path: String,
}

/// Conflict between standards
#[derive(Debug, Clone)]
pub struct StandardsConflict {
    pub component: String,
    pub source1: String,
    pub rule1: String,
    pub source2: String,
    pub rule2: String,
    pub severity: ConflictSeverity,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictSeverity {
    Warning,
    Error,
}
