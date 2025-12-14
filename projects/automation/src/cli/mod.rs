//! # CLI Framework Module
//!
//! Provides a comprehensive command-line interface framework for workspace-tools,
//! including command parsing, routing, help system, and error handling.
//!
//! ## Architecture
//!
//! The CLI framework is organized into several key components:
//!
//! ```text
//! CLI Framework
//! ├── Parser          - Command-line argument parsing
//! ├── Router          - Command routing and dispatch
//! ├── Registry        - Command metadata and discovery
//! ├── Help            - Help system and documentation
//! ├── Error           - Error handling and formatting
//! ├── Completion      - Shell completion generation
//! ├── Integration     - CLI integration utilities
//! └── Interactive     - Interactive prompts and wizards
//! ```
//!
//! ## Key Components
//!
//! ### Parser
//!
//! Handles command-line argument parsing using Clap:
//! - Declarative command definitions
//! - Hierarchical command structure
//! - Argument validation
//! - Type-safe parsing
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::parser::CliParser;
//!
//! let cli = CliParser::parse();
//! ```
//!
//! ### Router
//!
//! Routes parsed commands to appropriate handlers:
//! - Command dispatch mechanism
//! - Error handling
//! - Async command execution
//! - Result formatting
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::router::CommandRouter;
//!
//! let router = CommandRouter::new();
//! router.route(command).await?;
//! ```
//!
//! ### Registry
//!
//! Maintains command metadata and enables discovery:
//! - Command metadata storage
//! - Option metadata
//! - Command discovery
//! - Help text generation
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::registry::CommandRegistry;
//!
//! let registry = CommandRegistry::new();
//! let metadata = registry.get_command("project")?;
//! ```
//!
//! ### Help System
//!
//! Provides comprehensive help documentation:
//! - Help text formatting
//! - Command documentation
//! - Usage examples
//! - Option descriptions
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::help::HelpFormatter;
//!
//! let formatter = HelpFormatter::new();
//! println!("{}", formatter.format_help("project"));
//! ```
//!
//! ### Error Handling
//!
//! Standardized error handling and formatting:
//! - Error type definitions
//! - Error code mapping
//! - User-friendly error messages
//! - Error formatting
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::error::{CliErrorType, ErrorFormatter};
//!
//! let error = CliErrorType::CommandNotFound("unknown".to_string());
//! let formatter = ErrorFormatter::new();
//! eprintln!("{}", formatter.format_error(&error));
//! ```
//!
//! ### Shell Completion
//!
//! Generates shell completions for bash, zsh, and fish:
//! - Completion generation
//! - Shell-specific formatting
//! - Dynamic completion support
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::completion::{CompletionGenerator, Shell};
//!
//! let generator = CompletionGenerator::new();
//! let bash_completion = generator.generate(Shell::Bash)?;
//! ```
//!
//! ### Integration
//!
//! CLI integration utilities:
//! - CLI initialization
//! - Configuration loading
//! - Environment setup
//!
//! ### Interactive
//!
//! Interactive prompts and wizards:
//! - User input prompts
//! - Interactive wizards
//! - Confirmation dialogs
//!
//! ## Submodules
//!
//! - `completion` - Shell completion generation
//! - `completion_command` - Completion command implementation
//! - `compliance_commands` - Compliance-related commands
//! - `error` - Error types and handling
//! - `error_command` - Error command implementation
//! - `exception_commands` - Exception handling commands
//! - `help` - Help system
//! - `help_command` - Help command implementation
//! - `integration` - CLI integration utilities
//! - `interactive` - Interactive prompts and wizards
//! - `parser` - Command-line argument parsing
//! - `prompts` - Interactive prompt utilities
//! - `registry` - Command metadata registry
//! - `router` - Command routing and dispatch
//! - `standards_commands` - Standards-related commands
//! - `validation_commands` - Validation commands
//!
//! ## Usage
//!
//! The main entry point for the CLI is the [`run`] function:
//!
//! ```ignore
//! use workspace_tools::cli::run;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     run().await
//! }
//! ```

