//! Configuration types for structure validation

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::infrastructure::structure_validation::error::{
    StructureValidationError, StructureValidationResult,
};

/// Language type for project
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Rust
    Rust,
    /// TypeScript
    TypeScript,
    /// Python
    Python,
    /// Go
    Go,
    /// Java
    Java,
    /// Kotlin
    Kotlin,
    /// PHP
    Php,
    /// Dart
    Dart,
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rust => write!(f, "rust"),
            Self::TypeScript => write!(f, "typescript"),
            Self::Python => write!(f, "python"),
            Self::Go => write!(f, "go"),
            Self::Java => write!(f, "java"),
            Self::Kotlin => write!(f, "kotlin"),
            Self::Php => write!(f, "php"),
            Self::Dart => write!(f, "dart"),
        }
    }
}

impl std::str::FromStr for Language {
    type Err = StructureValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "rust" => Ok(Self::Rust),
            "typescript" | "ts" => Ok(Self::TypeScript),
            "python" | "py" => Ok(Self::Python),
            "go" => Ok(Self::Go),
            "java" => Ok(Self::Java),
            "kotlin" | "kt" => Ok(Self::Kotlin),
            "php" => Ok(Self::Php),
            "dart" => Ok(Self::Dart),
            _ => Err(StructureValidationError::configuration_with_suggestion(
                format!("Unknown language: {}", s),
                "Supported languages: rust, typescript, python, go, java, kotlin, php, dart",
            )),
        }
    }
}

/// Workspace structure configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    /// Language of the project
    pub language: Language,
    /// Framework (optional)
    pub framework: Option<String>,
    /// Required directories
    pub required_directories: Vec<String>,
}

impl WorkspaceConfig {
    /// Create a new workspace configuration
    pub fn new(language: Language) -> Self {
        Self {
            language,
            framework: None,
            required_directories: Self::default_directories_for_language(language),
        }
    }

    /// Get default directories for a language
    fn default_directories_for_language(language: Language) -> Vec<String> {
        match language {
            Language::Rust => vec![
                "src".to_string(),
                "tests".to_string(),
                "benches".to_string(),
                "docs".to_string(),
            ],
            Language::TypeScript => vec![
                "src".to_string(),
                "tests".to_string(),
                "docs".to_string(),
            ],
            Language::Python => vec![
                "src".to_string(),
                "tests".to_string(),
                "docs".to_string(),
            ],
            Language::Go => vec![
                "cmd".to_string(),
                "pkg".to_string(),
                "internal".to_string(),
                "test".to_string(),
            ],
            Language::Java | Language::Kotlin => vec![
                "src/main".to_string(),
                "src/test".to_string(),
                "docs".to_string(),
            ],
            Language::Php => vec![
                "src".to_string(),
                "tests".to_string(),
                "docs".to_string(),
            ],
            Language::Dart => vec![
                "lib".to_string(),
                "test".to_string(),
                "docs".to_string(),
            ],
        }
    }
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self::new(Language::Rust)
    }
}

/// Test file configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    /// Test file patterns by language
    pub patterns: HashMap<String, Vec<String>>,
    /// Expected test directory
    pub expected_directory: String,
}

impl TestConfig {
    /// Create a new test configuration
    pub fn new() -> Self {
        let mut patterns = HashMap::new();

        patterns.insert(
            "typescript".to_string(),
            vec![
                "*.test.ts".to_string(),
                "*.spec.ts".to_string(),
                "*.test.js".to_string(),
                "*.spec.js".to_string(),
            ],
        );

        patterns.insert(
            "python".to_string(),
            vec!["test_*.py".to_string(), "*_test.py".to_string()],
        );

        patterns.insert(
            "rust".to_string(),
            vec!["*_test.rs".to_string(), "tests/**/*.rs".to_string()],
        );

        patterns.insert(
            "go".to_string(),
            vec!["*_test.go".to_string()],
        );

        patterns.insert(
            "java".to_string(),
            vec!["*Test.java".to_string()],
        );

        patterns.insert(
            "kotlin".to_string(),
            vec!["*Test.kt".to_string()],
        );

        patterns.insert(
            "php".to_string(),
            vec!["*Test.php".to_string(), "test_*.php".to_string()],
        );

        patterns.insert(
            "dart".to_string(),
            vec!["*_test.dart".to_string()],
        );

        Self {
            patterns,
            expected_directory: "tests".to_string(),
        }
    }

