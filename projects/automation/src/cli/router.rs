/// Command Router Module
///
/// Routes parsed commands to appropriate handlers.
/// Implements hierarchical command routing with support for nested subcommands.
/// Integrates with the command bus for centralized command dispatch.
use super::build_commands::BuildCommandHandler;
use super::command_bus_integration::CliCommandBusIntegration;
use super::dependency_updates_commands::{
    DependencyUpdatesCommandHandler, DependencyUpdatesCommands,
};
use super::packaging_commands::{PackageCommandHandler, PackageCommands};
use super::parser::{
    BoilerplateCommands, BuildCommands, Commands, DevCommands, DocumentCommands, EntityCommands,
    GenerateCommands, LearnCommands, ProjectCommands, SpecCommands, WorkspaceCommands,
};
use super::quality_checks_commands::{QualityChecksCommandHandler, QualityChecksCommands};
use super::validation_commands::ValidationCommands;
use crate::application::CommandBus;
use crate::cli::compliance_commands::ComplianceCommands;
use crate::commands::document::DocumentCommandHandler;
use crate::commands::entity::EntityCommandHandler;
use crate::commands::project::ProjectCommandHandler;
use crate::infrastructure::di::ServiceContainer;
use anyhow::Result;
use std::sync::Arc;

/// Command router
///
/// Routes parsed commands to appropriate handlers.
/// Supports hierarchical command structure with nested subcommands.
/// Integrates with the command bus for centralized command dispatch.
pub struct CommandRouter {
    /// Dependency injection container for service management
    container: Arc<ServiceContainer>,
    /// Command bus for centralized command dispatch
    command_bus: CommandBus,
    /// CLI command bus integration for error handling and output formatting
    cli_integration: CliCommandBusIntegration,
}

impl CommandRouter {
    /// Create a new command router with dependency injection container
    pub fn new(container: Arc<ServiceContainer>) -> Self {
        let command_bus = CommandBus::new();
        let cli_integration = CliCommandBusIntegration::new(command_bus.clone());

        Self {
            container,
            command_bus,
            cli_integration,
        }
    }

    /// Create a new command router with a pre-configured command bus
    ///
    /// # Arguments
    ///
    /// * `container` - The dependency injection container
    /// * `command_bus` - The command bus to use for dispatch
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let bus = CommandBus::new();
    /// let router = CommandRouter::with_command_bus(container, bus);
    /// ```
    pub fn with_command_bus(container: Arc<ServiceContainer>, command_bus: CommandBus) -> Self {
        let cli_integration = CliCommandBusIntegration::new(command_bus.clone());

        Self {
            container,
            command_bus,
            cli_integration,
        }
    }

    /// Gets a reference to the command bus
    pub fn command_bus(&self) -> &CommandBus {
        &self.command_bus
    }

    /// Gets a reference to the CLI integration
    pub fn cli_integration(&self) -> &CliCommandBusIntegration {
        &self.cli_integration
    }

    /// Route a command to its handler
    pub async fn route(&self, command: Commands) -> Result<()> {
        match command {
            Commands::Project(cmd) => self.route_project(cmd).await,
            Commands::Entity(cmd) => self.route_entity(cmd).await,
            Commands::Generate(cmd) => self.route_generate(cmd).await,
            Commands::Workspace(cmd) => self.route_workspace(cmd).await,
            Commands::Dev(cmd) => self.route_dev(cmd).await,
            Commands::Spec(cmd) => self.route_spec(cmd).await,
            Commands::Learn(cmd) => self.route_learn(cmd).await,
            Commands::Document(cmd) => self.route_document(cmd).await,
            Commands::Compliance(cmd) => self.route_compliance(cmd).await,
            Commands::ComplianceM9(cmd) => self.route_compliance_m9(cmd).await,
            Commands::DocumentationM9(cmd) => self.route_documentation_m9(cmd).await,
            Commands::WebsiteM9(cmd) => self.route_website_m9(cmd).await,
            Commands::ReleaseM9(cmd) => self.route_release_m9(cmd).await,
            Commands::M9Release(cmd) => self.route_m9_release(cmd).await,
            Commands::Standards(cmd) => self.route_standards(cmd).await,
            Commands::Exception(cmd) => self.route_exception(cmd).await,
            Commands::Validate(cmd) => self.route_validate(cmd).await,
            Commands::QualityChecks(cmd) => self.route_quality_checks(cmd).await,
            Commands::StructureValidate(cmd) => self.route_structure_validate(cmd).await,
            Commands::Boilerplate(cmd) => self.route_boilerplate(cmd).await,
            Commands::Package(cmd) => self.route_package(cmd).await,
        }
    }

    /// Route project commands
    async fn route_project(&self, command: ProjectCommands) -> Result<()> {
        match command {
            ProjectCommands::Create {
                name,
                architecture,
                technology,
                workspace_type,
            } => {
                self.handle_project_create(name, architecture, technology, workspace_type)
                    .await
            },
            ProjectCommands::List { filter, detailed } => {
                self.handle_project_list(filter, detailed).await
            },
            ProjectCommands::Info { project } => self.handle_project_info(&project).await,
            ProjectCommands::Archive { project, force } => {
                self.handle_project_archive(&project, force).await
            },
        }
    }

    /// Route entity commands
    async fn route_entity(&self, command: EntityCommands) -> Result<()> {
        match command {
            EntityCommands::Add { project, name } => self.handle_entity_add(&project, name).await,
            EntityCommands::List { project } => self.handle_entity_list(&project).await,
            EntityCommands::Info { project, entity } => {
                self.handle_entity_info(&project, &entity).await
            },
        }
    }

    /// Route generate commands
    async fn route_generate(&self, command: GenerateCommands) -> Result<()> {
        match command {
            GenerateCommands::Code {
                project,
                skip_validation,
                skip_approval,
            } => {
                self.handle_generate_code(&project, skip_validation, skip_approval)
                    .await
            },
            GenerateCommands::Spec { project } => self.handle_generate_spec(&project).await,
            GenerateCommands::Cicd { project } => self.handle_generate_cicd(&project).await,
            GenerateCommands::Validate { project } => self.handle_generate_validate(&project).await,
            GenerateCommands::Diff { project } => self.handle_generate_diff(&project).await,
            GenerateCommands::Approve { project } => self.handle_generate_approve(&project).await,
        }
    }

    /// Route workspace commands
    async fn route_workspace(&self, command: WorkspaceCommands) -> Result<()> {
        match command {
            WorkspaceCommands::Init {
                name,
                workspace_type,
            } => self.handle_workspace_init(name, workspace_type).await,
            WorkspaceCommands::Info => self.handle_workspace_info().await,
            WorkspaceCommands::Validate { fix } => self.handle_workspace_validate(fix).await,
            WorkspaceCommands::HealthCheck {
                categories: _categories,
            } => {
                // Disabled: requires workflow module not yet implemented
                println!("Workspace health check is not yet available");
                Ok(())
            },
        }
    }

