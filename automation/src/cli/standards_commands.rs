/// Standards Management Commands
///
/// Provides CLI commands for managing coding standards:
/// - Define: Create and manage standard definitions
/// - Validate: Validate standard definitions
/// - Version: Manage standard versions
/// - Profile: Create and manage standard profiles
/// - Import: Import standards from various sources
/// - Export: Export standards for sharing
use clap::Subcommand;

/// Standards management subcommands
#[derive(Subcommand, Debug)]
pub enum StandardsCommands {
    /// List configured standards
    List {
        /// Filter by language
        #[arg(short, long)]
        language: Option<String>,
    },

    /// Enable a standard
    Enable {
        /// Standard ID
        #[arg(value_name = "STANDARD")]
        standard: String,
    },

    /// Disable a standard
    Disable {
        /// Standard ID
        #[arg(value_name = "STANDARD")]
        standard: String,
    },

    /// Query audit logs
    Audit {
        /// Filter by standard ID
        #[arg(short, long)]
        standard: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Filter by severity (critical, warning, info)
        #[arg(short, long)]
        severity: Option<String>,
    },

    /// Generate compliance report
    Report {
        /// Output format (text, json, csv)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Define a new standard
    Define {
        /// Standard name
        #[arg(short, long)]
        name: Option<String>,

        /// Standard category (naming, formatting, architecture, security, performance, testing)
        #[arg(short, long)]
        category: Option<String>,

        /// Input file (YAML or JSON)
        #[arg(short, long)]
        file: Option<String>,

        /// Interactive mode
        #[arg(short, long)]
        interactive: bool,
    },

    /// Validate standard definitions
    Validate {
        /// Standard ID or file path
        #[arg(value_name = "STANDARD")]
        standard: Option<String>,

        /// Validate all standards
        #[arg(long)]
        all: bool,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Manage standard versions
    Version {
        /// Standard ID
        #[arg(value_name = "STANDARD")]
        standard: String,

        /// List versions
        #[arg(long)]
        list: bool,

        /// Show changelog
        #[arg(long)]
        changelog: bool,

        /// Mark version as deprecated
        #[arg(long)]
        deprecate: Option<String>,

        /// Show migration guidance
        #[arg(long)]
        guidance: bool,
    },

    /// Manage standard profiles
    Profile {
        /// Profile name
        #[arg(short, long)]
        name: Option<String>,

        /// Create a new profile
        #[arg(long)]
        create: bool,

        /// List profiles
        #[arg(long)]
        list: bool,

        /// Show profile details
        #[arg(long)]
        show: Option<String>,

        /// Apply profile to project
        #[arg(long)]
        apply: Option<String>,

        /// Technology stack (typescript, python, rust, go, kotlin, java, php)
        #[arg(short, long)]
        technology: Option<String>,

        /// Standards to include (comma-separated)
        #[arg(short, long)]
        standards: Option<String>,
    },

    /// Import standards from external sources
    Import {
        /// Import source (local file, remote repository, or library)
        #[arg(value_name = "SOURCE")]
        source: String,

        /// Import from local file
        #[arg(long)]
        local: bool,

        /// Import from remote repository
        #[arg(long)]
        remote: bool,

        /// Import from standard library
        #[arg(long)]
        library: bool,

        /// Handle conflicts (keep, replace, merge)
        #[arg(long, default_value = "ask")]
        on_conflict: String,

        /// Skip validation
        #[arg(long)]
        skip_validation: bool,
    },

    /// Export standards for sharing
    Export {
        /// Standard ID to export
        #[arg(value_name = "STANDARD")]
        standard: String,

        /// Export format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Include documentation
        #[arg(long)]
        include_docs: bool,

        /// Include examples
        #[arg(long)]
        include_examples: bool,

        /// Publish to library
        #[arg(long)]
        publish: bool,
    },
}
