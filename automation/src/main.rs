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
    }
}
