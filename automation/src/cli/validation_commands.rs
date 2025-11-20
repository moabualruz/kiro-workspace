/// Standards Validation CLI Commands
///
/// Provides CLI commands for validating code against standards:
/// - validate: Validate code against standards
/// - standards list: List available standards
/// - standards config: Manage standards configuration
use clap::Subcommand;

/// Validation subcommands
#[derive(Subcommand, Debug)]
pub enum ValidationCommands {
    /// Validate code against standards
    Validate {
        /// File or directory to validate
        #[arg(value_name = "PATH")]
        path: Option<String>,

        /// Programming language (typescript, python, rust, go, kotlin, java, php)
        #[arg(short, long)]
        language: Option<String>,

        /// Output format (text, json, html)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Show only critical violations
        #[arg(long)]
        critical_only: bool,

        /// Show only warnings
        #[arg(long)]
        warnings_only: bool,

        /// Include correction suggestions
        #[arg(long)]
        suggestions: bool,

        /// Exit with error on any violation
        #[arg(long)]
        strict: bool,
    },

    /// List available standards
    List {
        /// Filter by language
        #[arg(short, long)]
        language: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Manage standards configuration
    Config {
        /// Show current configuration
        #[arg(long)]
        show: bool,

        /// Load configuration from file
        #[arg(long)]
        load: Option<String>,

        /// Save configuration to file
        #[arg(long)]
        save: Option<String>,

        /// Validate configuration
        #[arg(long)]
        validate: bool,

        /// Reset to default configuration
        #[arg(long)]
        reset: bool,

        /// Output format (text, json, yaml)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
}