    /// Get patterns for a language
    pub fn patterns_for_language(&self, language: &Language) -> Vec<String> {
        self.patterns
            .get(&language.to_string())
            .cloned()
            .unwrap_or_default()
    }
}

impl Default for TestConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Documentation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationConfig {
    /// Required documentation files
    pub required_files: Vec<String>,
}

impl DocumentationConfig {
    /// Create a new documentation configuration
    pub fn new() -> Self {
        Self {
            required_files: vec![
                "README.md".to_string(),
                "CONTRIBUTING.md".to_string(),
                "CHANGELOG.md".to_string(),
            ],
        }
    }
}

impl Default for DocumentationConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Import validation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportConfig {
    /// Enable import validation
    pub enabled: bool,
    /// Allowed circular imports (exceptions)
    pub allowed_circular: Vec<String>,
}

impl ImportConfig {
    /// Create a new import configuration
    pub fn new() -> Self {
        Self {
            enabled: true,
            allowed_circular: Vec::new(),
        }
    }
}

impl Default for ImportConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Complete structure validation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructureValidationConfig {
    /// Workspace configuration
    pub workspace: WorkspaceConfig,
    /// Test configuration
    pub tests: TestConfig,
    /// Documentation configuration
    pub documentation: DocumentationConfig,
    /// Import configuration
    pub imports: ImportConfig,
}

impl StructureValidationConfig {
    /// Create a new configuration with default values
    pub fn new(language: Language) -> Self {
        Self {
            workspace: WorkspaceConfig::new(language),
            tests: TestConfig::new(),
            documentation: DocumentationConfig::new(),
            imports: ImportConfig::new(),
        }
    }

    /// Load configuration from a YAML file
    pub fn from_yaml_file(path: impl AsRef<Path>) -> StructureValidationResult<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|e| {
            StructureValidationError::file_system_with_suggestion(
                path,
                format!("Failed to read configuration file: {}", e),
                "Ensure the file exists and is readable",
            )
        })?;

        serde_yaml::from_str(&content).map_err(|e| {
            StructureValidationError::configuration_with_suggestion(
                format!("Failed to parse YAML configuration: {}", e),
                "Check the YAML syntax and structure",
            )
        })
    }

    /// Load configuration from a JSON file
    pub fn from_json_file(path: impl AsRef<Path>) -> StructureValidationResult<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|e| {
            StructureValidationError::file_system_with_suggestion(
                path,
                format!("Failed to read configuration file: {}", e),
                "Ensure the file exists and is readable",
            )
        })?;

        serde_json::from_str(&content).map_err(|e| {
            StructureValidationError::configuration_with_suggestion(
                format!("Failed to parse JSON configuration: {}", e),
                "Check the JSON syntax and structure",
            )
        })
    }

    /// Validate the configuration
    pub fn validate(&self) -> StructureValidationResult<()> {
        if self.workspace.required_directories.is_empty() {
            return Err(StructureValidationError::configuration_with_suggestion(
                "No required directories specified",
                "Add at least one required directory to the workspace configuration",
            ));
        }

        Ok(())
    }
}

impl Default for StructureValidationConfig {
    fn default() -> Self {
        Self::new(Language::Rust)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_parsing() {
        assert_eq!("rust".parse::<Language>().unwrap(), Language::Rust);
        assert_eq!("typescript".parse::<Language>().unwrap(), Language::TypeScript);
        assert_eq!("python".parse::<Language>().unwrap(), Language::Python);
    }

    #[test]
    fn test_workspace_config_defaults() {
        let config = WorkspaceConfig::new(Language::Rust);
        assert!(!config.required_directories.is_empty());
        assert!(config.required_directories.contains(&"src".to_string()));
    }

    #[test]
    fn test_test_config_patterns() {
        let config = TestConfig::new();
        let patterns = config.patterns_for_language(&Language::Rust);
        assert!(!patterns.is_empty());
    }

    #[test]
    fn test_structure_validation_config_validation() {
        let config = StructureValidationConfig::default();
        assert!(config.validate().is_ok());
    }
}
