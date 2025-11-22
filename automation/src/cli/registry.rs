/// Command Registry Module
///
/// Provides the core command registry data structures and metadata storage
/// for all available CLI commands. Implements the command discovery system
/// required by REQ-F6-1-1.1 and REQ-F6-1-1.2.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Metadata about a single command option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionMetadata {
    /// Short flag (e.g., 'h' for -h)
    pub short: Option<char>,
    /// Long flag name (e.g., "help" for --help)
    pub long: String,
    /// Description of what this option does
    pub description: String,
    /// Whether this option is required
    pub required: bool,
    /// Type of value this option accepts
    pub value_type: OptionValueType,
    /// Default value if not provided
    pub default_value: Option<String>,
}

/// Types of values an option can accept
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OptionValueType {
    /// Boolean flag (no value)
    Flag,
    /// String value
    String,
    /// Integer value
    Integer,
    /// File path
    Path,
    /// One of several choices
    Choice(Vec<String>),
}

impl OptionValueType {
    /// Get a human-readable name for this value type
    pub fn as_str(&self) -> &str {
        match self {
            OptionValueType::Flag => "flag",
            OptionValueType::String => "string",
            OptionValueType::Integer => "integer",
            OptionValueType::Path => "path",
            OptionValueType::Choice(_) => "choice",
        }
    }
}

/// Metadata about a single command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandMetadata {
    /// Command name (e.g., "build", "test")
    pub name: String,
    /// Category this command belongs to (e.g., "Build", "Test")
    pub category: String,
    /// Brief one-line description
    pub description: String,
    /// Longer description (optional)
    pub long_description: Option<String>,
    /// Usage pattern (e.g., "build [OPTIONS] [TARGET]")
    pub usage: String,
    /// Examples of how to use this command
    pub examples: Vec<String>,
    /// Available options for this command
    pub options: Vec<OptionMetadata>,
}

impl CommandMetadata {
    /// Validate that the metadata is complete and valid
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Command name cannot be empty".to_string());
        }

        if self.category.is_empty() {
            return Err(format!("Command '{}' must have a category", self.name));
        }

        if self.description.is_empty() {
            return Err(format!(
                "Command '{}' must have a description",
                self.name
            ));
        }

        if self.usage.is_empty() {
            return Err(format!("Command '{}' must have a usage pattern", self.name));
        }

        // Validate options
        for option in &self.options {
            if option.long.is_empty() {
                return Err(format!(
                    "Option in command '{}' must have a long flag",
                    self.name
                ));
            }

            if option.description.is_empty() {
                return Err(format!(
                    "Option '--{}' in command '{}' must have a description",
                    option.long, self.name
                ));
            }
        }

        Ok(())
    }
}

/// Central registry for all available commands
pub struct CommandRegistry {
    commands: HashMap<String, CommandMetadata>,
}

impl CommandRegistry {
    /// Create a new empty command registry
    pub fn new() -> Self {
        CommandRegistry {
            commands: HashMap::new(),
        }
    }

    /// Register a new command in the registry
    pub fn register(&mut self, metadata: CommandMetadata) -> Result<(), String> {
        // Validate metadata before registering
        metadata.validate()?;

        // Check for duplicates
        if self.commands.contains_key(&metadata.name) {
            return Err(format!(
                "Command '{}' is already registered",
                metadata.name
            ));
        }

        self.commands.insert(metadata.name.clone(), metadata);
        Ok(())
    }

    /// Get metadata for a specific command by name
    pub fn get(&self, name: &str) -> Option<&CommandMetadata> {
        self.commands.get(name)
    }

    /// Get all registered commands
    pub fn list_all(&self) -> Vec<&CommandMetadata> {
        let mut commands: Vec<_> = self.commands.values().collect();
        commands.sort_by(|a, b| a.name.cmp(&b.name));
        commands
    }

    /// Get all commands in a specific category
    pub fn list_by_category(&self, category: &str) -> Vec<&CommandMetadata> {
        let mut commands: Vec<_> = self
            .commands
            .values()
            .filter(|cmd| cmd.category == category)
            .collect();
        commands.sort_by(|a, b| a.name.cmp(&b.name));
        commands
    }

    /// Get all unique categories
    pub fn get_categories(&self) -> Vec<String> {
        let mut categories: Vec<_> = self
            .commands
            .values()
            .map(|cmd| cmd.category.clone())
            .collect();
        categories.sort();
        categories.dedup();
        categories
    }

    /// Find an option within a command
    pub fn find_option(&self, command: &str, option: &str) -> Option<&OptionMetadata> {
        self.commands
            .get(command)
            .and_then(|cmd| cmd.options.iter().find(|opt| opt.long == option))
    }

    /// Get the number of registered commands
    pub fn count(&self) -> usize {
        self.commands.len()
    }

    /// Validate that all required options for a command are provided
    pub fn validate_required_options(
        &self,
        command: &str,
        provided_options: &[&str],
    ) -> Result<(), Vec<String>> {
        let cmd = match self.commands.get(command) {
            Some(c) => c,
            None => return Err(vec![format!("Unknown command: {}", command)]),
        };

        let missing: Vec<String> = cmd
            .options
            .iter()
            .filter(|opt| opt.required && !provided_options.contains(&opt.long.as_str()))
            .map(|opt| opt.long.clone())
            .collect();

        if missing.is_empty() {
            Ok(())
        } else {
            Err(missing)
        }
    }

    /// Validate that an option value matches the expected type
    pub fn validate_option_value(
        &self,
        command: &str,
        option: &str,
        value: &str,
    ) -> Result<(), String> {
        let opt = match self.find_option(command, option) {
            Some(o) => o,
            None => {
                return Err(format!(
                    "Option '--{}' not found for command '{}'",
                    option, command
                ))
            }
        };

        match &opt.value_type {
            OptionValueType::Flag => {
                Err("Flag options do not accept values".to_string())
            }
            OptionValueType::String => Ok(()),
            OptionValueType::Integer => {
                value.parse::<i64>().map(|_| ()).map_err(|_| {
                    format!("'{}' is not a valid integer", value)
                })
            }
            OptionValueType::Path => {
                // Basic path validation - just check it's not empty
                if value.is_empty() {
                    Err("Path cannot be empty".to_string())
                } else {
                    Ok(())
                }
            }
            OptionValueType::Choice(choices) => {
                if choices.contains(&value.to_string()) {
                    Ok(())
                } else {
                    Err(format!(
                        "'{}' is not a valid choice. Valid options: {}",
                        value,
                        choices.join(", ")
                    ))
                }
            }
        }
    }

    /// Get all required options for a command
    pub fn get_required_options(&self, command: &str) -> Option<Vec<&OptionMetadata>> {
        self.commands.get(command).map(|cmd| {
            cmd.options
                .iter()
                .filter(|opt| opt.required)
                .collect()
        })
    }

    /// Get all optional options for a command
    pub fn get_optional_options(&self, command: &str) -> Option<Vec<&OptionMetadata>> {
        self.commands.get(command).map(|cmd| {
            cmd.options
                .iter()
                .filter(|opt| !opt.required)
                .collect()
        })
    }
}

impl Default for CommandRegistry {
    fn default() -> Self {
        Self::new()
    }
}
