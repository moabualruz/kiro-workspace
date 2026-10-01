use crate::infrastructure::security::{InputSanitizer, SanitizationContext, ValidationRules};
/// Command Parser Module
///
/// Provides declarative command parsing using Clap framework.
/// Implements Requirement 44 (Developer Prompt Format Standard) and
/// Requirement 64 (CLI Command Specification).
use clap::{builder::TypedValueParser, Parser, Subcommand};
use regex::Regex;

/// Validator for project names (alphanumeric, hyphens, underscores)
fn validate_project_name(s: &str) -> Result<String, String> {
    let sanitizer = InputSanitizer::new();
    let rules = ValidationRules {
        allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").map_err(|e| e.to_string())?),
        min_length: Some(1),
        max_length: Some(255),
        allowed_characters: None,
        context: SanitizationContext::Filesystem,
    };

    sanitizer
        .validate_string(s, &rules)
        .map_err(|e| format!("Invalid project name: {}", e))
}

/// Validator for file paths (no traversal sequences)
fn validate_file_path(s: &str) -> Result<String, String> {
    // Check for traversal sequences
    if s.contains("..") || s.contains("~") {
        return Err("File path contains traversal sequences".to_string());
    }

    // Check for absolute paths (should be relative)
    if s.starts_with('/') || (cfg!(windows) && s.contains(':')) {
        return Err("File path must be relative, not absolute".to_string());
    }

    // Validate length
    if s.is_empty() {
        return Err("File path cannot be empty".to_string());
    }

    if s.len() > 4096 {
        return Err("File path is too long (max 4096 characters)".to_string());
    }

    Ok(s.to_string())
}

/// Validator for filter and pattern arguments
fn validate_filter_pattern(s: &str) -> Result<String, String> {
    // Validate length
    if s.is_empty() {
        return Err("Filter pattern cannot be empty".to_string());
    }

    if s.len() > 1024 {
        return Err("Filter pattern is too long (max 1024 characters)".to_string());
    }

    // Try to compile as regex to ensure it's valid
    if let Err(e) = Regex::new(s) {
        return Err(format!("Invalid regex pattern: {}", e));
    }

    Ok(s.to_string())
}

/// Validator for architecture arguments (microservices, monolith, serverless)
fn validate_architecture(s: &str) -> Result<String, String> {
    let allowed_architectures = ["microservices", "monolith", "serverless"];

    if allowed_architectures.contains(&s.to_lowercase().as_str()) {
        Ok(s.to_string())
    } else {
        Err(format!(
            "Invalid architecture: {}. Allowed values: {}",
            s,
            allowed_architectures.join(", ")
        ))
    }
}

/// Validator for technology stack arguments (rust, typescript, python, go, java, kotlin, php, dart)
fn validate_technology(s: &str) -> Result<String, String> {
    let allowed_technologies = [
        "rust",
        "typescript",
        "python",
        "go",
        "java",
        "kotlin",
        "php",
        "dart",
    ];

    if allowed_technologies.contains(&s.to_lowercase().as_str()) {
        Ok(s.to_string())
    } else {
        Err(format!(
            "Invalid technology: {}. Allowed values: {}",
            s,
            allowed_technologies.join(", ")
        ))
    }
}

/// Validator for workspace type arguments (personal, commercial, open-source)
fn validate_workspace_type(s: &str) -> Result<String, String> {
    let allowed_types = ["personal", "commercial", "open-source"];

    if allowed_types.contains(&s.to_lowercase().as_str()) {
        Ok(s.to_string())
    } else {
        Err(format!(
            "Invalid workspace type: {}. Allowed values: {}",
            s,
            allowed_types.join(", ")
        ))
    }
}

/// Main CLI parser
///
/// Defines all available commands and their options using Clap derive macros.
/// Provides automatic validation, help generation, and error messages.
#[derive(Parser, Debug)]
#[command(name = "wst")]
#[command(about = "AutoHelper - Workspace Automation Workflows", long_about = None)]
#[command(version)]
#[command(author = "AutoHelper Team")]
pub struct CliParser {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose output
    #[arg(global = true, short, long)]
    pub verbose: bool,

    /// Output format (text, json). Not `--format`: subcommands own that flag and a global
    /// of the same id makes clap fail to downcast the value.
    #[arg(global = true, long = "output-format", default_value = "text")]
    pub output_format: OutputFormat,
}

/// Output format options
#[derive(Debug, Clone, Copy)]
pub enum OutputFormat {
    /// Human-readable text output
    Text,
    /// Machine-readable JSON output
    Json,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "text" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            _ => Err(format!(
                "Invalid output format: {}. Use 'text' or 'json'",
                s
            )),
        }
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Text => write!(f, "text"),
            OutputFormat::Json => write!(f, "json"),
        }
    }
}

