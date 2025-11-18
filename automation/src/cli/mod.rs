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
pub mod router;
pub mod error;
pub mod help;
pub mod prompts;
pub mod backward_compat;

pub use parser::CliParser;
pub use router::CommandRouter;
pub use error::{CliError, CliErrorCode};
pub use help::HelpFormatter;
pub use backward_compat::{CommandName, DeprecationConfig, show_deprecation_warning, check_legacy_flag_requirement};
// TODO: Fix prompts module exports
// pub use prompts::{
//     ProjectCreationWizard, EntityCreationWizard, ApprovalCheckpoint,
//     ProjectCreationInput, EntityCreationInput, ApprovalDecision,
// };

use anyhow::Result;
use clap::Parser;

/// Main CLI entry point
/// 
/// Parses command-line arguments, routes to appropriate handler,
/// and returns result with proper error handling.
pub async fn run() -> Result<()> {
    let cli = CliParser::parse();
    
    let router = CommandRouter::new();
    router.route(cli.command).await
}
