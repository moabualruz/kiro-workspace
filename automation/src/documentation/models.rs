use serde::{Deserialize, Serialize};

/// Information extracted for README generation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadmeInfo {
    /// Project name
    pub project_name: String,
    /// Project description
    pub description: String,
    /// List of features
    pub features: Vec<String>,
    /// Installation steps
    pub installation_steps: Vec<String>,
    /// Code examples
    pub examples: Vec<CodeExample>,
}

impl ReadmeInfo {
    /// Create a new README info
    pub fn new(project_name: String, description: String) -> Self {
        Self {
            project_name,
            description,
            features: Vec::new(),
            installation_steps: Vec::new(),
            examples: Vec::new(),
        }
    }

    /// Validate the README info
    pub fn validate(&self) -> Result<(), String> {
        if self.project_name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }
        if self.description.is_empty() {
            return Err("Description cannot be empty".to_string());
        }
        if self.installation_steps.is_empty() {
            return Err("Installation steps cannot be empty".to_string());
        }
        if self.examples.len() < 3 {
            return Err("At least 3 examples are required".to_string());
        }
        Ok(())
    }
}

/// CLI command information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CliCommand {
    /// Command name
    pub name: String,
    /// Command description
    pub description: String,
    /// Command purpose
    pub purpose: String,
    /// Command options
    pub options: Vec<CommandOption>,
    /// Usage examples
    pub examples: Vec<CodeExample>,
    /// Command category
    pub category: String,
}

impl CliCommand {
    /// Create a new CLI command
    pub fn new(name: String, description: String, category: String) -> Self {
        Self {
            name,
            description,
            purpose: String::new(),
            options: Vec::new(),
            examples: Vec::new(),
            category,
        }
    }

    /// Validate the CLI command
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Command name cannot be empty".to_string());
        }
        if self.description.is_empty() {
            return Err("Command description cannot be empty".to_string());
        }
        if self.examples.is_empty() {
            return Err("At least one example is required".to_string());
        }
        Ok(())
    }
}

/// CLI command option
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOption {
    /// Option name
    pub name: String,
    /// Short flag (e.g., "-v")
    pub short_flag: Option<String>,
    /// Long flag (e.g., "--verbose")
    pub long_flag: String,
    /// Option description
    pub description: String,
    /// Value type
    pub value_type: String,
    /// Whether the option is required
    pub required: bool,
    /// Default value
    pub default_value: Option<String>,
}

impl CommandOption {
    /// Create a new command option
    pub fn new(name: String, long_flag: String, description: String) -> Self {
        Self {
            name,
            short_flag: None,
            long_flag,
            description,
            value_type: "string".to_string(),
            required: false,
            default_value: None,
        }
    }
}

/// Architecture information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchitectureInfo {
    /// System design description
    pub design_description: String,
    /// Components
    pub components: Vec<Component>,
    /// Component relationships
    pub relationships: Vec<Relationship>,
    /// Design decisions
    pub design_decisions: Vec<DesignDecision>,
}

impl ArchitectureInfo {
    /// Create a new architecture info
    pub fn new(design_description: String) -> Self {
        Self {
            design_description,
            components: Vec::new(),
            relationships: Vec::new(),
            design_decisions: Vec::new(),
        }
    }

    /// Validate the architecture info
    pub fn validate(&self) -> Result<(), String> {
        if self.design_description.is_empty() {
            return Err("Design description cannot be empty".to_string());
        }
        if self.components.is_empty() {
            return Err("At least one component is required".to_string());
        }
        Ok(())
    }
}

/// Architecture component
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Component {
    /// Component name
    pub name: String,
    /// Component description
    pub description: String,
    /// Component responsibility
    pub responsibility: String,
    /// Component dependencies
    pub dependencies: Vec<String>,
    /// Public interfaces
    pub public_interfaces: Vec<String>,
}

impl Component {
    /// Create a new component
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            responsibility: String::new(),
            dependencies: Vec::new(),
            public_interfaces: Vec::new(),
        }
    }
}

/// Relationship between components
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    /// Source component
    pub source: String,
    /// Target component
    pub target: String,
    /// Relationship type
    pub relationship_type: String,
}

/// Design decision
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignDecision {
    /// Decision title
    pub title: String,
    /// Decision rationale
    pub rationale: String,
}