/// All available commands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Project management commands
    #[command(subcommand)]
    Project(ProjectCommands),

    /// Entity management commands
    #[command(subcommand)]
    Entity(EntityCommands),

    /// Code generation commands
    #[command(subcommand)]
    Generate(GenerateCommands),

    /// Workspace management commands
    #[command(subcommand)]
    Workspace(WorkspaceCommands),

    /// Development tools
    #[command(subcommand)]
    Dev(DevCommands),

    /// Specification management
    #[command(subcommand)]
    Spec(SpecCommands),

    /// Learning and evolution commands
    #[command(subcommand)]
    Learn(LearnCommands),

    /// Document management commands
    #[command(subcommand)]
    Document(DocumentCommands),

    /// Compliance reporting commands
    #[command(subcommand)]
    Compliance(crate::cli::compliance_commands::ComplianceCommands),

    /// Legal compliance verification commands (M9 Release)
    #[command(subcommand)]
    ComplianceM9(ComplianceM9Commands),

    /// Documentation generation commands (M9 Release)
    #[command(subcommand)]
    DocumentationM9(DocumentationM9Commands),

    /// Website generation commands (M9 Release)
    #[command(subcommand)]
    WebsiteM9(WebsiteM9Commands),

    /// Release preparation commands (M9 Release)
    #[command(subcommand)]
    ReleaseM9(ReleaseM9Commands),

    /// M9 Release orchestration commands (M9 Release)
    #[command(subcommand)]
    M9Release(M9ReleaseCommands),

    /// Standards management commands
    #[command(subcommand)]
    Standards(crate::cli::standards_commands::StandardsCommands),

    /// Exception management commands
    #[command(subcommand)]
    Exception(crate::cli::exception_commands::ExceptionCommands),

    /// Code validation commands
    #[command(subcommand)]
    Validate(crate::cli::validation_commands::ValidationCommands),

    /// Quality checks commands
    #[command(subcommand)]
    QualityChecks(crate::cli::quality_checks_commands::QualityChecksCommands),

    /// Structure validation commands
    #[command(subcommand)]
    StructureValidate(crate::cli::structure_validation_commands::StructureValidationCommands),

    /// Enterprise boilerplate commands
    #[command(subcommand)]
    Boilerplate(BoilerplateCommands),

    /// Distribution packaging commands
    #[command(subcommand)]
    Package(crate::cli::packaging_commands::PackageCommands),
}

/// Project management subcommands
#[derive(Subcommand, Debug)]
pub enum ProjectCommands {
    /// Create a new project
    Create {
        /// Project name (kebab-case recommended)
        #[arg(short, long, value_parser = validate_project_name)]
        name: Option<String>,

        /// Architecture type (microservices, monolith, serverless)
        #[arg(short, long, value_parser = validate_architecture)]
        architecture: Option<String>,

        /// Technology stack (rust, typescript, python, go, java, kotlin, php, dart)
        #[arg(short, long, value_parser = validate_technology)]
        technology: Option<String>,

        /// Workspace type (personal, commercial, open-source)
        #[arg(short, long, value_parser = validate_workspace_type)]
        workspace_type: Option<String>,
    },

