//! Workflow Definition Loader
//!
//! Loads and validates workflow definitions from various file formats (JSON, YAML).

use super::models::{InputPrompt, InputType, ValidationRules, Constraints};
use super::orchestrator::{InteractiveWorkflowDefinition, WorkflowStep};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Errors that can occur during workflow definition loading
#[derive(Debug, Clone)]
pub enum LoaderError {
    /// File not found
    FileNotFound(String),
    /// Failed to read file
    ReadError(String),
    /// Invalid JSON format
    InvalidJson(String),
    /// Invalid YAML format
    InvalidYaml(String),
    /// Missing required field
    MissingField(String),
    /// Invalid field value
    InvalidField { field: String, reason: String },
    /// Validation failed
    ValidationFailed(String),
}

impl std::fmt::Display for LoaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoaderError::FileNotFound(path) => write!(f, "File not found: {}", path),
            LoaderError::ReadError(msg) => write!(f, "Failed to read file: {}", msg),
            LoaderError::InvalidJson(msg) => write!(f, "Invalid JSON: {}", msg),
            LoaderError::InvalidYaml(msg) => write!(f, "Invalid YAML: {}", msg),
            LoaderError::MissingField(field) => write!(f, "Missing required field: {}", field),
            LoaderError::InvalidField { field, reason } => {
                write!(f, "Invalid field '{}': {}", field, reason)
            }
            LoaderError::ValidationFailed(msg) => write!(f, "Validation failed: {}", msg),
        }
    }
}

impl std::error::Error for LoaderError {}

/// Loads workflow definitions from files
pub struct WorkflowDefinitionLoader;

impl WorkflowDefinitionLoader {
    /// Load a workflow definition from a file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<InteractiveWorkflowDefinition, LoaderError> {
        let path = path.as_ref();

        // Check if file exists
        if !path.exists() {
            return Err(LoaderError::FileNotFound(
                path.to_string_lossy().to_string(),
            ));
        }

        // Read file contents
        let contents = fs::read_to_string(path)
            .map_err(|e| LoaderError::ReadError(e.to_string()))?;