/// API item (function, struct, trait, enum)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiItem {
    /// Item name
    pub name: String,
    /// Item type
    pub item_type: ApiItemType,
    /// Item description
    pub description: String,
    /// Function/type signature
    pub signature: String,
    /// Parameters
    pub parameters: Vec<Parameter>,
    /// Return type
    pub return_type: String,
    /// Usage examples
    pub examples: Vec<CodeExample>,
}

impl ApiItem {
    /// Create a new API item
    pub fn new(name: String, item_type: ApiItemType, signature: String) -> Self {
        Self {
            name,
            item_type,
            description: String::new(),
            signature,
            parameters: Vec::new(),
            return_type: String::new(),
            examples: Vec::new(),
        }
    }

    /// Validate the API item
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("API item name cannot be empty".to_string());
        }
        if self.signature.is_empty() {
            return Err("API item signature cannot be empty".to_string());
        }
        Ok(())
    }
}

/// API item type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ApiItemType {
    /// Function
    Function,
    /// Struct
    Struct,
    /// Trait
    Trait,
    /// Enum
    Enum,
}

impl std::fmt::Display for ApiItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiItemType::Function => write!(f, "Function"),
            ApiItemType::Struct => write!(f, "Struct"),
            ApiItemType::Trait => write!(f, "Trait"),
            ApiItemType::Enum => write!(f, "Enum"),
        }
    }
}

/// Function parameter
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Parameter name
    pub name: String,
    /// Parameter type
    pub param_type: String,
    /// Parameter description
    pub description: String,
    /// Whether the parameter is required
    pub required: bool,
}

impl Parameter {
    /// Create a new parameter
    pub fn new(name: String, param_type: String) -> Self {
        Self {
            name,
            param_type,
            description: String::new(),
            required: true,
        }
    }
}

/// Code example
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeExample {
    /// Example title
    pub title: String,
    /// Example code
    pub code: String,
    /// Programming language
    pub language: String,
    /// Expected output
    pub expected_output: Option<String>,
}

impl CodeExample {
    /// Create a new code example
    pub fn new(title: String, code: String, language: String) -> Self {
        Self {
            title,
            code,
            language,
            expected_output: None,
        }
    }
}

/// Extracted metadata from codebase
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractedMetadata {
    /// README information
    pub readme_info: Option<ReadmeInfo>,
    /// CLI commands
    pub cli_commands: Vec<CliCommand>,
    /// Architecture information
    pub architecture_info: Option<ArchitectureInfo>,
    /// API items
    pub api_items: Vec<ApiItem>,
}

impl ExtractedMetadata {
    /// Create a new extracted metadata
    pub fn new() -> Self {
        Self {
            readme_info: None,
            cli_commands: Vec::new(),
            architecture_info: None,
            api_items: Vec::new(),
        }
    }
}

impl Default for ExtractedMetadata {
    fn default() -> Self {
        Self::new()
    }
}

/// Generation report
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenerationReport {
    /// Generated files
    pub generated_files: Vec<String>,
    /// Warnings
    pub warnings: Vec<String>,
    /// Errors
    pub errors: Vec<String>,
    /// Whether generation was successful
    pub success: bool,
    /// Generation time in milliseconds
    pub generation_time_ms: u64,
}

impl GenerationReport {
    /// Create a new generation report
    pub fn new() -> Self {
        Self {
            generated_files: Vec::new(),
            warnings: Vec::new(),
            errors: Vec::new(),
            success: true,
            generation_time_ms: 0,
        }
    }

    /// Add a generated file to the report
    pub fn add_file(&mut self, file_path: String) {
        self.generated_files.push(file_path);
    }

    /// Add a warning to the report
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    /// Add an error to the report
    pub fn add_error(&mut self, error: String) {
        self.errors.push(error);
        self.success = false;
    }

    /// Get a summary of the generation report
    pub fn summary(&self) -> String {
        format!(
            "Generated {} files in {}ms. {} warnings, {} errors.",
            self.generated_files.len(),
            self.generation_time_ms,
            self.warnings.len(),
            self.errors.len()
        )
    }
}

