pub mod backward_compat;
pub mod compliance_commands;
pub mod error;
pub mod exception_commands;
pub mod help;
/// CLI Framework Module
///
/// Provides a comprehensive command-line interface framework for AutoHelper,
/// including command parsing, routing, help system, and error handling.
///
/// This module implements the CLI Command Framework (Task 42) with:
/// - Declarative command parsing using Clap
/// - Hierarchical command routing
/// - Comprehensive help system
/// - Standardized error codes and messages
pub mod parser;
pub mod prompts;
pub mod router;
pub mod standards_commands;
pub mod validation_commands;

pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
pub use parser::CliParser;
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
pub async fn run() -> Result<()> {
    let cli = CliParser::parse();

    let router = CommandRouter::new();
    router.route(cli.command).await
}