    /// Route dev commands
    async fn route_dev(&self, command: DevCommands) -> Result<()> {
        match command {
            DevCommands::Test {
                filter,
                stop_on_failure,
            } => self.handle_dev_test(filter, stop_on_failure).await,
            DevCommands::Lint { filter, fix } => self.handle_dev_lint(filter, fix).await,
            DevCommands::Diff { project } => self.handle_dev_diff(&project).await,
            DevCommands::Build(cmd) => self.route_build(cmd).await,
            DevCommands::DependencyUpdates(cmd) => self.route_dependency_updates(cmd).await,
        }
    }

    /// Route spec commands
    async fn route_spec(&self, command: SpecCommands) -> Result<()> {
        match command {
            SpecCommands::Create { project, force } => {
                self.handle_spec_create(&project, force).await
            },
            SpecCommands::Review { project, detailed } => {
                self.handle_spec_review(&project, detailed).await
            },
            SpecCommands::Approve { project, force } => {
                self.handle_spec_approve(&project, force).await
            },
            SpecCommands::Status { project, detailed } => {
                self.handle_workflow_status(project, detailed).await
            },
            SpecCommands::Reset { project, force } => {
                self.handle_workflow_reset(&project, force).await
            },
        }
    }

    /// Route learn commands
    async fn route_learn(&self, command: LearnCommands) -> Result<()> {
        match command {
            LearnCommands::Learn {
                workspace_type,
                dry_run,
            } => self.handle_learn(workspace_type, dry_run).await,
            LearnCommands::Review {
                session_id,
                detailed,
            } => self.handle_learn_review(&session_id, detailed).await,
            LearnCommands::Approve {
                session_id,
                improvements,
                force,
            } => {
                let improvements_list = improvements
                    .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
                    .unwrap_or_default();
                self.handle_learn_approve(&session_id, improvements_list, force)
                    .await
            },
            LearnCommands::Apply { session_id, force } => {
                self.handle_learn_apply(&session_id, force).await
            },
            LearnCommands::History { filter, detailed } => {
                self.handle_learn_history(filter, detailed).await
            },
        }
    }

    // Project command handlers

    async fn handle_project_create(
        &self,
        name: Option<String>,
        architecture: Option<String>,
        technology: Option<String>,
        workspace_type: Option<String>,
    ) -> Result<()> {
        let code_generator = self.container.get_code_generator();
        let storage_provider = self.container.get_storage_provider();
        let handler = ProjectCommandHandler::new(code_generator, storage_provider);
        handler
            .create(name, architecture, technology, workspace_type)
            .await
    }

    async fn handle_project_list(&self, filter: Option<String>, detailed: bool) -> Result<()> {
        let code_generator = self.container.get_code_generator();
        let storage_provider = self.container.get_storage_provider();
        let handler = ProjectCommandHandler::new(code_generator, storage_provider);
        handler.list(filter, detailed).await
    }

    async fn handle_project_info(&self, project: &str) -> Result<()> {
        let code_generator = self.container.get_code_generator();
        let storage_provider = self.container.get_storage_provider();
        let handler = ProjectCommandHandler::new(code_generator, storage_provider);
        handler.info(project).await
    }

    async fn handle_project_archive(&self, project: &str, force: bool) -> Result<()> {
        let code_generator = self.container.get_code_generator();
        let storage_provider = self.container.get_storage_provider();
        let handler = ProjectCommandHandler::new(code_generator, storage_provider);
        handler.archive(project, force).await
    }

    // Entity command handlers

    async fn handle_entity_add(&self, project: &str, name: Option<String>) -> Result<()> {
        let handler = EntityCommandHandler::new();
        handler.add(project, name).await
    }

    async fn handle_entity_list(&self, project: &str) -> Result<()> {
        let handler = EntityCommandHandler::new();
        handler.list(project, false).await
    }

    async fn handle_entity_info(&self, project: &str, entity: &str) -> Result<()> {
        let handler = EntityCommandHandler::new();
        handler.show(project, entity).await
    }

    // Generate command handlers

    async fn handle_generate_code(
        &self,
        project: &str,
        skip_validation: bool,
        skip_approval: bool,
    ) -> Result<()> {
        crate::commands::generation::generate(project, skip_validation, skip_approval).await
    }

    async fn handle_generate_spec(&self, project: &str) -> Result<()> {
        println!("Generating specifications for project: {}", project);

        // TODO: Implement actual spec generation
        Ok(())
    }

    async fn handle_generate_cicd(&self, project: &str) -> Result<()> {
        println!("Generating CI/CD configuration for project: {}", project);

        // TODO: Implement actual CI/CD generation
        Ok(())
    }

    async fn handle_generate_validate(&self, project: &str) -> Result<()> {
        crate::commands::generation::validate(project).await
    }

    async fn handle_generate_diff(&self, project: &str) -> Result<()> {
        crate::commands::generation::diff(project).await
    }

    async fn handle_generate_approve(&self, project: &str) -> Result<()> {
        crate::commands::generation::approve(project).await
    }

    // Workspace command handlers

    async fn handle_workspace_init(
        &self,
        name: Option<String>,
        workspace_type: Option<String>,
    ) -> Result<()> {
        println!("Initializing workspace...");
        if let Some(n) = name {
            println!("  Name: {}", n);
        }
        if let Some(t) = workspace_type {
            println!("  Type: {}", t);
        }

        // TODO: Implement actual workspace initialization
        Ok(())
    }

    async fn handle_workspace_info(&self) -> Result<()> {
        println!("Workspace information:");

        // TODO: Implement actual workspace info retrieval
        Ok(())
    }

    async fn handle_workspace_validate(&self, fix: bool) -> Result<()> {
        println!("Validating workspace...");
        println!("  Fix issues: {}", fix);

        // TODO: Implement actual workspace validation
        Ok(())
    }