pub mod build_commands;
pub mod command_bus_integration;
pub mod completion;
pub mod completion_command;
pub mod compliance_commands;
pub mod dependency_updates_commands;
pub mod di_initialization;
pub mod error;
pub mod error_command;
pub mod exception_commands;
pub mod help;
pub mod help_command;
pub mod integration;
pub mod interactive;
pub mod packaging_commands;
pub mod parser;
pub mod prompts;
pub mod quality_checks_commands;
pub mod registry;
pub mod router;
pub mod standards_commands;
pub mod structure_validation_commands;
pub mod validation_commands;

// DEPRECATED: Re-export backward_compat module
// The backward_compat module has been moved to src/deprecated/modules/backward_compat.rs
// for better organization of deprecated code. This re-export maintains backward compatibility.
// Please migrate to the new autohelper command structure.
// See src/deprecated/DEPRECATION.md for migration guidance.
#[deprecated(
    since = "0.1.0",
    note = "The backward_compat module is deprecated. Please migrate to the new autohelper command structure. See src/deprecated/DEPRECATION.md for details."
)]
pub use super::deprecated::modules::backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};

// Re-export command bus integration types
pub use command_bus_integration::CliCommandBusIntegration;

// Re-export commonly used types from completion module
pub use completion::{CompletionGenerator, CompletionRequest, Shell};

// Re-export DI initialization types
pub use di_initialization::CliInitializer;

// Re-export error types
pub use error::{CliErrorType, ErrorFormatter};

// Re-export help types
pub use help::HelpFormatter;

// Re-export integration types
pub use integration::CliIntegration;

// Re-export parser types
pub use parser::CliParser;

// Re-export registry types
pub use registry::{CommandMetadata, CommandRegistry, OptionMetadata, OptionValueType};

// Re-export router types
pub use router::CommandRouter;

// Re-export command types

// Re-export prompt types

// Note: The prelude module below re-exports all of the above types for convenience.
// If you see unused import warnings, check if the type is actually used in the prelude
// or if it should be removed from the re-exports.

use anyhow::Result;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::cli::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}

/// Main CLI entry point
///
/// Parses command-line arguments, routes to appropriate handler,
/// and returns result with proper error handling.
///
/// # Flow
///
/// 1. Parse command-line arguments using [`CliParser`]
/// 2. Create a dependency injection container with service implementations
/// 3. Initialize the command bus with all command handlers
/// 4. Create a [`CommandRouter`] instance with the DI container and command bus
/// 5. Route the parsed command to the appropriate handler
/// 6. Return the result with proper error handling
///
/// # Example
///
/// ```ignore
/// use workspace_tools::cli::run;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     run().await
/// }
/// ```
///
/// # Errors
///
/// Returns an error if:
/// - Command-line parsing fails
/// - DI container initialization fails
/// - The specified command is not found
/// - Command execution fails
pub async fn run() -> Result<()> {
    use crate::infrastructure::di::ServiceContainerFactory;
    use std::sync::Arc;

    let cli = CliParser::parse();

    // Create the dependency injection container with concrete implementations
    let container = Arc::new(ServiceContainerFactory::create_default()?);

    // Initialize the command bus with all command handlers
    let command_bus = initialize_command_bus(&container)?;

    // Create the router with the DI container and command bus
    let router = CommandRouter::with_command_bus(container, command_bus);
    router.route(cli.command).await
}

/// Initializes the command bus with all command handlers
///
/// Registers all available command handlers with the command bus.
/// This enables centralized command dispatch through the command bus.
///
/// # Arguments
///
/// * `container` - The dependency injection container for accessing services
///
/// # Returns
///
/// A configured CommandBus with all handlers registered
///
/// # Errors
///
/// Returns an error if handler registration fails
fn initialize_command_bus(
    _container: &std::sync::Arc<crate::infrastructure::di::ServiceContainer>,
) -> Result<crate::application::CommandBus> {
    use crate::application::CommandBus;

    let bus = CommandBus::new();

    // Register command handlers here as they are implemented
    // Example:
    // let handler = Arc::new(CreateProjectHandler::new(
    //     _container.get_project_repository(),
    //     _container.get_event_bus(),
    // ));
    // bus.register::<CreateProjectCommand, _>(handler);

    Ok(bus)
}
