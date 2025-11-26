//! Code generation CLI commands.
//!
//! This module contains CLI command definitions for code generation operations.
//! Commands in this module delegate to the application layer for actual execution.

use super::CliCommand;

/// Code generation command
pub struct GenerateCommand {
    pub template: String,
    pub output: String,
    pub context: Vec<(String, String)>,
}

impl CliCommand for GenerateCommand {
    fn name(&self) -> &str {
        "code"
    }

    fn description(&self) -> &str {
        "Generate code from templates"
    }

    fn help(&self) -> &str {
        "Generate code from a template\n\nUsage: wst generate code --template <name> --output <path> [--context <key=value>]..."
    }
}

/// Boilerplate generation command
pub struct GenerateBoilerplateCommand {
    pub template: String,
    pub output: String,
    pub language: String,
}

impl CliCommand for GenerateBoilerplateCommand {
    fn name(&self) -> &str {
        "boilerplate"
    }

    fn description(&self) -> &str {
        "Generate boilerplate project"
    }

    fn help(&self) -> &str {
        "Generate a boilerplate project\n\nUsage: wst generate boilerplate --template <name> --output <path> --language <lang>"
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{GenerateCommand, GenerateBoilerplateCommand};
}