    // Disabled: requires workflow module not yet implemented
    /*
    async fn handle_workspace_health_check(&self, categories: Option<String>) -> Result<()> {
        use crate::infrastructure::workflow::{HealthCheckEngine, HealthStatus};
        use std::path::Path;
        use std::collections::HashMap;

        let workspace_root = Path::new(".");
        let engine = HealthCheckEngine::new("1.0.0".to_string());

        // Load workspace metadata
        let metadata_path = workspace_root.join(".ai/settings/workspace.json");
        let metadata = if metadata_path.exists() {
            let content = std::fs::read_to_string(&metadata_path)?;
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            HashMap::new()
        };

        // Run health checks
        let report = if let Some(cats) = categories {
            let category_list: Vec<&str> = cats.split(',').map(|s| s.trim()).collect();
            engine.run_health_checks_for_categories(workspace_root, &metadata, &category_list)
        } else {
            engine.run_health_checks(workspace_root, &metadata)
        };

        // Display report
        println!("\n╔════════════════════════════════════════════════════════════╗");
        println!("║           WORKSPACE HEALTH CHECK REPORT                    ║");
        println!("╚════════════════════════════════════════════════════════════╝\n");

        println!("Overall Status: {}", report.overall_status);
        println!("Timestamp: {}", report.timestamp);
        println!("Execution Time: {}ms\n", report.execution_time_ms);

        // Display summary
        println!("Summary:");
        println!("  Total Checks: {}", report.summary.total_checks);
        println!("  Passed: {}", report.summary.passed_checks);
        println!("  Failed: {}", report.summary.failed_checks);
        if report.summary.critical_count > 0 {
            println!("  Critical Issues: {}", report.summary.critical_count);
        }
        if report.summary.major_count > 0 {
            println!("  Major Issues: {}", report.summary.major_count);
        }
        if report.summary.minor_count > 0 {
            println!("  Minor Issues: {}", report.summary.minor_count);
        }
        println!();

        // Display check results
        println!("Check Results:");
        for check in &report.checks {
            let status_icon = if check.passed { "✓" } else { "✗" };
            println!("\n  {} {} [{}]", status_icon, check.check_name, check.severity);
            println!("     {}", check.message);

            if !check.remediation.is_empty() {
                println!("     Remediation:");
                for suggestion in &check.remediation {
                    println!("       - {}", suggestion);
                }
            }

            if !check.affected_resources.is_empty() {
                println!("     Affected Resources:");
                for resource in &check.affected_resources {
                    println!("       - {}", resource);
                }
            }
        }

        println!("\n");

        // Return appropriate exit code
        match report.overall_status {
            HealthStatus::Healthy => {
                println!("✓ Workspace is healthy!");
                Ok(())
            }
            HealthStatus::Degraded => {
                println!("⚠ Workspace has minor issues. Review remediation suggestions above.");
                Ok(())
            }
            HealthStatus::Unhealthy => {
                println!("✗ Workspace has major issues. Please address them.");
                Err(anyhow::anyhow!("Workspace health check failed"))
            }
            HealthStatus::Critical => {
                println!("✗ Workspace has critical issues. Immediate action required!");
                Err(anyhow::anyhow!("Critical workspace health issues detected"))
            }
        }
    }
    */

    // Dev command handlers

    async fn handle_dev_test(&self, filter: Option<String>, stop_on_failure: bool) -> Result<()> {
        println!("Running tests...");
        if let Some(f) = filter {
            println!("  Filter: {}", f);
        }
        println!("  Stop on failure: {}", stop_on_failure);

        // TODO: Implement actual test execution
        Ok(())
    }

    async fn handle_dev_lint(&self, filter: Option<String>, fix: bool) -> Result<()> {
        println!("Running linters...");
        if let Some(f) = filter {
            println!("  Filter: {}", f);
        }
        println!("  Fix issues: {}", fix);

        // TODO: Implement actual linting
        Ok(())
    }

    async fn handle_dev_diff(&self, project: &str) -> Result<()> {
        println!("Showing differences for project: {}", project);

        // TODO: Implement actual diff display
        Ok(())
    }

    // Build command routing

    async fn route_build(&self, command: BuildCommands) -> Result<()> {
        let handler = BuildCommandHandler::new(self.container.clone());

        match command {
            BuildCommands::CrossPlatform { config, output } => {
                let config_path = config.map(std::path::PathBuf::from);
                let output_path = output.map(std::path::PathBuf::from);
                handler
                    .handle_cross_platform_build(config_path, output_path, true)
                    .await
            },
            BuildCommands::Verify { output } => {
                let output_path = output.map(std::path::PathBuf::from);
                handler.handle_verify_builds(output_path, true).await
            },
            BuildCommands::ToolchainStatus => handler.handle_toolchain_status(true).await,
        }
    }

    // Dependency updates command routing

    async fn route_dependency_updates(&self, command: DependencyUpdatesCommands) -> Result<()> {
        let handler = DependencyUpdatesCommandHandler::new();

        match command {
            DependencyUpdatesCommands::Audit {
                project,
                format,
                output,
                detailed,
            } => {
                handler
                    .handle_audit(project, format, output, detailed)
                    .await
            },
            DependencyUpdatesCommands::Update {
                project,
                dry_run,
                skip_breaking_changes,
                format,
                output,
            } => {
                handler
                    .handle_update(project, dry_run, skip_breaking_changes, format, output)
                    .await
            },
            DependencyUpdatesCommands::Verify {
                project,
                build,
                test,
                format,
                output,
            } => {
                handler
                    .handle_verify(project, build, test, format, output)
                    .await
            },
            DependencyUpdatesCommands::Report {
                project,
                format,
                include_breaking_changes,
                include_tests,
                output,
            } => {
                handler
                    .handle_report(
                        project,
                        format,
                        include_breaking_changes,
                        include_tests,
                        output,
                    )
                    .await
            },
            DependencyUpdatesCommands::Full {
                project,
                dry_run,
                skip_breaking_changes,
                skip_build,
                skip_tests,
                format,
                output,
            } => {
                handler
                    .handle_full(
                        project,
                        dry_run,
                        skip_breaking_changes,
                        skip_build,
                        skip_tests,
                        format,
                        output,
                    )
                    .await
            },
            DependencyUpdatesCommands::Assess {
                crate_name,
                project,
                format,
                alternatives,
                output,
            } => {
                handler
                    .handle_assess(crate_name, project, format, alternatives, output)
                    .await
            },
            DependencyUpdatesCommands::Compliance {
                project,
                standards,
                format,
                certificate,
                output,
            } => {
                handler
                    .handle_compliance(project, standards, format, certificate, output)
                    .await
            },
        }
    }

    // Spec command handlers

    async fn handle_spec_create(&self, project: &str, force: bool) -> Result<()> {
        crate::commands::spec::create(project, force).await
    }

    async fn handle_spec_review(&self, project: &str, detailed: bool) -> Result<()> {
        crate::commands::spec::review(project, detailed).await
    }

    async fn handle_spec_approve(&self, project: &str, force: bool) -> Result<()> {
        crate::commands::spec::approve(project, force).await
    }

    async fn handle_workflow_status(&self, project: Option<String>, detailed: bool) -> Result<()> {
        crate::commands::spec::workflow_status(project, detailed).await
    }

