//! Code generation command types.

use super::Command;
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
}

impl Command for GenerateCodeCommand {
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
}

impl Command for ScaffoldProjectCommand {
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
        Self { project_id, code_path }
    }
}

impl Command for ValidateGeneratedCodeCommand {
    fn command_type(&self) -> &'static str {
        "ValidateGeneratedCode"
    }
}