        // Determine format based on file extension
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "json" => Self::load_from_json(&contents),
            "yaml" | "yml" => Self::load_from_yaml(&contents),
            _ => Err(LoaderError::InvalidField {
                field: "file_extension".to_string(),
                reason: format!("Unsupported file format: {}", extension),
            }),
        }
    }

    /// Load a workflow definition from JSON string
    pub fn load_from_json(json_str: &str) -> Result<InteractiveWorkflowDefinition, LoaderError> {
        let json: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| LoaderError::InvalidJson(e.to_string()))?;

        Self::parse_workflow_definition(&json)
    }

    /// Load a workflow definition from YAML string
    pub fn load_from_yaml(yaml_str: &str) -> Result<InteractiveWorkflowDefinition, LoaderError> {
        let yaml: serde_json::Value = serde_yaml::from_str(yaml_str)
            .map_err(|e| LoaderError::InvalidYaml(e.to_string()))?;

        Self::parse_workflow_definition(&yaml)
    }

    /// Parse a workflow definition from a JSON value
    fn parse_workflow_definition(value: &serde_json::Value) -> Result<InteractiveWorkflowDefinition, LoaderError> {
        let obj = value.as_object()
            .ok_or_else(|| LoaderError::InvalidField {
                field: "root".to_string(),
                reason: "Expected object".to_string(),
            })?;

        // Extract required fields
        let id = obj
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("id".to_string()))?
            .to_string();

        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("name".to_string()))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("description".to_string()))?
            .to_string();

        let mut definition = InteractiveWorkflowDefinition::new(id, name, description);

        // Parse input prompts
        if let Some(prompts) = obj.get("input_prompts").and_then(|v| v.as_array()) {
            for prompt_value in prompts {
                let prompt = Self::parse_input_prompt(prompt_value)?;
                definition = definition.add_input_prompt(prompt);
            }
        }

        // Parse steps
        let steps = obj
            .get("steps")
            .and_then(|v| v.as_array())
            .ok_or_else(|| LoaderError::MissingField("steps".to_string()))?;

        for step_value in steps {
            let step = Self::parse_workflow_step(step_value)?;
            definition = definition.add_step(step);
        }

        // Validate the definition
        definition.validate()
            .map_err(|e| LoaderError::ValidationFailed(e))?;

        Ok(definition)
    }

    /// Parse an input prompt from a JSON value
    fn parse_input_prompt(value: &serde_json::Value) -> Result<InputPrompt, LoaderError> {
        let obj = value.as_object()
            .ok_or_else(|| LoaderError::InvalidField {
                field: "input_prompt".to_string(),
                reason: "Expected object".to_string(),
            })?;

        let field_name = obj
            .get("field_name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("field_name".to_string()))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("description".to_string()))?
            .to_string();

        let format = obj
            .get("format")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("format".to_string()))?
            .to_string();

        // Parse input type
        let input_type_str = obj
            .get("input_type")
            .and_then(|v| v.as_str())
            .unwrap_or("text");

        let input_type = Self::parse_input_type(input_type_str, obj)?;

        // Parse validation rules
        let validation_rules = Self::parse_validation_rules(&input_type, obj)?;

        let mut prompt = InputPrompt::new(field_name, description, format, validation_rules);

        // Parse optional fields
        if let Some(is_optional) = obj.get("is_optional").and_then(|v| v.as_bool()) {
            if is_optional {
                prompt = prompt.optional();
            }
        }

        if let Some(default) = obj.get("default_value").and_then(|v| v.as_str()) {
            prompt = prompt.with_default(default.to_string());
        }

        if let Some(help) = obj.get("help_text").and_then(|v| v.as_str()) {
            prompt = prompt.with_help(help.to_string());
        }

        Ok(prompt)
    }

    /// Parse an input type from a string
    fn parse_input_type(type_str: &str, obj: &serde_json::Map<String, serde_json::Value>) -> Result<InputType, LoaderError> {
        match type_str {
            "text" => Ok(InputType::Text),
            "number" => Ok(InputType::Number),
            "path" => Ok(InputType::Path),
            "email" => Ok(InputType::Email),
            "url" => Ok(InputType::Url),
            "choice" => {
                let choices = obj
                    .get("choices")
                    .and_then(|v| v.as_array())
                    .ok_or_else(|| LoaderError::MissingField("choices".to_string()))?
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                Ok(InputType::Choice(choices))
            }
            _ => Err(LoaderError::InvalidField {
                field: "input_type".to_string(),
                reason: format!("Unknown input type: {}", type_str),
            }),
        }
    }

    /// Parse validation rules from a JSON object
    fn parse_validation_rules(input_type: &InputType, obj: &serde_json::Map<String, serde_json::Value>) -> Result<ValidationRules, LoaderError> {
        let mut rules = ValidationRules::new(input_type.clone());

        // Parse constraints
        let mut constraints = Constraints::default();

        if let Some(min_length) = obj.get("min_length").and_then(|v| v.as_u64()) {
            constraints.min_length = Some(min_length as usize);
        }

        if let Some(max_length) = obj.get("max_length").and_then(|v| v.as_u64()) {
            constraints.max_length = Some(max_length as usize);
        }

        if let Some(pattern) = obj.get("pattern").and_then(|v| v.as_str()) {
            constraints.pattern = Some(pattern.to_string());
        }

        if let Some(allowed) = obj.get("allowed_values").and_then(|v| v.as_array()) {
            let values: Vec<String> = allowed
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            if !values.is_empty() {
                constraints.allowed_values = Some(values);
            }
        }

        rules.constraints = constraints;

        if let Some(format_desc) = obj.get("format_description").and_then(|v| v.as_str()) {
            rules = rules.with_format_description(format_desc.to_string());
        }

        Ok(rules)
    }

    /// Parse a workflow step from a JSON value
    fn parse_workflow_step(value: &serde_json::Value) -> Result<WorkflowStep, LoaderError> {
        let obj = value.as_object()
            .ok_or_else(|| LoaderError::InvalidField {
                field: "step".to_string(),
                reason: "Expected object".to_string(),
            })?;

        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("step.name".to_string()))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("step.description".to_string()))?
            .to_string();

        let action = obj
            .get("action")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoaderError::MissingField("step.action".to_string()))?
            .to_string();

        let timeout = obj
            .get("timeout_secs")
            .and_then(|v| v.as_u64())
            .map(|secs| Duration::from_secs(secs));

        Ok(WorkflowStep {
            name,
            description,
            action,
            timeout,
        })
    }
}
