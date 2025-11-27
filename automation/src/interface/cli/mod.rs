//! CLI (Command-Line Interface) module.
//!
//! This module contains all CLI-related functionality including command definitions,
//! argument parsing, command execution, and response formatting.
//!
//! # Architecture
//!
//! The CLI module is organized into:
//!
//! - **commands**: CLI command definitions and structures
//! - **handlers**: Command execution logic that delegates to application layer
//! - **formatters**: Response formatting for different output formats (JSON, text)
//! - **parsers**: Argument parsing and validation
//!
//! # Design Principles
//!
//! - Commands are thin wrappers around application layer use cases
//! - Parsing and validation happen before delegation to handlers
//! - Formatters produce consistent output across all commands
//! - Error handling converts domain errors to user-friendly messages

pub mod commands;
pub mod formatters;
pub mod handlers;
pub mod parsers;

// Re-export public types
pub use commands::CliCommand;
pub use formatters::OutputFormatter;
pub use handlers::CommandHandler;
pub use parsers::ArgumentParser;

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::commands::prelude::*;
    pub use super::formatters::prelude::*;
    pub use super::handlers::prelude::*;
    pub use super::parsers::prelude::*;
}
