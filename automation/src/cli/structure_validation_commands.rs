//! Structure Validation CLI Commands
//!
//! Provides CLI commands for validating workspace structure, test file locations,
//! documentation completeness, and import dependencies.

use clap::Subcommand;

/// Structure validation subcommands
#[derive(Subcommand, Debug)]
pub enum StructureValidationCommands {
    /// Validate workspace structure, test files, documentation, and imports
    Validate {
        /// Project root directory (defaults to current directory)
        #[arg(value_name = "PATH")]
        project_root: Option<String>,

        /// Specific validator to run (workspace, test_files, documentation, imports)
        /// If not specified, all validators will run
        #[arg(short, long)]
        validator: Option<String>,

        /// Output format (console, json, github)
        #[arg(short, long, default_value = "console")]
        format: String,

        /// Configuration file path (YAML or JSON)
        #[arg(short, long)]
        config: Option<String>,

        /// Show help with usage examples
        #[arg(long)]
        help_examples: bool,
    },
}
