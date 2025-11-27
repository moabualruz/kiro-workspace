//! Code generation command types.

use super::Command;
use crate::application::errors::CommandError;
use crate::application::validation::CommandValidator;
use std::collections::HashMap;
use std::path::PathBuf;

/// Command to generate code from a template.
#[derive(Debug, Clone)]
pub struct GenerateCodeCommand {
    pub project_id: String,
    pub template_name: String,
    pub context: HashMap<String, String>,
    pub output_path: PathBuf,
}

impl GenerateCodeCommand {
    /// Creates a new GenerateCodeCommand.
    pub fn new(
        project_id: String,
        template_name: String,
        context: HashMap<String, String>,
        output_path: PathBuf,
    ) -> Self {
        Self {
            project_id,
            template_name,
            context,
            output_path,
        }
    }

    /// Creates a new GenerateCodeCommand from borrowed data.
    pub fn from_borrowed(
        project_id: &str,
        template_name: &str,
        context: HashMap<String, String>,
        output_path: PathBuf,
    ) -> Self {
        Self {
            project_id: project_id.to_string(),
            template_name: template_name.to_string(),
            context,
            output_path,
        }
    }
}

impl Command for GenerateCodeCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "GenerateCode"
    }
}

/// Command to scaffold a new project from a boilerplate.
#[derive(Debug, Clone)]
pub struct ScaffoldProjectCommand {
    pub project_name: String,
    pub boilerplate_name: String,
    pub destination: PathBuf,
    pub customizations: HashMap<String, String>,
}

impl ScaffoldProjectCommand {
    /// Creates a new ScaffoldProjectCommand.
    pub fn new(
        project_name: String,
        boilerplate_name: String,
        destination: PathBuf,
        customizations: HashMap<String, String>,
    ) -> Self {
        Self {
            project_name,
            boilerplate_name,
            destination,
            customizations,
        }
    }

    /// Creates a new ScaffoldProjectCommand from borrowed data.
    pub fn from_borrowed(
        project_name: &str,
        boilerplate_name: &str,
        destination: PathBuf,
        customizations: HashMap<String, String>,
    ) -> Self {
        Self {
            project_name: project_name.to_string(),
            boilerplate_name: boilerplate_name.to_string(),
            destination,
            customizations,
        }
    }
}

impl Command for ScaffoldProjectCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ScaffoldProject"
    }
}

/// Command to validate generated code.
#[derive(Debug, Clone)]
pub struct ValidateGeneratedCodeCommand {
    pub project_id: String,
    pub code_path: PathBuf,
}

impl ValidateGeneratedCodeCommand {
    /// Creates a new ValidateGeneratedCodeCommand.
    pub fn new(project_id: String, code_path: PathBuf) -> Self {
        Self {
            project_id,
            code_path,
        }
    }

    /// Creates a new ValidateGeneratedCodeCommand from borrowed data.
    pub fn from_borrowed(project_id: &str, code_path: PathBuf) -> Self {
        Self {
            project_id: project_id.to_string(),
            code_path,
        }
    }
}

impl Command for ValidateGeneratedCodeCommand {
    type Output = ();
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ValidateGeneratedCode"
    }
}

// Validation implementations

impl CommandValidator for GenerateCodeCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.template_name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Template name cannot be empty".to_string(),
            });
        }

        if self.output_path.as_os_str().is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Output path cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for ScaffoldProjectCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project name cannot be empty".to_string(),
            });
        }

        if self.project_name.len() > 255 {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project name must be at most 255 characters".to_string(),
            });
        }

        if self.boilerplate_name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Boilerplate name cannot be empty".to_string(),
            });
        }

        if self.destination.as_os_str().is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Destination path cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for ValidateGeneratedCodeCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.code_path.as_os_str().is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Code path cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}
