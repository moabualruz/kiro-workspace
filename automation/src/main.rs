mod commands;
mod utils;
mod mcp;

use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "wst")]
#[command(about = "Workspace Tools - Cross-platform automation for multi-project workspaces", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new project from a boilerplate
    Scaffold {
        /// Project name (kebab-case recommended)
        #[arg(short, long)]
        name: Option<String>,

        /// Technology/boilerplate to use
        #[arg(short, long)]
        technology: Option<String>,

        /// Target location relative to workspace root
        #[arg(short, long)]
        location: Option<String>,

        /// Skip dependency installation
        #[arg(long)]
        skip_deps: bool,

        /// Skip initial tests
        #[arg(long)]
        skip_tests: bool,
    },

    /// Generate code from a template
    Generate {
        /// Template type (e.g., "domain/entity")
        #[arg(short, long)]
        template: Option<String>,

        /// Target language
        #[arg(short, long)]
        language: Option<String>,

        /// Name for the generated code
        #[arg(short, long)]
        name: Option<String>,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Print to console instead of file
        #[arg(long)]
        print: bool,
    },

    /// Run tests across all projects
    Test {
        /// Filter projects by name
        #[arg(short, long)]
        filter: Option<String>,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Stop on first failure
        #[arg(long)]
        stop_on_failure: bool,
    },

    /// Run linters across all projects
    Lint {
        /// Filter projects by name
        #[arg(short, long)]
        filter: Option<String>,

        /// Auto-fix issues where possible
        #[arg(long)]
        fix: bool,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Stop on first failure
        #[arg(long)]
        stop_on_failure: bool,
    },

    /// Validate shared schemas
    ValidateSchemas {
        /// Path to schemas (default: shared/)
        #[arg(short, long)]
        path: Option<String>,

        /// Check for breaking changes
        #[arg(long)]
        check_breaking: bool,

        /// Generate SDK from schemas
        #[arg(long)]
        generate_sdk: bool,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Start MCP server
    Mcp {
        /// Port to listen on
        #[arg(short, long, default_value = "3000")]
        port: u16,

        /// Host to bind to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },

    /// Generate training datasets from workspace files
    /// 
    /// The dataset builder scans directories, classifies files by type, and produces
    /// JSONL-formatted datasets suitable for AI model fine-tuning. Files are classified
    /// based on their directory location (e.g., boilerplates/, best-practices/, examples/).
    /// 
    /// EXAMPLES:
    /// 
    ///   # Scan current workspace and generate dataset
    ///   wst dataset-builder
    /// 
    ///   # Scan a specific directory
    ///   wst dataset-builder /path/to/project
    /// 
    ///   # Use custom output location
    ///   wst dataset-builder --output-dir ./datasets
    /// 
    ///   # Use custom configuration file
    ///   wst dataset-builder --config dataset-config.yaml
    /// 
    ///   # Enable split-mode (generates shared.jsonl, planner.jsonl, coder.jsonl)
    ///   wst dataset-builder --split-mode
    /// 
    ///   # Combine multiple options with verbose output
    ///   wst dataset-builder /path/to/project --output-dir ./output --split-mode --verbose
    /// 
    /// CONFIGURATION:
    /// 
    ///   Create a YAML or TOML configuration file to customize behavior:
    /// 
    ///   # dataset-config.yaml
    ///   allowlist:
    ///     - boilerplates/
    ///     - best-practices/
    ///     - examples/
    ///   blocklist:
    ///     - .kiro/hooks/
    ///     - projects/
    ///   ignore_extensions:
    ///     - .log
    ///     - .lock
    ///   split_mode: false
    /// 
    ///   # dataset-config.toml
    ///   allowlist = ["boilerplates/", "best-practices/", "examples/"]
    ///   blocklist = [".kiro/hooks/", "projects/"]
    ///   ignore_extensions = [".log", ".lock"]
    ///   split_mode = false
    /// 
    /// OUTPUT:
    /// 
    ///   Combined mode (default):
    ///     - training-data.jsonl    # All training examples
    ///     - unknown_report.json    # Unclassified content
    /// 
    ///   Split mode (--split-mode):
    ///     - shared.jsonl           # Universal knowledge (best practices, boilerplates)
    ///     - planner.jsonl          # Requirements, design, analysis
    ///     - coder.jsonl            # Implementation examples, code patterns
    ///     - unknown_report.json    # Unclassified content
    #[command(verbatim_doc_comment)]
    DatasetBuilder {
        /// Target directory to scan (default: current workspace)
        /// 
        /// Specifies the root directory to scan for files. If not provided,
        /// the current workspace directory is used.
        /// 
        /// Example: wst dataset-builder /path/to/project
        #[arg(value_name = "TARGET_DIR")]
        target_dir: Option<String>,

        /// Output directory for generated files (default: target directory)
        /// 
        /// Specifies where to write the generated dataset files. If not provided,
        /// files are written to the target directory root.
        /// 
        /// Example: wst dataset-builder --output-dir ./datasets
        #[arg(short, long, value_name = "PATH")]
        output_dir: Option<String>,

        /// Path to YAML or TOML configuration file
        /// 
        /// Loads custom configuration for allowlists, blocklists, file extensions,
        /// and classification rules. If not provided, default configuration is used.
        /// 
        /// Example: wst dataset-builder --config dataset-config.yaml
        #[arg(short, long, value_name = "PATH")]
        config: Option<String>,

        /// Enable split-mode output (three separate datasets)
        /// 
        /// When enabled, generates three separate dataset files instead of one:
        ///   - shared.jsonl: Universal knowledge (best practices, boilerplates, templates)
        ///   - planner.jsonl: Requirements, design, and analysis examples
        ///   - coder.jsonl: Implementation examples and code patterns
        /// 
        /// This allows training specialized models for different AI agent roles.
        /// 
        /// Example: wst dataset-builder --split-mode
        #[arg(long)]
        split_mode: bool,

        /// Show detailed progress information
        /// 
        /// Displays verbose output including file counts, classification details,
        /// and processing status during execution.
        /// 
        /// Example: wst dataset-builder --verbose
        #[arg(short, long)]
        verbose: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scaffold {
            name,
            technology,
            location,
            skip_deps,
            skip_tests,
        } => commands::scaffold::run(name, technology, location, skip_deps, skip_tests),

        Commands::Generate {
            template,
            language,
            name,
            output,
            print,
        } => commands::generate::run(template, language, name, output, print),

        Commands::Test {
            filter,
            verbose,
            stop_on_failure,
        } => commands::test::run(filter, verbose, stop_on_failure),

        Commands::Lint {
            filter,
            fix,
            verbose,
            stop_on_failure,
        } => commands::lint::run(filter, fix, verbose, stop_on_failure),

        Commands::ValidateSchemas {
            path,
            check_breaking,
            generate_sdk,
            verbose,
        } => commands::validate_schemas::run(path, check_breaking, generate_sdk, verbose),

        Commands::Mcp { port, host } => mcp::server::run(host, port).await,

        Commands::DatasetBuilder {
            target_dir,
            output_dir,
            config,
            split_mode,
            verbose,
        } => commands::dataset_builder::run(target_dir, output_dir, config, split_mode, verbose),
    }
}