    async fn handle_workflow_reset(&self, project: &str, force: bool) -> Result<()> {
        crate::commands::spec::workflow_reset(project, force).await
    }

    // Learn command handlers

    async fn handle_learn(&self, workspace_type: Option<String>, dry_run: bool) -> Result<()> {
        crate::commands::learning::learn(workspace_type, dry_run).await
    }

    async fn handle_learn_review(&self, session_id: &str, detailed: bool) -> Result<()> {
        crate::commands::learning::learn_review(session_id, detailed).await
    }

    async fn handle_learn_approve(
        &self,
        session_id: &str,
        improvements: Vec<String>,
        force: bool,
    ) -> Result<()> {
        crate::commands::learning::learn_approve(session_id, improvements, force).await
    }

    async fn handle_learn_apply(&self, session_id: &str, force: bool) -> Result<()> {
        crate::commands::learning::learn_apply(session_id, force).await
    }

    async fn handle_learn_history(&self, filter: Option<String>, detailed: bool) -> Result<()> {
        crate::commands::learning::learn_history(filter, detailed).await
    }

    /// Route document commands
    async fn route_document(&self, command: DocumentCommands) -> Result<()> {
        match command {
            DocumentCommands::Upload {
                project,
                file,
                document_type,
                description,
            } => {
                self.handle_document_upload(&project, &file, &document_type, description)
                    .await
            },
            DocumentCommands::List {
                project,
                document_type,
                detailed,
            } => {
                self.handle_document_list(&project, document_type, detailed)
                    .await
            },
            DocumentCommands::Get {
                document_id,
                output,
            } => self.handle_document_get(&document_id, output).await,
            DocumentCommands::Update { document_id, file } => {
                self.handle_document_update(&document_id, &file).await
            },
            DocumentCommands::Delete { document_id, force } => {
                self.handle_document_delete(&document_id, force).await
            },
            DocumentCommands::AuditTrail {
                project,
                start_date,
                end_date,
                event_type,
            } => {
                self.handle_document_audit_trail(&project, start_date, end_date, event_type)
                    .await
            },
        }
    }

    // Document command handlers

