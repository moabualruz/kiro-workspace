/// Command Router Module
///
/// Routes parsed commands to appropriate handlers.
/// Implements hierarchical command routing with support for nested subcommands.
use crate::cli::parser::{
    Commands, DevCommands, EntityCommands, GenerateCommands, LearnCommands, ProjectCommands,
    SpecCommands, WorkspaceCommands,
};
use crate::cli::compliance_commands::ComplianceCommands;
use crate::commands::entity::EntityCommandHandler;
use crate::commands::project::ProjectCommandHandler;
use anyhow::Result;

/// Command router
///
/// Routes parsed commands to appropriate handlers.
/// Supports hierarchical command structure with nested subcommands.
pub struct CommandRouter;

impl CommandRouter {
    /// Create a new command router
    pub fn new() -> Self {
        Self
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
            Commands::Compliance(cmd) => self.route_compliance(cmd).await,
            Commands::Standards(cmd) => self.route_standards(cmd).await,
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
            }
            ProjectCommands::List { filter, detailed } => {
                self.handle_project_list(filter, detailed).await
            }
            ProjectCommands::Info { project } => self.handle_project_info(&project).await,
            ProjectCommands::Archive { project, force } => {
                self.handle_project_archive(&project, force).await
            }
        }
    }

    /// Route entity commands
    async fn route_entity(&self, command: EntityCommands) -> Result<()> {
        match command {
            EntityCommands::Add { project, name } => self.handle_entity_add(&project, name).await,
            EntityCommands::List { project } => self.handle_entity_list(&project).await,
            EntityCommands::Info { project, entity } => {
                self.handle_entity_info(&project, &entity).await
            }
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
            }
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
            }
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
        }
    }

    /// Route spec commands
    async fn route_spec(&self, command: SpecCommands) -> Result<()> {
        match command {
            SpecCommands::Create { project, force } => {
                self.handle_spec_create(&project, force).await
            }
            SpecCommands::Review { project, detailed } => {
                self.handle_spec_review(&project, detailed).await
            }
            SpecCommands::Approve { project, force } => {
                self.handle_spec_approve(&project, force).await
            }
            SpecCommands::Status { project, detailed } => {
                self.handle_workflow_status(project, detailed).await
            }
            SpecCommands::Reset { project, force } => {
                self.handle_workflow_reset(&project, force).await
            }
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
            }
            LearnCommands::Apply { session_id, force } => {
                self.handle_learn_apply(&session_id, force).await
            }
            LearnCommands::History { filter, detailed } => {
                self.handle_learn_history(filter, detailed).await
            }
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
        let handler = ProjectCommandHandler::new();
        handler
            .create(name, architecture, technology, workspace_type)
            .await
    }

    async fn handle_project_list(&self, filter: Option<String>, detailed: bool) -> Result<()> {
        let handler = ProjectCommandHandler::new();
        handler.list(filter, detailed).await
    }

    async fn handle_project_info(&self, project: &str) -> Result<()> {
        let handler = ProjectCommandHandler::new();
        handler.info(project).await
    }

    async fn handle_project_archive(&self, project: &str, force: bool) -> Result<()> {
        let handler = ProjectCommandHandler::new();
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
        use crate::workflow::{HealthCheckEngine, HealthStatus};
        use std::path::Path;
        use std::collections::HashMap;

        let workspace_root = Path::new(".");
        let engine = HealthCheckEngine::new("1.0.0".to_string());

        // Load workspace metadata
        let metadata_path = workspace_root.join(".kiro/settings/workspace.json");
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
                self.handle_compliance_report(projects, standards, start_date, end_date, format, output)
                    .await
            }
            ComplianceCommands::Trends {
                project,
                start_date,
                end_date,
                granularity,
                format,
                output,
            } => {
                self.handle_compliance_trends(&project, start_date, end_date, &granularity, &format, output)
                    .await
            }
            ComplianceCommands::Projects {
                sort_by,
                standards,
                min_compliance,
                format,
                output,
            } => {
                self.handle_compliance_projects(&sort_by, standards, min_compliance, &format, output)
                    .await
            }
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
            }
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
                    projects, users, standards, action_type, start_date, end_date, &format, output, limit,
                )
                .await
            }
            ComplianceCommands::Verify {
                hash_chain,
                storage,
                format,
            } => {
                self.handle_compliance_verify(hash_chain, storage, &format)
                    .await
            }
            ComplianceCommands::Stats { format, output } => {
                self.handle_compliance_stats(&format, output).await
            }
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

    async fn handle_compliance_stats(
        &self,
        _format: &str,
        _output: Option<String>,
    ) -> Result<()> {
        println!("Getting compliance statistics...");
        Ok(())
    }

    /// Route standards commands
    async fn route_standards(&self, command: crate::cli::standards_commands::StandardsCommands) -> Result<()> {
        use crate::cli::standards_commands::StandardsCommands;
        match command {
            StandardsCommands::List { language } => {
                self.handle_standards_list(language).await
            }
            StandardsCommands::Enable { standard } => {
                self.handle_standards_enable(&standard).await
            }
            StandardsCommands::Disable { standard } => {
                self.handle_standards_disable(&standard).await
            }
            StandardsCommands::Audit {
                standard,
                start_date,
                end_date,
                severity,
            } => {
                self.handle_standards_audit(standard, start_date, end_date, severity)
                    .await
            }
            StandardsCommands::Report { format, output } => {
                self.handle_standards_report(&format, output).await
            }
            StandardsCommands::Define {
                name,
                category,
                file,
                interactive,
            } => {
                self.handle_standards_define(name, category, file, interactive)
                    .await
            }
            StandardsCommands::Validate { standard, all, format } => {
                self.handle_standards_validate(standard, all, &format).await
            }
            StandardsCommands::Version {
                standard,
                list,
                changelog,
                deprecate,
                guidance,
            } => {
                self.handle_standards_version(&standard, list, changelog, deprecate, guidance)
                    .await
            }
            StandardsCommands::Profile {
                name,
                create,
                list,
                show,
                apply,
                technology,
                standards,
            } => {
                self.handle_standards_profile(name, create, list, show, apply, technology, standards)
                    .await
            }
            StandardsCommands::Import {
                source,
                local,
                remote,
                library,
                on_conflict,
                skip_validation,
            } => {
                self.handle_standards_import(&source, local, remote, library, &on_conflict, skip_validation)
                    .await
            }
            StandardsCommands::Export {
                standard,
                format,
                output,
                include_docs,
                include_examples,
                publish,
            } => {
                self.handle_standards_export(&standard, &format, output, include_docs, include_examples, publish)
                    .await
            }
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
        handler.handle_audit_query(standard, start_date, end_date, _severity).await
    }

    async fn handle_standards_report(&self, format: &str, output: Option<String>) -> Result<()> {
        use crate::commands::standards_cli::StandardsCliHandler;

        let handler = StandardsCliHandler::new(None);
        handler.handle_compliance_report(format.to_string(), output).await
    }

    async fn handle_standards_define(
        &self,
        name: Option<String>,
        category: Option<String>,
        file: Option<String>,
        interactive: bool,
    ) -> Result<()> {
        use crate::commands::standards::StandardsCommandHandler;

        let _handler = StandardsCommandHandler::new(None);

        if let Some(f) = file {
            // Load standard from file
            println!("Loading standard from file: {}", f);
            // TODO: Implement file loading
            Ok(())
        } else if interactive {
            // Interactive standard definition wizard
            println!("Starting interactive standard definition wizard...");
            if let Some(n) = name {
                println!("Standard name: {}", n);
            }
            if let Some(c) = category {
                println!("Category: {}", c);
            }
            // TODO: Implement interactive wizard
            Ok(())
        } else {
            println!("Please provide either --file or --interactive flag");
            println!("Usage: wst standards define --name <name> --category <category> [--file <file> | --interactive]");
            Ok(())
        }
    }

    async fn handle_standards_validate(
        &self,
        standard: Option<String>,
        all: bool,
        format: &str,
    ) -> Result<()> {
        use crate::commands::standards::StandardsCommandHandler;

        let handler = StandardsCommandHandler::new(None);

        if all {
            // Validate all standards
            handler.validate()?;
        } else if let Some(s) = standard {
            // Validate specific standard
            println!("Validating standard: {}", s);
            // TODO: Implement specific standard validation
        } else {
            println!("Please provide either --all flag or a specific standard ID");
            println!("Usage: wst standards validate [STANDARD] [--all]");
        }

        match format {
            "json" => {
                // TODO: Output in JSON format
            }
            "text" => {
                // Default text format
            }
            _ => {
                println!("Unknown format: {}. Use 'text' or 'json'", format);
            }
        }

        Ok(())
    }

    async fn handle_standards_version(
        &self,
        standard: &str,
        list: bool,
        changelog: bool,
        deprecate: Option<String>,
        guidance: bool,
    ) -> Result<()> {
        if list {
            println!("Listing versions for standard: {}", standard);
            // TODO: Implement version listing
        } else if changelog {
            println!("Showing changelog for standard: {}", standard);
            // TODO: Implement changelog display
        } else if let Some(version) = deprecate {
            println!("Marking version {} as deprecated for standard: {}", version, standard);
            // TODO: Implement deprecation marking
        } else if guidance {
            println!("Showing migration guidance for standard: {}", standard);
            // TODO: Implement guidance display
        } else {
            println!("Please provide one of: --list, --changelog, --deprecate <version>, --guidance");
            println!("Usage: wst standards version <STANDARD> [--list | --changelog | --deprecate <version> | --guidance]");
        }

        Ok(())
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
        if create {
            if let Some(n) = name {
                println!("Creating profile: {}", n);
                if let Some(t) = technology {
                    println!("  Technology: {}", t);
                }
                if let Some(s) = standards {
                    println!("  Standards: {}", s);
                }
                // TODO: Implement profile creation
            } else {
                println!("Please provide --name when creating a profile");
            }
        } else if list {
            println!("Listing all profiles...");
            // TODO: Implement profile listing
        } else if let Some(profile_name) = show {
            println!("Showing profile: {}", profile_name);
            // TODO: Implement profile display
        } else if let Some(project) = apply {
            if let Some(n) = name {
                println!("Applying profile {} to project: {}", n, project);
                // TODO: Implement profile application
            } else {
                println!("Please provide --name when applying a profile");
            }
        } else {
            println!("Please provide one of: --create, --list, --show <profile>, --apply <project>");
            println!("Usage: wst standards profile [--name <name>] [--create | --list | --show <profile> | --apply <project>] [--technology <tech>] [--standards <standards>]");
        }

        Ok(())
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
        println!("Importing standards from: {}", source);

        let source_type = if local {
            "local file"
        } else if remote {
            "remote repository"
        } else if library {
            "standard library"
        } else {
            "auto-detect"
        };

        println!("  Source type: {}", source_type);
        println!("  On conflict: {}", on_conflict);
        println!("  Skip validation: {}", skip_validation);

        // Validate conflict resolution option
        match on_conflict {
            "keep" | "replace" | "merge" | "ask" => {
                // Valid option
            }
            _ => {
                println!("Invalid conflict resolution option: {}. Use 'keep', 'replace', 'merge', or 'ask'", on_conflict);
                return Ok(());
            }
        }

        // TODO: Implement actual import
        Ok(())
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
        println!("Exporting standard: {}", standard);
        println!("  Format: {}", format);

        // Validate format
        match format {
            "yaml" | "json" => {
                // Valid format
            }
            _ => {
                println!("Invalid format: {}. Use 'yaml' or 'json'", format);
                return Ok(());
            }
        }

        if let Some(o) = output {
            println!("  Output file: {}", o);
        } else {
            println!("  Output: stdout");
        }

        if include_docs {
            println!("  Including documentation");
        }
        if include_examples {
            println!("  Including examples");
        }
        if publish {
            println!("  Publishing to library");
        }

        // TODO: Implement actual export
        Ok(())
    }
}

impl Default for CommandRouter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_router_creation() {
        let router = CommandRouter::new();
        assert_eq!(std::mem::size_of_val(&router), 0); // Zero-sized type
    }
}
