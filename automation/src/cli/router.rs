/// Command Router Module
/// 
/// Routes parsed commands to appropriate handlers.
/// Implements hierarchical command routing with support for nested subcommands.

use crate::cli::parser::{Commands, ProjectCommands, EntityCommands, GenerateCommands, WorkspaceCommands, DevCommands, SpecCommands, LearnCommands};
use crate::commands::project::ProjectCommandHandler;
use crate::commands::entity::EntityCommandHandler;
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
            ProjectCommands::Info { project } => {
                self.handle_project_info(&project).await
            }
            ProjectCommands::Archive { project, force } => {
                self.handle_project_archive(&project, force).await
            }
        }
    }
    
    /// Route entity commands
    async fn route_entity(&self, command: EntityCommands) -> Result<()> {
        match command {
            EntityCommands::Add { project, name } => {
                self.handle_entity_add(&project, name).await
            }
            EntityCommands::List { project } => {
                self.handle_entity_list(&project).await
            }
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
            GenerateCommands::Spec { project } => {
                self.handle_generate_spec(&project).await
            }
            GenerateCommands::Cicd { project } => {
                self.handle_generate_cicd(&project).await
            }
            GenerateCommands::Validate { project } => {
                self.handle_generate_validate(&project).await
            }
            GenerateCommands::Diff { project } => {
                self.handle_generate_diff(&project).await
            }
            GenerateCommands::Approve { project } => {
                self.handle_generate_approve(&project).await
            }
        }
    }
    
    /// Route workspace commands
    async fn route_workspace(&self, command: WorkspaceCommands) -> Result<()> {
        match command {
            WorkspaceCommands::Init {
                name,
                workspace_type,
            } => {
                self.handle_workspace_init(name, workspace_type).await
            }
            WorkspaceCommands::Info => {
                self.handle_workspace_info().await
            }
            WorkspaceCommands::Validate { fix } => {
                self.handle_workspace_validate(fix).await
            }
            WorkspaceCommands::HealthCheck { categories: _categories } => {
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
            } => {
                self.handle_dev_test(filter, stop_on_failure).await
            }
            DevCommands::Lint { filter, fix } => {
                self.handle_dev_lint(filter, fix).await
            }
            DevCommands::Diff { project } => {
                self.handle_dev_diff(&project).await
            }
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
            LearnCommands::Learn { workspace_type, dry_run } => {
                self.handle_learn(workspace_type, dry_run).await
            }
            LearnCommands::Review { session_id, detailed } => {
                self.handle_learn_review(&session_id, detailed).await
            }
            LearnCommands::Approve { session_id, improvements, force } => {
                let improvements_list = improvements
                    .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
                    .unwrap_or_default();
                self.handle_learn_approve(&session_id, improvements_list, force).await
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
        handler.create(name, architecture, technology, workspace_type).await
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
    
    async fn handle_learn_approve(&self, session_id: &str, improvements: Vec<String>, force: bool) -> Result<()> {
        crate::commands::learning::learn_approve(session_id, improvements, force).await
    }
    
    async fn handle_learn_apply(&self, session_id: &str, force: bool) -> Result<()> {
        crate::commands::learning::learn_apply(session_id, force).await
    }
    
    async fn handle_learn_history(&self, filter: Option<String>, detailed: bool) -> Result<()> {
        crate::commands::learning::learn_history(filter, detailed).await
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