    /// List all projects
    List {
        /// Filter by name pattern
        #[arg(short, long, value_parser = validate_filter_pattern)]
        filter: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Show project information
    Info {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Archive a project
    Archive {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },
}

/// Entity management subcommands
#[derive(Subcommand, Debug)]
pub enum EntityCommands {
    /// Add a new entity to a project
    Add {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Entity name
        #[arg(short, long, value_parser = validate_project_name)]
        name: Option<String>,
    },

    /// List entities in a project
    List {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Show entity information
    Info {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Entity name
        #[arg(value_name = "ENTITY", value_parser = validate_project_name)]
        entity: String,
    },
}

/// Code generation subcommands
#[derive(Subcommand, Debug)]
pub enum GenerateCommands {
    /// Generate code for a project
    Code {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Skip validation
        #[arg(long)]
        skip_validation: bool,

        /// Skip approval
        #[arg(long)]
        skip_approval: bool,
    },

    /// Generate specifications
    Spec {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Generate CI/CD configuration
    Cicd {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Validate generated code
    Validate {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Show differences between current and generated code
    Diff {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Approve pending generation changes
    Approve {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },
}

/// Workspace management subcommands
#[derive(Subcommand, Debug)]
pub enum WorkspaceCommands {
    /// Initialize a new workspace
    Init {
        /// Workspace name
        #[arg(short, long, value_parser = validate_project_name)]
        name: Option<String>,

        /// Workspace type (personal, commercial, open-source)
        #[arg(short, long, value_parser = validate_workspace_type)]
        workspace_type: Option<String>,
    },

    /// Show workspace information
    Info,

    /// Validate workspace integrity
    Validate {
        /// Fix issues automatically
        #[arg(long)]
        fix: bool,
    },

    /// Run workspace health checks
    HealthCheck {
        /// Specific categories to check (metadata, structure, consistency)
        #[arg(short, long)]
        categories: Option<String>,
    },
}

/// Development tools subcommands
#[derive(Subcommand, Debug)]
pub enum DevCommands {
    /// Run tests across projects
    Test {
        /// Filter projects by name
        #[arg(short, long, value_parser = validate_filter_pattern)]
        filter: Option<String>,

        /// Stop on first failure
        #[arg(long)]
        stop_on_failure: bool,
    },

    /// Run linters across projects
    Lint {
        /// Filter projects by name
        #[arg(short, long, value_parser = validate_filter_pattern)]
        filter: Option<String>,

        /// Auto-fix issues
        #[arg(long)]
        fix: bool,
    },

    /// Show differences
    Diff {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,
    },

    /// Build commands for cross-platform compilation
    #[command(subcommand)]
    Build(BuildCommands),

    /// Dependency updates commands
    #[command(subcommand)]
    DependencyUpdates(crate::cli::dependency_updates_commands::DependencyUpdatesCommands),
}

/// Build subcommands for cross-platform compilation
#[derive(Subcommand, Debug)]
pub enum BuildCommands {
    /// Execute cross-platform builds for all configured targets
    CrossPlatform {
        /// Path to build configuration file
        #[arg(short, long, value_parser = validate_file_path)]
        config: Option<String>,

        /// Output directory for binaries
        #[arg(short, long, value_parser = validate_file_path)]
        output: Option<String>,
    },

    /// Verify build artifacts are correct and functional
    Verify {
        /// Output directory containing binaries to verify
        #[arg(short, long, value_parser = validate_file_path)]
        output: Option<String>,
    },

    /// Check status of required toolchains
    ToolchainStatus,
}

/// Specification management subcommands
#[derive(Subcommand, Debug)]
pub enum SpecCommands {
    /// Create specifications for a project
    Create {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Review specifications
    Review {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Approve specifications
    Approve {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Show workflow status
    Status {
        /// Project name (optional, shows all if not specified)
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Reset workflow to initial state
    Reset {
        /// Project name
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },
}

/// Learning and evolution subcommands
#[derive(Subcommand, Debug)]
pub enum LearnCommands {
    /// Start workspace learning analysis
    Learn {
        /// Workspace type (personal, commercial, open-source)
        #[arg(short, long)]
        workspace_type: Option<String>,

        /// Preview changes without applying
        #[arg(long)]
        dry_run: bool,
    },

    /// Review learning proposals
    Review {
        /// Learning session ID
        #[arg(value_name = "SESSION", value_parser = validate_project_name)]
        session_id: String,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Approve learning improvements
    Approve {
        /// Learning session ID
        #[arg(value_name = "SESSION", value_parser = validate_project_name)]
        session_id: String,

        /// Specific improvements to approve (comma-separated)
        #[arg(short, long)]
        improvements: Option<String>,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Apply learning improvements
    Apply {
        /// Learning session ID
        #[arg(value_name = "SESSION", value_parser = validate_project_name)]
        session_id: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Show learning history
    History {
        /// Filter by status or date
        #[arg(short, long, value_parser = validate_filter_pattern)]
        filter: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },
}

/// Document management subcommands
#[derive(Subcommand, Debug)]
pub enum DocumentCommands {
    /// Upload a document to a project
    Upload {
        /// Project ID
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Path to the document file
        #[arg(short, long, value_parser = validate_file_path)]
        file: String,

        /// Document type (requirement, diagram, specification, sample, pattern)
        #[arg(short = 't', long)]
        document_type: String,

        /// Optional description
        #[arg(short, long)]
        description: Option<String>,
    },

    /// List documents for a project
    List {
        /// Project ID
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Filter by document type
        #[arg(short = 't', long)]
        document_type: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Retrieve a document
    Get {
        /// Document ID
        #[arg(value_name = "DOCUMENT", value_parser = validate_project_name)]
        document_id: String,

        /// Output file path
        #[arg(short, long, value_parser = validate_file_path)]
        output: Option<String>,
    },

    /// Update a document
    Update {
        /// Document ID
        #[arg(value_name = "DOCUMENT", value_parser = validate_project_name)]
        document_id: String,

        /// Path to the new document file
        #[arg(short, long, value_parser = validate_file_path)]
        file: String,
    },

    /// Delete a document
    Delete {
        /// Document ID
        #[arg(value_name = "DOCUMENT", value_parser = validate_project_name)]
        document_id: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Show audit trail for a project
    AuditTrail {
        /// Project ID
        #[arg(value_name = "PROJECT", value_parser = validate_project_name)]
        project: String,

        /// Start date filter (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date filter (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Event type filter (upload, access, usage, deletion)
        #[arg(short = 't', long)]
        event_type: Option<String>,
    },
}

impl CliParser {
    /// Create a new CLI parser
    pub fn new() -> Self {
        Self::parse()
    }

    /// Parse command-line arguments
    pub fn parse() -> Self {
        <Self as Parser>::parse()
    }
}

impl Default for CliParser {
    fn default() -> Self {
        Self::new()
    }
}

/// Legal compliance verification subcommands (M9 Release)
#[derive(Subcommand, Debug)]
pub enum ComplianceM9Commands {
    /// Verify legal compliance for a project
    Verify {
        /// Project root directory
        #[arg(short, long, value_parser = validate_file_path)]
        project: Option<String>,

        /// License type (MIT, Apache-2.0, GPL-3.0, etc.)
        #[arg(short, long, default_value = "MIT")]
        license: String,
    },
}

/// Documentation generation subcommands (M9 Release)
#[derive(Subcommand, Debug)]
pub enum DocumentationM9Commands {
    /// Generate public documentation for a project
    Generate {
        /// Project root directory
        #[arg(short, long, value_parser = validate_file_path)]
        project: Option<String>,

        /// Project name
        #[arg(short, long)]
        name: Option<String>,

        /// Project version
        #[arg(long)]
        version: Option<String>,

        /// Project description
        #[arg(short, long)]
        description: Option<String>,

        /// License type (MIT, Apache-2.0, GPL-3.0, etc.)
        #[arg(short, long)]
        license: Option<String>,

        /// Repository URL
        #[arg(short, long)]
        repository: Option<String>,

        /// Documentation URL
        #[arg(short = 'u', long)]
        docs_url: Option<String>,

        /// Copyright holder
        #[arg(short, long)]
        copyright: Option<String>,

        /// Copyright year
        #[arg(short, long)]
        year: Option<u32>,
    },
}

/// Website generation subcommands (M9 Release)
#[derive(Subcommand, Debug)]
pub enum WebsiteM9Commands {
    /// Generate a project website
    Generate {
        /// Project root directory
        #[arg(short, long, value_parser = validate_file_path)]
        project: Option<String>,

        /// Output directory for website
        #[arg(short, long, value_parser = validate_file_path)]
        output: Option<String>,
    },
}

/// Release preparation subcommands (M9 Release)
#[derive(Subcommand, Debug)]
pub enum ReleaseM9Commands {
    /// Prepare a release with all artifacts
    Prepare {
        /// Project root directory
        #[arg(short, long, value_parser = validate_file_path)]
        project: Option<String>,

        /// Target version for release
        #[arg(long)]
        version: Option<String>,
    },
}

/// M9 Release orchestration subcommands (M9 Release)
#[derive(Subcommand, Debug)]
pub enum M9ReleaseCommands {
    /// Execute the complete M9 release orchestration pipeline
    Execute {
        /// Project root directory
        #[arg(short, long, value_parser = validate_file_path)]
        project: Option<String>,
    },
}

/// Enterprise boilerplate subcommands
#[derive(Subcommand, Debug)]
pub enum BoilerplateCommands {
    /// List available enterprise boilerplates
    List {
        /// Filter by technology stack
        #[arg(short, long)]
        technology: Option<String>,

        /// Filter by feature category
        #[arg(short, long)]
        feature: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Generate a new project from an enterprise boilerplate
    Generate {
        /// Boilerplate ID or name
        #[arg(value_name = "BOILERPLATE", value_parser = validate_project_name)]
        boilerplate: Option<String>,

        /// Project name
        #[arg(short, long, value_parser = validate_project_name)]
        name: Option<String>,

        /// Output directory
        #[arg(short, long, value_parser = validate_file_path)]
        output: Option<String>,

        /// Enable specific features (comma-separated)
        #[arg(short, long)]
        features: Option<String>,

        /// Skip interactive prompts
        #[arg(long)]
        non_interactive: bool,

        /// Skip validation
        #[arg(long)]
        skip_validation: bool,
    },

    /// Show boilerplate information
    Info {
        /// Boilerplate ID or name
        #[arg(value_name = "BOILERPLATE", value_parser = validate_project_name)]
        boilerplate: String,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Configure boilerplate features
    Configure {
        /// Boilerplate ID or name
        #[arg(value_name = "BOILERPLATE", value_parser = validate_project_name)]
        boilerplate: String,

        /// Feature to configure
        #[arg(short, long)]
        feature: Option<String>,

        /// Configuration file path
        #[arg(short, long, value_parser = validate_file_path)]
        config: Option<String>,

        /// Interactive configuration
        #[arg(long)]
        interactive: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// Clap's own consistency check over the whole command tree: duplicate short or long
    /// flags and arguments whose value types disagree panic here instead of at parse time.
    #[test]
    fn command_definition_is_consistent() {
        CliParser::command().debug_assert();
    }
}
