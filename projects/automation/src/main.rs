// Copyright (c) 2025 Workspace Tools Contributors
// SPDX-License-Identifier: MIT
//
// This file is part of Workspace Tools, a comprehensive automation and code generation
// framework for managing enterprise workspaces, boilerplates, and development workflows.
//
// Licensed under the MIT License. See LICENSE file in the project root for full license text.

#![allow(
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::too_many_arguments,
    clippy::vec_init_then_push,
    dead_code,
    unused_imports
)]

mod application;
mod cli;
mod commands;
mod core;
mod deprecated;
mod documentation;
mod domain;
mod infrastructure;
mod interface;
mod utils;
mod website_generator;

use anyhow::Result;
use clap::{Parser, Subcommand};
// DEPRECATED: The backward_compat module is deprecated and will be removed in a future version.
// These imports are from the deprecated module for wst → autohelper migration support.
// Please migrate to the new autohelper command structure.
// See automation/deprecated/DEPRECATION.md for migration guidance.
#[allow(deprecated)]
use cli::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};

#[derive(Parser)]
#[command(name = "autohelper")]
#[command(about = "AutoHelper - Workspace automation for multi-project workspaces", long_about = None)]
#[command(version)]
#[command(alias = "wst")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum EntityCommands {
    /// Add a new entity to a project
    Add {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Entity name (PascalCase)
        #[arg(short, long)]
        name: Option<String>,
    },

    /// List entities in a project
    List {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Show detailed information
        #[arg(short, long)]
        is_detailed: bool,
    },

    /// Show entity details
    Show {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Entity name
        #[arg(value_name = "ENTITY")]
        entity: String,
    },

    /// Remove an entity from a project
    Remove {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Entity name
        #[arg(value_name = "ENTITY")]
        entity: String,

        /// Skip confirmation
        #[arg(short, long)]
        should_force: bool,
    },
}

#[derive(Subcommand)]
enum MigrateCommands {
    /// Check migration readiness
    Check,

    /// Run automated migration
    Run,

    /// Rollback migration
    Rollback,

    /// Show migration status
    Status,
}

#[derive(Subcommand)]
enum SpecCommands {
    /// Create specifications for a project
    Create {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        should_force: bool,
    },

    /// Review specifications for a project
    Review {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Show detailed information
        #[arg(short, long)]
        is_detailed: bool,
    },

    /// Approve specifications for a project
    Approve {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        should_force: bool,
    },

    /// Show workflow status
    Status {
        /// Project name (optional, shows all if not specified)
        #[arg(value_name = "PROJECT")]
        project: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        is_detailed: bool,
    },

    /// Reset workflow to initial state
    Reset {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Skip confirmation
        #[arg(long)]
        should_force: bool,
    },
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
        should_skip_deps: bool,

