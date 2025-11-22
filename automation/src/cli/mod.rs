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
//! ### Parser ([`parser`])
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
//! ### Router ([`router`])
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
//! ### Registry ([`registry`])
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
//! ### Help System ([`help`])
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
//! ### Error Handling ([`error`])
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
//! ### Shell Completion ([`completion`])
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
//! ### Integration ([`integration`])
//!
//! CLI integration utilities:
//! - CLI initialization
//! - Configuration loading
//! - Environment setup
//!
//! ### Interactive ([`interactive`])
//!
//! Interactive prompts and wizards:
//! - User input prompts
//! - Interactive wizards
//! - Confirmation dialogs
//!
//! ## Submodules
//!
//! - [`completion`] - Shell completion generation
//! - [`completion_command`] - Completion command implementation
//! - [`compliance_commands`] - Compliance-related commands
//! - [`error`] - Error types and handling
//! - [`error_command`] - Error command implementation
//! - [`exception_commands`] - Exception handling commands
//! - [`help`] - Help system
//! - [`help_command`] - Help command implementation
//! - [`integration`] - CLI integration utilities
//! - [`interactive`] - Interactive prompts and wizards
//! - [`parser`] - Command-line argument parsing
//! - [`prompts`] - Interactive prompt utilities
//! - [`registry`] - Command metadata registry
//! - [`router`] - Command routing and dispatch
//! - [`standards_commands`] - Standards-related commands
//! - [`validation_commands`] - Validation commands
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

pub mod completion;
pub mod completion_command;
pub mod compliance_commands;
pub mod error;
pub mod error_command;
pub mod exception_commands;
pub mod help;
pub mod help_command;
pub mod integration;
pub mod interactive;
pub mod parser;
pub mod prompts;
pub mod registry;
pub mod router;
pub mod standards_commands;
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

pub use completion::{CompletionGenerator, CompletionRequest, Shell};
pub use error::{CliErrorType, ErrorFormatter};
pub use help::HelpFormatter;
pub use integration::CliIntegration;
pub use parser::CliParser;
pub use registry::{CommandMetadata, CommandRegistry, OptionMetadata, OptionValueType};
pub use router::CommandRouter;
// TODO: Fix prompts module exports
// pub use prompts::{
//     ProjectCreationWizard, EntityCreationWizard, ApprovalCheckpoint,
//     ProjectCreationInput, EntityCreationInput, ApprovalDecision,
// };

use anyhow::Result;

/// Main CLI entry point
///
/// Parses command-line arguments, routes to appropriate handler,
/// and returns result with proper error handling.
///
/// # Flow
///
/// 1. Parse command-line arguments using [`CliParser`]
/// 2. Create a [`CommandRouter`] instance
/// 3. Route the parsed command to the appropriate handler
/// 4. Return the result with proper error handling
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
/// - The specified command is not found
/// - Command execution fails
pub async fn run() -> Result<()> {
    let cli = CliParser::parse();

    let router = CommandRouter::new();
    router.route(cli.command).await
}