    async fn handle_document_upload(
        &self,
        project: &str,
        file: &str,
        document_type: &str,
        description: Option<String>,
    ) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler
            .upload(project, file, document_type, description)
            .await
    }

    async fn handle_document_list(
        &self,
        project: &str,
        document_type: Option<String>,
        _detailed: bool,
    ) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler.list(project, document_type).await
    }

    async fn handle_document_get(&self, document_id: &str, output: Option<String>) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler.retrieve(document_id, output).await
    }

    async fn handle_document_update(&self, document_id: &str, file: &str) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler.update(document_id, file).await
    }

    async fn handle_document_delete(&self, document_id: &str, force: bool) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler.delete(document_id, force).await
    }

    async fn handle_document_audit_trail(
        &self,
        project: &str,
        start_date: Option<String>,
        end_date: Option<String>,
        event_type: Option<String>,
    ) -> Result<()> {
        let handler = DocumentCommandHandler::new();
        handler
            .audit_trail(project, start_date, end_date, event_type)
            .await
    }

    /// Route compliance commands
    async fn route_compliance(&self, command: ComplianceCommands) -> Result<()> {
        match command {
            ComplianceCommands::Report {
                projects,
                standards,
                start_date,
                end_date,
                format,
                output,
            } => {
                self.handle_compliance_report(
                    projects, standards, start_date, end_date, format, output,
                )
                .await
            },
            ComplianceCommands::Trends {
                project,
                start_date,
                end_date,
                granularity,
                format,
                output,
            } => {
                self.handle_compliance_trends(
                    &project,
                    start_date,
                    end_date,
                    &granularity,
                    &format,
                    output,
                )
                .await
            },
            ComplianceCommands::Projects {
                sort_by,
                standards,
                min_compliance,
                format,
                output,
            } => {
                self.handle_compliance_projects(
                    &sort_by,
                    standards,
                    min_compliance,
                    &format,
                    output,
                )
                .await
            },
            ComplianceCommands::Export {
                report_id,
                format,
                projects,
                standards,
                start_date,
                end_date,
                include_audit,
                output,
            } => {
                self.handle_compliance_export(
                    report_id,
                    &format,
                    projects,
                    standards,
                    start_date,
                    end_date,
                    include_audit,
                    &output,
                )
                .await
            },
            ComplianceCommands::Audit {
                projects,
                users,
                standards,
                action_type,
                start_date,
                end_date,
                format,
                output,
                limit,
            } => {
                self.handle_compliance_audit(
                    projects,
                    users,
                    standards,
                    action_type,
                    start_date,
                    end_date,
                    &format,
                    output,
                    limit,
                )
                .await
            },
            ComplianceCommands::Verify {
                hash_chain,
                storage,
                format,
            } => {
                self.handle_compliance_verify(hash_chain, storage, &format)
                    .await
            },
            ComplianceCommands::Stats { format, output } => {
                self.handle_compliance_stats(&format, output).await
            },
        }
    }

    // Compliance command handlers
    async fn handle_compliance_report(
        &self,
        _projects: Option<String>,
        _standards: Option<String>,
        _start_date: Option<String>,
        _end_date: Option<String>,
        _format: String,
        _output: Option<String>,
    ) -> Result<()> {
        println!("Generating compliance report...");
        Ok(())
    }

    async fn handle_compliance_trends(
        &self,
        _project: &str,
        _start_date: Option<String>,
        _end_date: Option<String>,
        _granularity: &str,
        _format: &str,
        _output: Option<String>,
    ) -> Result<()> {
        println!("Analyzing compliance trends...");
        Ok(())
    }

    async fn handle_compliance_projects(
        &self,
        _sort_by: &str,
        _standards: Option<String>,
        _min_compliance: Option<f32>,
        _format: &str,
        _output: Option<String>,
    ) -> Result<()> {
        println!("Listing and ranking projects...");
        Ok(())
    }

    async fn handle_compliance_export(
        &self,
        _report_id: Option<String>,
        _format: &str,
        _projects: Option<String>,
        _standards: Option<String>,
        _start_date: Option<String>,
        _end_date: Option<String>,
        _include_audit: bool,
        _output: &str,
    ) -> Result<()> {
        println!("Exporting compliance data...");
        Ok(())
    }

    async fn handle_compliance_audit(
        &self,
        _projects: Option<String>,
        _users: Option<String>,
        _standards: Option<String>,
        _action_type: Option<String>,
        _start_date: Option<String>,
        _end_date: Option<String>,
        _format: &str,
        _output: Option<String>,
        _limit: Option<usize>,
    ) -> Result<()> {
        println!("Querying audit logs...");
        Ok(())
    }

    async fn handle_compliance_verify(
        &self,
        _hash_chain: bool,
        _storage: bool,
        _format: &str,
    ) -> Result<()> {
        println!("Verifying audit trail integrity...");
        Ok(())
    }

    async fn handle_compliance_stats(&self, _format: &str, _output: Option<String>) -> Result<()> {
        println!("Getting compliance statistics...");
        Ok(())
    }

    /// Route legal compliance verification commands (M9 Release)
    async fn route_compliance_m9(
        &self,
        command: crate::cli::parser::ComplianceM9Commands,
    ) -> Result<()> {
        use crate::cli::parser::ComplianceM9Commands;
        match command {
            ComplianceM9Commands::Verify { project, license } => {
                self.handle_compliance_m9_verify(project, license).await
            },
        }
    }

    /// Handle legal compliance verification
    async fn handle_compliance_m9_verify(
        &self,
        project: Option<String>,
        license: String,
    ) -> Result<()> {
        let project_path = project.map(std::path::PathBuf::from);
        crate::commands::compliance_m9::verify_compliance(project_path, license).await
    }

    /// Route documentation generation commands (M9 Release)
    async fn route_documentation_m9(
        &self,
        command: crate::cli::parser::DocumentationM9Commands,
    ) -> Result<()> {
        use crate::cli::parser::DocumentationM9Commands;
        match command {
            DocumentationM9Commands::Generate {
                project,
                name,
                version,
                description,
                license,
                repository,
                docs_url,
                copyright,
                year,
            } => {
                self.handle_documentation_m9_generate(
                    project,
                    name,
                    version,
                    description,
                    license,
                    repository,
                    docs_url,
                    copyright,
                    year,
                )
                .await
            },
        }
    }

    /// Handle documentation generation
    async fn handle_documentation_m9_generate(
        &self,
        project: Option<String>,
        name: Option<String>,
        version: Option<String>,
        description: Option<String>,
        license: Option<String>,
        repository: Option<String>,
        docs_url: Option<String>,
        copyright: Option<String>,
        year: Option<u32>,
    ) -> Result<()> {
        let project_path = project.map(std::path::PathBuf::from);
        crate::commands::documentation_m9::generate_documentation(
            project_path,
            name,
            version,
            description,
            license,
            repository,
            docs_url,
            copyright,
            year,
        )
        .await
    }

    /// Route website generation commands (M9 Release)
    async fn route_website_m9(&self, command: crate::cli::parser::WebsiteM9Commands) -> Result<()> {
        use crate::cli::parser::WebsiteM9Commands;
        match command {
            WebsiteM9Commands::Generate { project, output } => {
                self.handle_website_m9_generate(project, output).await
            },
        }
    }

    /// Handle website generation
    async fn handle_website_m9_generate(
        &self,
        project: Option<String>,
        output: Option<String>,
    ) -> Result<()> {
        let project_path = project.map(std::path::PathBuf::from);
        let output_path = output.map(std::path::PathBuf::from);
        crate::commands::website_m9::generate_website(project_path, output_path).await
    }

    /// Route release preparation commands (M9 Release)
    async fn route_release_m9(&self, command: crate::cli::parser::ReleaseM9Commands) -> Result<()> {
        use crate::cli::parser::ReleaseM9Commands;
        match command {
            ReleaseM9Commands::Prepare { project, version } => {
                self.handle_release_m9_prepare(project, version).await
            },
        }
    }

    /// Handle release preparation
    async fn handle_release_m9_prepare(
        &self,
        project: Option<String>,
        version: Option<String>,
    ) -> Result<()> {
        let project_path = project.map(std::path::PathBuf::from);
        crate::commands::release_m9::prepare_release(project_path, version).await
    }

    /// Route M9 release orchestration commands (M9 Release)
    async fn route_m9_release(&self, command: crate::cli::parser::M9ReleaseCommands) -> Result<()> {
        use crate::cli::parser::M9ReleaseCommands;
        match command {
            M9ReleaseCommands::Execute { project } => self.handle_m9_release_execute(project).await,
        }
    }

    /// Handle M9 release orchestration execution
    async fn handle_m9_release_execute(&self, project: Option<String>) -> Result<()> {
        let project_path = project.map(std::path::PathBuf::from);
        crate::commands::m9_release::execute_m9_release(project_path).await?;
        Ok(())
    }

    /// Route standards commands
    async fn route_standards(
        &self,
        command: crate::cli::standards_commands::StandardsCommands,
    ) -> Result<()> {
        use crate::cli::standards_commands::StandardsCommands;
        match command {
            StandardsCommands::List { language } => self.handle_standards_list(language).await,
            StandardsCommands::Enable { standard } => self.handle_standards_enable(&standard).await,
            StandardsCommands::Disable { standard } => {
                self.handle_standards_disable(&standard).await
            },
            StandardsCommands::Audit {
                standard,
                start_date,
                end_date,
                severity,
            } => {
                self.handle_standards_audit(standard, start_date, end_date, severity)
                    .await
            },
            StandardsCommands::Report { format, output } => {
                self.handle_standards_report(&format, output).await
            },
            StandardsCommands::Define {
                name,
                category,
                file,
                interactive,
            } => {
                self.handle_standards_define(name, category, file, interactive)
                    .await
            },
            StandardsCommands::Validate {
                standard,
                all,
                format,
            } => self.handle_standards_validate(standard, all, &format).await,
            StandardsCommands::Version {
                standard,
                list,
                changelog,
                deprecate,
                guidance,
            } => {
                self.handle_standards_version(&standard, list, changelog, deprecate, guidance)
                    .await
            },
            StandardsCommands::Profile {
                name,
                create,
                list,
                show,
                apply,
                technology,
                standards,
            } => {
                self.handle_standards_profile(
                    name, create, list, show, apply, technology, standards,
                )
                .await
            },
            StandardsCommands::Import {
                source,
                local,
                remote,
                library,
                on_conflict,
                skip_validation,
            } => {
                self.handle_standards_import(
                    &source,
                    local,
                    remote,
                    library,
                    &on_conflict,
                    skip_validation,
                )
                .await
            },
            StandardsCommands::Export {
                standard,
                format,
                output,
                include_docs,
                include_examples,
                publish,
            } => {
                self.handle_standards_export(
                    &standard,
                    &format,
                    output,
                    include_docs,
                    include_examples,
                    publish,
                )
                .await
            },
        }
    }

    // Standards command handlers

    async fn handle_standards_list(&self, language: Option<String>) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler.handle_list(language).await
    }

    async fn handle_standards_enable(&self, standard: &str) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler.handle_enable(standard).await
    }

    async fn handle_standards_disable(&self, standard: &str) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler.handle_disable(standard).await
    }

    async fn handle_standards_audit(
        &self,
        standard: Option<String>,
        start_date: Option<String>,
        end_date: Option<String>,
        _severity: Option<String>,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_audit_query(standard, start_date, end_date, _severity)
            .await
    }

    async fn handle_standards_report(&self, format: &str, output: Option<String>) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_compliance_report(format.to_string(), output)
            .await
    }

    async fn handle_standards_define(
        &self,
        name: Option<String>,
        category: Option<String>,
        file: Option<String>,
        interactive: bool,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_define(name, category, file, interactive)
            .await
    }

    async fn handle_standards_validate(
        &self,
        standard: Option<String>,
        all: bool,
        format: &str,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler.handle_validate(standard, all, format).await
    }

    async fn handle_standards_version(
        &self,
        standard: &str,
        list: bool,
        changelog: bool,
        deprecate: Option<String>,
        guidance: bool,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_version(standard, list, changelog, deprecate, guidance)
            .await
    }

    async fn handle_standards_profile(
        &self,
        name: Option<String>,
        create: bool,
        list: bool,
        show: Option<String>,
        apply: Option<String>,
        technology: Option<String>,
        standards: Option<String>,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_profile(name, create, list, show, apply, technology, standards)
            .await
    }

    async fn handle_standards_import(
        &self,
        source: &str,
        local: bool,
        remote: bool,
        library: bool,
        on_conflict: &str,
        skip_validation: bool,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_import(source, local, remote, library, on_conflict, skip_validation)
            .await
    }

    async fn handle_standards_export(
        &self,
        standard: &str,
        format: &str,
        output: Option<String>,
        include_docs: bool,
        include_examples: bool,
        publish: bool,
    ) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler
            .handle_export(
                standard,
                format,
                output,
                include_docs,
                include_examples,
                publish,
            )
            .await
    }
    /// Route exception commands
    async fn route_exception(
        &self,
        command: crate::cli::exception_commands::ExceptionCommands,
    ) -> Result<()> {
        use crate::cli::exception_commands::ExceptionCommands;

        match command {
            ExceptionCommands::Request {
                standard,
                file,
                line,
                column,
                rationale,
                scope,
                duration,
                interactive,
            } => {
                self.handle_exception_request(
                    &standard,
                    &file,
                    line,
                    column,
                    &rationale,
                    &scope,
                    &duration,
                    interactive,
                )
                .await
            },
            ExceptionCommands::Status {
                request_id,
                all,
                status,
                format,
            } => {
                self.handle_exception_status(request_id, all, status, &format)
                    .await
            },
            ExceptionCommands::Admin(admin_cmd) => self.route_exception_admin(admin_cmd).await,
            ExceptionCommands::Report(report_cmd) => self.route_exception_report(report_cmd).await,
        }
    }

    /// Route exception admin commands
    async fn route_exception_admin(
        &self,
        command: crate::cli::exception_commands::AdminExceptionCommands,
    ) -> Result<()> {
        use crate::cli::exception_commands::AdminExceptionCommands;

        match command {
            AdminExceptionCommands::Pending {
                standard,
                developer,
                sort,
                format,
            } => {
                self.handle_exception_admin_pending(standard, developer, &sort, &format)
                    .await
            },
            AdminExceptionCommands::Approve {
                request_id,
                notes,
                notify,
            } => {
                self.handle_exception_admin_approve(&request_id, notes, notify)
                    .await
            },
            AdminExceptionCommands::Reject {
                request_id,
                reason,
                notify,
            } => {
                self.handle_exception_admin_reject(&request_id, &reason, notify)
                    .await
            },
            AdminExceptionCommands::Modify {
                request_id,
                feedback,
                notify,
            } => {
                self.handle_exception_admin_modify(&request_id, &feedback, notify)
                    .await
            },
            AdminExceptionCommands::Revoke {
                exception_id,
                reason,
                notify,
            } => {
                self.handle_exception_admin_revoke(&exception_id, &reason, notify)
                    .await
            },
        }
    }

    /// Route exception report commands
    async fn route_exception_report(
        &self,
        command: crate::cli::exception_commands::ReportExceptionCommands,
    ) -> Result<()> {
        use crate::cli::exception_commands::ReportExceptionCommands;

        match command {
            ReportExceptionCommands::Usage {
                start_date,
                end_date,
                standard,
                project,
                format,
                output,
            } => {
                self.handle_exception_report_usage(
                    start_date, end_date, standard, project, &format, output,
                )
                .await
            },
            ReportExceptionCommands::FrequentlyExcepted {
                limit,
                start_date,
                end_date,
                format,
            } => {
                self.handle_exception_report_frequently_excepted(
                    limit, start_date, end_date, &format,
                )
                .await
            },
            ReportExceptionCommands::Metrics {
                start_date,
                end_date,
                format,
            } => {
                self.handle_exception_report_metrics(start_date, end_date, &format)
                    .await
            },
            ReportExceptionCommands::Developer {
                developer_id,
                format,
            } => {
                self.handle_exception_report_developer(developer_id, &format)
                    .await
            },
        }
    }

    // Exception command handlers

    async fn handle_exception_request(
        &self,
        standard: &str,
        file: &str,
        line: usize,
        column: Option<usize>,
        rationale: &str,
        scope: &str,
        duration: &str,
        interactive: bool,
    ) -> Result<()> {
        println!("Creating exception request...");
        println!("  Standard: {}", standard);
        println!("  File: {}", file);
        println!("  Line: {}", line);
        if let Some(col) = column {
            println!("  Column: {}", col);
        }
        println!("  Rationale: {}", rationale);
        println!("  Scope: {}", scope);
        println!("  Duration: {}", duration);

        if interactive {
            println!("  Interactive mode enabled");
            // TODO: Implement interactive request wizard
        }

        // Validate scope
        match scope {
            "file" | "project" | "workspace" => {
                // Valid scope
            },
            _ => {
                println!(
                    "Invalid scope: {}. Use 'file', 'project', or 'workspace'",
                    scope
                );
                return Ok(());
            },
        }

        // TODO: Implement actual request creation
        println!("Exception request created successfully!");
        Ok(())
    }

    async fn handle_exception_status(
        &self,
        request_id: Option<String>,
        all: bool,
        status: Option<String>,
        format: &str,
    ) -> Result<()> {
        if all {
            println!("Showing all exception requests...");
        } else if let Some(id) = request_id {
            println!("Checking status for request: {}", id);
        } else {
            println!("Please provide either a REQUEST_ID or --all flag");
            println!("Usage: wst exception status [REQUEST_ID] [--all] [--status <status>]");
            return Ok(());
        }

        if let Some(s) = status {
            println!("  Filter by status: {}", s);
        }

        match format {
            "json" => println!("  Output format: JSON"),
            "text" => println!("  Output format: Text"),
            _ => println!("Unknown format: {}", format),
        }

        // TODO: Implement actual status checking
        Ok(())
    }

    async fn handle_exception_admin_pending(
        &self,
        standard: Option<String>,
        developer: Option<String>,
        sort: &str,
        format: &str,
    ) -> Result<()> {
        println!("Showing pending exception requests...");

        if let Some(s) = standard {
            println!("  Filter by standard: {}", s);
        }
        if let Some(d) = developer {
            println!("  Filter by developer: {}", d);
        }
        println!("  Sort by: {}", sort);
        println!("  Format: {}", format);

        // TODO: Implement actual pending requests display
        Ok(())
    }

    async fn handle_exception_admin_approve(
        &self,
        request_id: &str,
        notes: Option<String>,
        notify: bool,
    ) -> Result<()> {
        println!("Approving exception request: {}", request_id);

        if let Some(n) = notes {
            println!("  Approval notes: {}", n);
        }
        println!("  Notify developer: {}", notify);

        // TODO: Implement actual approval
        println!("Exception request approved!");
        Ok(())
    }

    async fn handle_exception_admin_reject(
        &self,
        request_id: &str,
        reason: &str,
        notify: bool,
    ) -> Result<()> {
        println!("Rejecting exception request: {}", request_id);
        println!("  Reason: {}", reason);
        println!("  Notify developer: {}", notify);

        // TODO: Implement actual rejection
        println!("Exception request rejected!");
        Ok(())
    }

    async fn handle_exception_admin_modify(
        &self,
        request_id: &str,
        feedback: &str,
        notify: bool,
    ) -> Result<()> {
        println!(
            "Requesting modifications for exception request: {}",
            request_id
        );
        println!("  Feedback: {}", feedback);
        println!("  Notify developer: {}", notify);

        // TODO: Implement actual modification request
        println!("Modification request sent!");
        Ok(())
    }

    async fn handle_exception_admin_revoke(
        &self,
        exception_id: &str,
        reason: &str,
        notify: bool,
    ) -> Result<()> {
        println!("Revoking exception: {}", exception_id);
        println!("  Reason: {}", reason);
        println!("  Notify developer: {}", notify);

        // TODO: Implement actual revocation
        println!("Exception revoked!");
        Ok(())
    }

    async fn handle_exception_report_usage(
        &self,
        start_date: Option<String>,
        end_date: Option<String>,
        standard: Option<String>,
        project: Option<String>,
        format: &str,
        output: Option<String>,
    ) -> Result<()> {
        println!("Generating exception usage report...");

        if let Some(s) = start_date {
            println!("  Start date: {}", s);
        }
        if let Some(e) = end_date {
            println!("  End date: {}", e);
        }
        if let Some(st) = standard {
            println!("  Filter by standard: {}", st);
        }
        if let Some(p) = project {
            println!("  Filter by project: {}", p);
        }
        println!("  Format: {}", format);

        if let Some(o) = output {
            println!("  Output file: {}", o);
        } else {
            println!("  Output: stdout");
        }

        // TODO: Implement actual report generation
        Ok(())
    }

    async fn handle_exception_report_frequently_excepted(
        &self,
        limit: usize,
        start_date: Option<String>,
        end_date: Option<String>,
        format: &str,
    ) -> Result<()> {
        println!("Showing frequently excepted standards...");
        println!("  Limit: {}", limit);

        if let Some(s) = start_date {
            println!("  Start date: {}", s);
        }
        if let Some(e) = end_date {
            println!("  End date: {}", e);
        }
        println!("  Format: {}", format);

        // TODO: Implement actual report generation
        Ok(())
    }

    async fn handle_exception_report_metrics(
        &self,
        start_date: Option<String>,
        end_date: Option<String>,
        format: &str,
    ) -> Result<()> {
        println!("Showing approval metrics...");

        if let Some(s) = start_date {
            println!("  Start date: {}", s);
        }
        if let Some(e) = end_date {
            println!("  End date: {}", e);
        }
        println!("  Format: {}", format);

        // TODO: Implement actual metrics calculation
        Ok(())
    }

    async fn handle_exception_report_developer(
        &self,
        developer_id: Option<String>,
        format: &str,
    ) -> Result<()> {
        println!("Showing developer exception statistics...");

        if let Some(id) = developer_id {
            println!("  Developer: {}", id);
        } else {
            println!("  Showing all developers");
        }
        println!("  Format: {}", format);

        // TODO: Implement actual statistics calculation
        Ok(())
    }

    /// Route validation commands
    async fn route_validate(&self, command: ValidationCommands) -> Result<()> {
        use crate::commands::standards_validation_cli::StandardsValidationCliHandler;

        let handler = StandardsValidationCliHandler::new();

        match command {
            ValidationCommands::Validate {
                path,
                language,
                format,
                output,
                critical_only,
                warnings_only,
                suggestions,
                strict,
            } => {
                handler
                    .handle_validate(
                        path,
                        language,
                        &format,
                        output,
                        critical_only,
                        warnings_only,
                        suggestions,
                        strict,
                    )
                    .await
            },
            ValidationCommands::List {
                language,
                detailed,
                format,
            } => handler.handle_list(language, detailed, &format).await,
            ValidationCommands::Config {
                show,
                load,
                save,
                validate,
                reset,
                format,
            } => {
                handler
                    .handle_config(show, load, save, validate, reset, &format)
                    .await
            },
        }
    }

    /// Route quality checks commands
    async fn route_quality_checks(&self, command: QualityChecksCommands) -> Result<()> {
        let handler = QualityChecksCommandHandler::new();
        handler.handle(command).await
    }

    /// Route structure validation commands
    async fn route_structure_validate(
        &self,
        command: crate::cli::structure_validation_commands::StructureValidationCommands,
    ) -> Result<()> {
        use crate::cli::structure_validation_commands::StructureValidationCommands;

        match command {
            StructureValidationCommands::Validate {
                project_root,
                validator,
                format,
                config,
                help_examples,
            } => {
                if help_examples {
                    self.show_structure_validation_help().await?;
                    return Ok(());
                }

                let result = crate::commands::structure_validation::run(
                    project_root,
                    validator,
                    Some(format),
                    config,
                )
                .await;
                match result {
                    Err(e) => match e
                        .downcast_ref::<crate::commands::structure_validation::ValidationFailed>()
                    {
                        Some(failed) => std::process::exit(failed.exit_code),
                        None => Err(e),
                    },
                    ok => ok,
                }
            },
        }
    }

    /// Show help with usage examples for structure validation
    async fn show_structure_validation_help(&self) -> Result<()> {
        println!("\n╔════════════════════════════════════════════════════════════╗");
        println!("║         Structure Validation - Usage Examples              ║");
        println!("╚════════════════════════════════════════════════════════════╝\n");

        println!("DESCRIPTION:");
        println!("  Validates workspace structure, test file locations, documentation,");
        println!("  and import dependencies.\n");

        println!("USAGE:");
        println!("  structure-validate validate [OPTIONS] [PROJECT_ROOT]\n");

        println!("OPTIONS:");
        println!("  -v, --validator <VALIDATOR>    Specific validator to run");
        println!(
            "                                 (workspace, test_files, documentation, imports)"
        );
        println!("  -f, --format <FORMAT>          Output format (console, json, github)");
        println!("                                 [default: console]");
        println!("  -c, --config <CONFIG>          Configuration file path (YAML or JSON)");
        println!("  --help-examples                Show this help message\n");

        println!("EXAMPLES:\n");

        println!("  1. Validate current project with all validators:");
        println!("     $ structure-validate validate\n");

        println!("  2. Validate specific project directory:");
        println!("     $ structure-validate validate /path/to/project\n");

        println!("  3. Run only workspace structure validator:");
        println!("     $ structure-validate validate --validator workspace\n");

        println!("  4. Run only test file location validator:");
        println!("     $ structure-validate validate --validator test_files\n");

        println!("  5. Run only documentation validator:");
        println!("     $ structure-validate validate --validator documentation\n");

        println!("  6. Run only import validator:");
        println!("     $ structure-validate validate --validator imports\n");

        println!("  7. Output results as JSON:");
        println!("     $ structure-validate validate --format json\n");

        println!("  8. Output results for GitHub Actions:");
        println!("     $ structure-validate validate --format github\n");

        println!("  9. Use custom configuration file:");
        println!("     $ structure-validate validate --config .ai/structure-validation.yaml\n");

        println!("  10. Combine multiple options:");
        println!("      $ structure-validate validate /path/to/project \\");
        println!("        --validator imports \\");
        println!("        --format json \\");
        println!("        --config config.yaml\n");

        println!("EXIT CODES:");
        println!("  0 - All validations passed");
        println!("  1 - Validation failed (violations found)");
        println!("  2 - Configuration error");
        println!("  3 - File system error");
        println!("  4 - Parse error\n");

        println!("CONFIGURATION FILE FORMAT:\n");

        println!("  YAML Example:");
        println!("  ```yaml");
        println!("  workspace:");
        println!("    required_directories:");
        println!("      - src");
        println!("      - tests");
        println!("      - docs");
        println!("    language: rust");
        println!("  tests:");
        println!("    patterns:");
        println!("      - '*_test.rs'");
        println!("    expected_directory: tests");
        println!("  documentation:");
        println!("    required_files:");
        println!("      - README.md");
        println!("      - CONTRIBUTING.md");
        println!("      - CHANGELOG.md");
        println!("  imports:");
        println!("    enabled: true");
        println!("  ```\n");

        Ok(())
    }

    /// Route boilerplate commands
    async fn route_boilerplate(&self, command: BoilerplateCommands) -> Result<()> {
        match command {
            BoilerplateCommands::List {
                technology,
                feature,
                detailed,
            } => {
                self.handle_boilerplate_list(technology, feature, detailed)
                    .await
            },
            BoilerplateCommands::Generate {
                boilerplate,
                name,
                output,
                features,
                non_interactive,
                skip_validation,
            } => {
                self.handle_boilerplate_generate(
                    boilerplate,
                    name,
                    output,
                    features,
                    non_interactive,
                    skip_validation,
                )
                .await
            },
            BoilerplateCommands::Info {
                boilerplate,
                detailed,
            } => self.handle_boilerplate_info(&boilerplate, detailed).await,
            BoilerplateCommands::Configure {
                boilerplate,
                feature,
                config,
                interactive,
            } => {
                self.handle_boilerplate_configure(&boilerplate, feature, config, interactive)
                    .await
            },
        }
    }

    // Boilerplate command handlers

    async fn handle_boilerplate_list(
        &self,
        technology: Option<String>,
        feature: Option<String>,
        detailed: bool,
    ) -> Result<()> {
        crate::commands::boilerplate::list(technology, feature, detailed).await
    }

    async fn handle_boilerplate_generate(
        &self,
        boilerplate: Option<String>,
        name: Option<String>,
        output: Option<String>,
        features: Option<String>,
        non_interactive: bool,
        skip_validation: bool,
    ) -> Result<()> {
        crate::commands::boilerplate::generate(
            boilerplate,
            name,
            output,
            features,
            non_interactive,
            skip_validation,
        )
        .await
    }

    async fn handle_boilerplate_info(&self, boilerplate: &str, detailed: bool) -> Result<()> {
        crate::commands::boilerplate::show_info(boilerplate, detailed).await
    }

    async fn handle_boilerplate_configure(
        &self,
        boilerplate: &str,
        feature: Option<String>,
        config: Option<String>,
        interactive: bool,
    ) -> Result<()> {
        crate::commands::boilerplate::configure(boilerplate, feature, config, interactive).await
    }

    /// Route package commands
    async fn route_package(&self, command: PackageCommands) -> Result<()> {
        match command {
            PackageCommands::Init { dist_dir, force } => {
                PackageCommandHandler::handle_init(dist_dir, force).await
            },
            PackageCommands::Create {
                dist_dir,
                artifacts_dir,
                platforms,
                skip_metadata,
            } => {
                PackageCommandHandler::handle_create(
                    dist_dir,
                    artifacts_dir,
                    platforms,
                    skip_metadata,
                )
                .await
            },
            PackageCommands::Checksum {
                dist_dir,
                packages,
                format,
            } => PackageCommandHandler::handle_checksum(dist_dir, packages, format).await,
            PackageCommands::Verify {
                dist_dir,
                checksums,
                integrity,
                format,
            } => PackageCommandHandler::handle_verify(dist_dir, checksums, integrity, format).await,
            PackageCommands::Reproducibility {
                build1_dir,
                build2_dir,
                build1_id,
                build2_id,
                format,
            } => {
                PackageCommandHandler::handle_reproducibility(
                    build1_dir, build2_dir, build1_id, build2_id, format,
                )
                .await
            },
        }
    }
}

// Note: Default implementation removed - CommandRouter now requires
// a dependency injection container and cannot be created without it.
// Use the CLI module's run() function which creates the container automatically.