impl Default for GenerationReport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_readme_info_creation() {
        let readme = ReadmeInfo::new("test".to_string(), "description".to_string());
        assert_eq!(readme.project_name, "test");
        assert_eq!(readme.description, "description");
    }

    #[test]
    fn test_readme_info_validation_empty_name() {
        let readme = ReadmeInfo::new("".to_string(), "description".to_string());
        assert!(readme.validate().is_err());
    }

    #[test]
    fn test_cli_command_creation() {
        let cmd = CliCommand::new("test".to_string(), "desc".to_string(), "category".to_string());
        assert_eq!(cmd.name, "test");
        assert_eq!(cmd.description, "desc");
    }

    #[test]
    fn test_api_item_type_display() {
        assert_eq!(ApiItemType::Function.to_string(), "Function");
        assert_eq!(ApiItemType::Struct.to_string(), "Struct");
        assert_eq!(ApiItemType::Trait.to_string(), "Trait");
        assert_eq!(ApiItemType::Enum.to_string(), "Enum");
    }

    #[test]
    fn test_parameter_creation() {
        let param = Parameter::new("name".to_string(), "String".to_string());
        assert_eq!(param.name, "name");
        assert_eq!(param.param_type, "String");
        assert!(param.required);
    }

    #[test]
    fn test_code_example_creation() {
        let example = CodeExample::new(
            "example".to_string(),
            "fn main() {}".to_string(),
            "rust".to_string(),
        );
        assert_eq!(example.title, "example");
        assert_eq!(example.language, "rust");
    }

    #[test]
    fn test_extracted_metadata_default() {
        let metadata = ExtractedMetadata::default();
        assert!(metadata.readme_info.is_none());
        assert!(metadata.cli_commands.is_empty());
        assert!(metadata.architecture_info.is_none());
        assert!(metadata.api_items.is_empty());
    }

    #[test]
    fn test_generation_report_default() {
        let report = GenerationReport::default();
        assert!(report.generated_files.is_empty());
        assert!(report.warnings.is_empty());
        assert!(report.errors.is_empty());
    }

    #[test]
    fn test_readme_info_serialization_roundtrip() {
        let original = ReadmeInfo::new("test-project".to_string(), "A test project".to_string());
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: ReadmeInfo =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.project_name, deserialized.project_name);
        assert_eq!(original.description, deserialized.description);
    }

    #[test]
    fn test_cli_command_serialization_roundtrip() {
        let original = CliCommand::new(
            "test-cmd".to_string(),
            "Test command".to_string(),
            "testing".to_string(),
        );
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: CliCommand =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.description, deserialized.description);
        assert_eq!(original.category, deserialized.category);
    }

    #[test]
    fn test_command_option_serialization_roundtrip() {
        let original = CommandOption::new(
            "verbose".to_string(),
            "--verbose".to_string(),
            "Enable verbose output".to_string(),
        );
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: CommandOption =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.long_flag, deserialized.long_flag);
    }

    #[test]
    fn test_architecture_info_serialization_roundtrip() {
        let original = ArchitectureInfo::new("System design".to_string());
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: ArchitectureInfo =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.design_description, deserialized.design_description);
    }

    #[test]
    fn test_component_serialization_roundtrip() {
        let original = Component::new("Core".to_string(), "Core component".to_string());
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: Component =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.description, deserialized.description);
    }

    #[test]
    fn test_api_item_serialization_roundtrip() {
        let original = ApiItem::new(
            "process".to_string(),
            ApiItemType::Function,
            "fn process() -> Result<()>".to_string(),
        );
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: ApiItem =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.item_type, deserialized.item_type);
        assert_eq!(original.signature, deserialized.signature);
    }

    #[test]
    fn test_parameter_serialization_roundtrip() {
        let original = Parameter::new("input".to_string(), "String".to_string());
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: Parameter =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.param_type, deserialized.param_type);
    }

    #[test]
    fn test_code_example_serialization_roundtrip() {
        let original = CodeExample::new(
            "Basic example".to_string(),
            "fn main() { println!(\"Hello\"); }".to_string(),
            "rust".to_string(),
        );
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: CodeExample =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.title, deserialized.title);
        assert_eq!(original.code, deserialized.code);
        assert_eq!(original.language, deserialized.language);
    }

    #[test]
    fn test_extracted_metadata_serialization_roundtrip() {
        let original = ExtractedMetadata::new();
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: ExtractedMetadata =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert!(deserialized.readme_info.is_none());
        assert!(deserialized.cli_commands.is_empty());
    }

    #[test]
    fn test_generation_report_serialization_roundtrip() {
        let mut original = GenerationReport::new();
        original.generated_files.push("README.md".to_string());
        original.warnings.push("Warning 1".to_string());
        let json = serde_json::to_string(&original).expect("Failed to serialize");
        let deserialized: GenerationReport =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(original.generated_files, deserialized.generated_files);
        assert_eq!(original.warnings, deserialized.warnings);
    }
}
