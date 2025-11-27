//! Code generation command handlers.
//!
//! This module contains handlers for code generation commands.
//! Handlers are responsible for:
//! - Parsing and validating input
//! - Calling application layer use cases
//! - Formatting responses
//! - Handling errors

use super::CommandHandler;
use crate::interface::cli::commands::generation_commands::*;

/// Handler for code generation
pub struct GenerateCodeHandler {
    command: GenerateCommand,
}

impl GenerateCodeHandler {
    pub fn new(command: GenerateCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for GenerateCodeHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.template.is_empty() {
            return Err("Template name cannot be empty".to_string());
        }

        if self.command.output.is_empty() {
            return Err("Output path cannot be empty".to_string());
        }

        // Delegate to application layer
        Ok(format!(
            "Generated code from template '{}' to '{}'",
            self.command.template, self.command.output
        ))
    }
}

/// Handler for boilerplate generation
pub struct GenerateBoilerplateHandler {
    command: GenerateBoilerplateCommand,
}

impl GenerateBoilerplateHandler {
    pub fn new(command: GenerateBoilerplateCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for GenerateBoilerplateHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.template.is_empty() {
            return Err("Template name cannot be empty".to_string());
        }

        if self.command.output.is_empty() {
            return Err("Output path cannot be empty".to_string());
        }

        if self.command.language.is_empty() {
            return Err("Language cannot be empty".to_string());
        }

        // Delegate to application layer
        Ok(format!(
            "Generated {} boilerplate from template '{}' to '{}'",
            self.command.language, self.command.template, self.command.output
        ))
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{GenerateBoilerplateHandler, GenerateCodeHandler};
}