        /// Skip initial tests
        #[arg(long)]
        should_skip_tests: bool,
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
        should_print: bool,
    },

    /// Run tests across all projects
    Test {
        /// Filter projects by name
        #[arg(short, long)]
        filter: Option<String>,

        /// Show verbose output
        #[arg(short, long)]
        is_verbose: bool,

        /// Stop on first failure
        #[arg(long)]
        should_stop_on_failure: bool,
    },

    /// Run linters across all projects
    Lint {
        /// Filter projects by name
        #[arg(short, long)]
        filter: Option<String>,

        /// Auto-fix issues where possible
        #[arg(long)]
        should_fix: bool,

        /// Show verbose output
        #[arg(short, long)]
        is_verbose: bool,

        /// Stop on first failure
        #[arg(long)]
        should_stop_on_failure: bool,
    },

    /// Profile performance of major execution paths
    ///
    /// Executes profiling on specified workflows to identify bottlenecks,
    /// generate flamegraph visualizations, and establish performance baselines.
    ///
    /// EXAMPLES:
    ///
    ///   # Profile generation workflow
    ///   wst profile --workflow generation
    ///
    ///   # Generate detailed reports
    ///   wst profile --workflow generation --report
    ///
    ///   # Record baseline for comparison
    ///   wst profile --workflow generation --baseline record
    ///
    ///   # Compare against baseline
    ///   wst profile --workflow generation --baseline compare
    Profile {
        /// Workflow to profile (e.g., "generation", "validation")
        #[arg(short, long)]
        workflow: Option<String>,

        /// Generate detailed profiling reports
        #[arg(short, long)]
        should_report: bool,

        /// Baseline mode: "record" to save baseline, "compare" to compare against baseline
        #[arg(short, long)]
        baseline: Option<String>,

        /// Output directory for reports (default: profiling/reports)
        #[arg(short, long)]
        output_dir: Option<String>,

        /// Number of iterations to profile (default: 10)
        #[arg(short, long)]
        iterations: Option<u32>,
    },

    /// Validate shared schemas
    ValidateSchemas {
        /// Path to schemas (default: shared/)
        #[arg(short, long)]
        path: Option<String>,

        /// Check for breaking changes
        #[arg(long)]
        should_check_breaking: bool,

        /// Generate SDK from schemas
        #[arg(long)]
        should_generate_sdk: bool,

        /// Show verbose output
        #[arg(short, long)]
        is_verbose: bool,
    },

    /// Manage project entities
    Entity {
        #[command(subcommand)]
        command: EntityCommands,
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

    /// Generate code for a project
    GenerateCode {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,

        /// Skip validation
        #[arg(long)]
        should_skip_validation: bool,

        /// Skip approval
        #[arg(long)]
        should_skip_approval: bool,
    },

    /// Validate generated code
    Validate {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,
    },

    /// Show differences between current and generated code
    Diff {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,
    },

    /// Approve pending generation changes
    Approve {
        /// Project name
        #[arg(value_name = "PROJECT")]
        project: String,
    },

    /// Manage project specifications and workflow
    Spec {
        #[command(subcommand)]
        command: SpecCommands,
    },

    /// Manage workspace standards and conventions
    Standards {
        /// Standards subcommand
        #[arg(value_name = "SUBCOMMAND")]
        subcommand: String,

        /// Standards type (naming, folders, coding)
        #[arg(short, long)]
        type_: Option<String>,

        /// Project name for testing
        #[arg(short, long)]
        project: Option<String>,

        /// Workspace root directory
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Migrate from wst to AutoHelper
    Migrate {
        #[command(subcommand)]
        command: MigrateCommands,
    },

    /// Run quality checks (formatting, linting, compilation, security audit)
    #[command(subcommand, name = "quality-checks")]
    QualityChecks(cli::quality_checks_commands::QualityChecksCommands),

    /// Build the automation tool with quality checks
    ///
    /// Executes cargo build with comprehensive monitoring, metrics collection,
    /// and quality reporting. Enforces zero-warning policy and build time thresholds.
    ///
    /// EXAMPLES:
    ///
    ///   # Basic build with console output
    ///   wst build
    ///
    ///   # Build with JSON report generation
    ///   wst build --report
    ///
    ///   # Build with time threshold check (fails if exceeded)
    ///   wst build --check-threshold 120
    ///
    ///   # Verify build reproducibility
    ///   wst build --verify-reproducible
    ///
    ///   # Combine options
    ///   wst build --report --check-threshold 120
    Build {
        /// Generate JSON build report
        ///
        /// Creates a detailed build report in JSON format containing metrics,
        /// warnings, errors, and dependency information. Report is saved to
        /// automation/logs/build-YYYYMMDD-HHMMSS.json
        #[arg(short, long)]
        should_report: bool,

        /// Check build time threshold in seconds
        ///
        /// Fails the build if compilation time exceeds the specified threshold.
        /// Useful for CI/CD pipelines to enforce build performance requirements.
        ///
        /// Example: wst build --check-threshold 120
        #[arg(short = 't', long, value_name = "SECONDS")]
        check_threshold: Option<f64>,

        /// Verify build reproducibility
        ///
        /// Builds the project twice and compares artifact hashes to ensure
        /// deterministic builds. Fails if hashes don't match.
        #[arg(short = 'v', long)]
        should_verify_reproducible: bool,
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
    ///     - .ai/hooks/
    ///     - projects/
    ///   ignore_extensions:
    ///     - .log
    ///     - .lock
    ///   split_mode: false
    ///
    ///   # dataset-config.toml
    ///   allowlist = ["boilerplates/", "best-practices/", "examples/"]
    ///   blocklist = [".ai/hooks/", "projects/"]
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
        should_split_mode: bool,

        /// Show detailed progress information
        ///
        /// Displays verbose output including file counts, classification details,
        /// and processing status during execution.
        ///
        /// Example: wst dataset-builder --verbose
        #[arg(short, long)]
        is_verbose: bool,
    },

    /// Manage snapshot testing and approvals
    ///
    /// Provides commands for reviewing, approving, and rejecting snapshot changes.
    /// Snapshots are used for regression testing to verify that CLI output and
    /// generated files match expected results.
    ///
    /// EXAMPLES:
    ///
    ///   # Review pending snapshot changes interactively
    ///   wst snapshot review
    ///
    ///   # Review only snapshots matching a pattern
    ///   wst snapshot review --test-name "scaffold*"
    ///
    ///   # Approve all pending snapshots
    ///   wst snapshot accept
    ///
    ///   # Approve only snapshots matching a pattern
    ///   wst snapshot accept --pattern "scaffold*"
    ///
    ///   # Reject all pending snapshots
    ///   wst snapshot reject
    ///
    ///   # Run snapshot tests
    ///   wst snapshot test
    ///
    /// WORKFLOW:
    ///
    ///   1. Run tests: cargo test
    ///   2. Review changes: wst snapshot review
    ///   3. Approve or reject each snapshot
    ///   4. Verify: cargo test
    ///
    /// REQUIREMENTS:
    ///
    ///   - Requirement 6: Explicit Approval Workflow
    ///   - Requirement 22: Snapshot Review Tool
    #[command(subcommand)]
    Snapshot(SnapshotCommands),

    /// Manage release artifacts and publication
    ///
    /// Provides commands for preparing release artifacts including creating semantic version tags,
    /// generating release notes from commit history, building platform-specific binaries,
    /// and verifying artifacts before publication.
    ///
    /// EXAMPLES:
    ///
    ///   # Create a release tag
    ///   wst release create-tag
    ///
    ///   # Generate release notes
    ///   wst release generate-notes
    ///
    ///   # Prepare binaries for all platforms
    ///   wst release prepare-binaries
    ///
    ///   # Verify all artifacts
    ///   wst release verify
    ///
    ///   # Run complete release pipeline
    ///   wst release full
    ///
    ///   # Run pipeline skipping specific steps
    ///   wst release full --skip tag --skip verify
    ///
    /// WORKFLOW:
    ///
    ///   1. Create tag: wst release create-tag
    ///   2. Generate notes: wst release generate-notes
    ///   3. Prepare binaries: wst release prepare-binaries
    ///   4. Verify artifacts: wst release verify
    ///   5. Publish artifacts
    ///
    /// REQUIREMENTS:
    ///
    ///   - Requirement F32-1: Release Tag Creation
    ///   - Requirement F32-2: Release Notes Generation
    ///   - Requirement F32-3: Binary Preparation
    ///   - Requirement F32-4: Public Tool Verification
    #[command(subcommand)]
    Release(ReleaseCommands),
}

#[derive(Subcommand)]
enum SnapshotCommands {
    /// Review pending snapshot changes interactively
    ///
    /// Launches an interactive tool to review and approve/reject snapshot changes.
    /// This is the primary way to manage snapshot approvals.
    Review {
        /// Filter by test name pattern (e.g., "scaffold*")
        #[arg(short, long)]
        test_name: Option<String>,
    },

    /// Approve (accept) pending snapshot changes
    ///
    /// Approves all pending snapshots or snapshots matching a pattern.
    /// Use with caution - this approves without interactive review.
    Accept {
        /// Filter by test name pattern (e.g., "scaffold*")
        #[arg(short, long)]
        pattern: Option<String>,
    },

    /// Reject (discard) pending snapshot changes
    ///
    /// Rejects all pending snapshots or snapshots matching a pattern.
    /// This keeps the current approved snapshots and discards pending changes.
    Reject {
        /// Filter by test name pattern (e.g., "scaffold*")
        #[arg(short, long)]
        pattern: Option<String>,
    },

    /// Run snapshot tests
    ///
    /// Runs snapshot tests and reports results.
    /// Tests will fail if snapshots don't match approved versions.
    Test {
        /// Filter tests by name
        #[arg(short, long)]
        filter: Option<String>,
    },
}

#[derive(Subcommand)]
enum ReleaseCommands {
    /// Create a release tag
    ///
    /// Creates a semantic version tag following the format vX.Y.Z and pushes it to the remote repository.
    CreateTag,

    /// Generate release notes
    ///
    /// Generates release notes from commit history between the previous tag and current tag.
    /// Categorizes commits by type (features, bug fixes, breaking changes, documentation).
    GenerateNotes,

    /// Prepare binaries for release
    ///
    /// Builds platform-specific binaries for Linux, macOS (x86_64 and ARM64), and Windows.
    /// Strips debug symbols, optimizes for size, and generates SHA256 checksums.
    PrepareBinaries,

    /// Verify release artifacts
    ///
    /// Verifies that all artifacts meet quality and functional requirements.
    /// Checks binary version output, help text, test suite, and checksums.
    Verify,

    /// Run the complete release pipeline
    ///
    /// Orchestrates all release operations in sequence:
    /// 1. Create release tag
    /// 2. Generate release notes
    /// 3. Prepare binaries
    /// 4. Verify artifacts
    ///
    /// If any step fails, attempts to rollback previous steps.
    Full {
        /// Steps to skip (e.g., "tag", "notes", "binaries", "verify")
        #[arg(short, long)]
        skip: Option<Vec<String>>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // DEPRECATED: This code uses the deprecated backward_compat module for wst → autohelper migration.
    // The backward_compat module has been moved to automation/deprecated/modules/backward_compat.rs
    // and is re-exported through the cli module for backward compatibility.
    // Please migrate to the new autohelper command structure.
    // See automation/deprecated/DEPRECATION.md for migration guidance.
    #[allow(deprecated)]
    {
        // Detect command name and handle backward compatibility
        let command_name = CommandName::detect();
        let deprecation_config = DeprecationConfig::default();

        // Show deprecation warning if using legacy command
        if command_name.is_legacy() {
            show_deprecation_warning(&deprecation_config);
            check_legacy_flag_requirement(&deprecation_config)
                .map_err(|e: String| anyhow::anyhow!(e))?;
        }

        // Record command usage for migration tracking
        let _ = infrastructure::migration::record_command_usage(command_name.is_legacy()).await;
    }

    let cli = Cli::parse();

    match cli.command {
        Commands::Scaffold {
            name,
            technology,
            location,
            should_skip_deps,
            should_skip_tests,
        } => commands::scaffold::run(
            name,
            technology,
            location,
            should_skip_deps,
            should_skip_tests,
        ),

        Commands::Generate {
            template,
            language,
            name,
            output,
            should_print,
        } => commands::generate::run(template, language, name, output, should_print),

        Commands::Test {
            filter,
            is_verbose,
            should_stop_on_failure,
        } => commands::test::run(filter, is_verbose, should_stop_on_failure),

        Commands::Lint {
            filter,
            should_fix,
            is_verbose,
            should_stop_on_failure,
        } => commands::lint::run(filter, should_fix, is_verbose, should_stop_on_failure),

        Commands::Profile {
            workflow,
            should_report,
            baseline,
            output_dir,
            iterations,
        } => {
            commands::profiling::run(workflow, should_report, baseline, output_dir, iterations)
                .await
        },

        Commands::ValidateSchemas {
            path,
            should_check_breaking,
            should_generate_sdk,
            is_verbose,
        } => commands::validate_schemas::run(
            path,
            should_check_breaking,
            should_generate_sdk,
            is_verbose,
        ),

        Commands::Entity { command } => {
            let handler = commands::entity::EntityCommandHandler::new();
            match command {
                EntityCommands::Add { project, name } => handler.add(&project, name).await,
                EntityCommands::List {
                    project,
                    is_detailed,
                } => handler.list(&project, is_detailed).await,
                EntityCommands::Show { project, entity } => handler.show(&project, &entity).await,
                EntityCommands::Remove {
                    project,
                    entity,
                    should_force,
                } => handler.remove(&project, &entity, should_force).await,
            }
        },

        Commands::Mcp { port, host } => infrastructure::mcp::server::run(host, port).await,

        Commands::Build {
            should_report,
            check_threshold,
            should_verify_reproducible,
        } => commands::build::run(should_report, check_threshold, should_verify_reproducible).await,

        Commands::DatasetBuilder {
            target_dir,
            output_dir,
            config,
            should_split_mode,
            is_verbose,
        } => commands::dataset_builder::run(
            target_dir,
            output_dir,
            config,
            should_split_mode,
            is_verbose,
        ),

        Commands::GenerateCode {
            project,
            should_skip_validation,
            should_skip_approval,
        } => {
            commands::generation::generate(&project, should_skip_validation, should_skip_approval)
                .await
        },

        Commands::Validate { project } => commands::generation::validate(&project).await,

        Commands::Diff { project } => commands::generation::diff(&project).await,

        Commands::Approve { project } => commands::generation::approve(&project).await,

        Commands::Spec { command } => match command {
            SpecCommands::Create {
                project,
                should_force,
            } => commands::spec::create(&project, should_force).await,
            SpecCommands::Review {
                project,
                is_detailed,
            } => commands::spec::review(&project, is_detailed).await,
            SpecCommands::Approve {
                project,
                should_force,
            } => commands::spec::approve(&project, should_force).await,
            SpecCommands::Status {
                project,
                is_detailed,
            } => commands::spec::workflow_status(project, is_detailed).await,
            SpecCommands::Reset {
                project,
                should_force,
            } => commands::spec::workflow_reset(&project, should_force).await,
        },

        Commands::Standards {
            subcommand: _subcommand,
            type_: _type_,
            project: _project,
            workspace: _workspace,
        } => {
            // Disabled: standards module not yet implemented
            println!("Standards command is not yet available");
            Ok(())
        },

        Commands::Migrate { command } => match command {
            MigrateCommands::Check => commands::migrate::check_migration().await,
            MigrateCommands::Run => commands::migrate::run_migration().await,
            MigrateCommands::Rollback => commands::migrate::rollback_migration().await,
            MigrateCommands::Status => commands::migrate::show_migration_status().await,
        },

        Commands::Snapshot(command) => match command {
            SnapshotCommands::Review { test_name } => commands::snapshot::review(test_name),
            SnapshotCommands::Accept { pattern } => commands::snapshot::accept(pattern),
            SnapshotCommands::Reject { pattern } => commands::snapshot::reject(pattern),
            SnapshotCommands::Test { filter } => commands::snapshot::test(filter),
        },

        Commands::QualityChecks(command) => {
            cli::quality_checks_commands::QualityChecksCommandHandler::new()
                .handle(command)
                .await
        },

        Commands::Release(command) => match command {
            ReleaseCommands::CreateTag => commands::release::create_tag().await,
            ReleaseCommands::GenerateNotes => commands::release::generate_notes().await,
            ReleaseCommands::PrepareBinaries => commands::release::prepare_binaries().await,
            ReleaseCommands::Verify => commands::release::verify_artifacts().await,
            ReleaseCommands::Full { skip } => commands::release::run_full_pipeline(skip).await,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::CommandFactory;

    /// Duplicate flags or mismatched argument types in the binary's command tree panic
    /// here instead of when a user runs the affected subcommand.
    #[test]
    fn command_definition_is_consistent() {
        Cli::command().debug_assert();
    }
}
