/// Project Management Commands
///
/// Implements project creation, listing, information retrieval, and archival.
/// Implements Requirements 16 (Project Creation with Architecture Selection),
/// 21 (Automation Tool Multiple Execution Interfaces), and
/// 64 (CLI Command Specification).
use anyhow::{anyhow, Result};
use chrono::Local;
use dialoguer::{Confirm, Input, Select};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Project metadata structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub path: PathBuf,
    pub architecture: String,
    pub technology_stack: String,
    pub framework: String,
    pub database: String,
    pub workspace_type: String,
    pub compliance_requirements: Vec<String>,
    pub state: ProjectState,
    pub created_at: String,
    pub modified_at: String,
}

/// Project lifecycle states
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectState {
    Creation,
    Active,
    Evolution,
    Archived,
}

impl std::fmt::Display for ProjectState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectState::Creation => write!(f, "Creation"),
            ProjectState::Active => write!(f, "Active"),
            ProjectState::Evolution => write!(f, "Evolution"),
            ProjectState::Archived => write!(f, "Archived"),
        }
    }
}

/// Project command handler
pub struct ProjectCommandHandler;

impl ProjectCommandHandler {
    /// Create a new project command handler
    pub fn new() -> Self {
        Self
    }

    /// Handle project create command
    pub async fn create(
        &self,
        name: Option<String>,
        architecture: Option<String>,
        technology: Option<String>,
        workspace_type: Option<String>,
    ) -> Result<()> {
        println!("\n📦 Creating new project...\n");

        // Use interactive wizard if no arguments provided (Requirement 16)
        let (project_name, arch_type, tech_stack, ws_type, compliance) = if name.is_none()
            && architecture.is_none()
            && technology.is_none()
            && workspace_type.is_none()
        {
            // TODO: Use interactive wizard when prompts module is fixed
            // let wizard_input = crate::cli::ProjectCreationWizard::run()?;
            // For now, use individual prompts
            let project_name = self.prompt_project_name()?;
            let arch_type = self.prompt_architecture()?;
            let tech_stack = self.prompt_technology()?;
            let ws_type = self.prompt_workspace_type()?;
            let compliance = self.prompt_compliance_requirements()?;
            (project_name, arch_type, tech_stack, ws_type, compliance)
        } else {
            // Use provided arguments or prompt individually
            let project_name = if let Some(n) = name {
                self.validate_project_name(&n)?;
                n
            } else {
                self.prompt_project_name()?
            };

            let arch_type = if let Some(a) = architecture {
                self.validate_architecture(&a)?;
                a
            } else {
                self.prompt_architecture()?
            };

            let tech_stack = if let Some(t) = technology {
                self.validate_technology(&t)?;
                t
            } else {
                self.prompt_technology()?
            };

            let ws_type = if let Some(w) = workspace_type {
                self.validate_workspace_type(&w)?;
                w
            } else {
                self.prompt_workspace_type()?
            };

            let compliance = self.prompt_compliance_requirements()?;

            (project_name, arch_type, tech_stack, ws_type, compliance)
        };

        // Prompt for framework based on technology
        let framework = self.prompt_framework(&tech_stack)?;

        // Prompt for database
        let database = self.prompt_database()?;

        // Requirement 16: Request business documents
        let _business_docs = self.prompt_business_documents()?;

        // Create project directory structure
        let project_path = PathBuf::from("projects").join(&project_name);
        self.create_project_structure(&project_path)?;

        // Create metadata
        let metadata = ProjectMetadata {
            name: project_name.clone(),
            path: project_path.clone(),
            architecture: arch_type,
            technology_stack: tech_stack,
            framework,
            database,
            workspace_type: ws_type,
            compliance_requirements: compliance,
            state: ProjectState::Creation,
            created_at: Local::now().to_rfc3339(),
            modified_at: Local::now().to_rfc3339(),
        };

        // Save metadata
        self.save_project_metadata(&metadata)?;

        // Display confirmation
        println!("\n✅ Project created successfully!\n");
        println!("  Name: {}", metadata.name);
        println!("  Path: {}", metadata.path.display());
        println!("  Architecture: {}", metadata.architecture);
        println!("  Technology: {}", metadata.technology_stack);
        println!("  Framework: {}", metadata.framework);
        println!("  Database: {}", metadata.database);
        println!("  Workspace Type: {}", metadata.workspace_type);
        if !metadata.compliance_requirements.is_empty() {
            println!(
                "  Compliance: {}",
                metadata.compliance_requirements.join(", ")
            );
        }

        // Show next steps
        println!("\n📋 Next steps:");
        println!(
            "  1. Review specifications: wst spec review {}",
            metadata.name
        );
        println!("  2. Add entities: wst entity add {}", metadata.name);
        println!("  3. Generate code: wst generate code {}", metadata.name);

        Ok(())
    }

    /// Handle project list command
    pub async fn list(&self, filter: Option<String>, detailed: bool) -> Result<()> {
        println!("\n📚 Projects:\n");

        let projects_dir = PathBuf::from("projects");
        if !projects_dir.exists() {
            println!("  No projects found.");
            return Ok(());
        }

        let mut projects = Vec::new();

        // Scan projects directory
        for entry in fs::read_dir(&projects_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                if let Ok(metadata) = self.load_project_metadata(&path) {
                    // Apply filter if provided
                    if let Some(ref f) = filter {
                        if !metadata.name.contains(f) {
                            continue;
                        }
                    }
                    projects.push(metadata);
                }
            }
        }

        if projects.is_empty() {
            println!("  No projects found.");
            return Ok(());
        }

        // Sort by name
        projects.sort_by(|a, b| a.name.cmp(&b.name));

        // Display projects
        if detailed {
            for project in projects {
                println!("  📦 {}", project.name);
                println!("     Path: {}", project.path.display());
                println!("     Architecture: {}", project.architecture);
                println!("     Technology: {}", project.technology_stack);
                println!("     Framework: {}", project.framework);
                println!("     Database: {}", project.database);
                println!("     Workspace Type: {}", project.workspace_type);
                println!("     State: {}", project.state);
                println!("     Created: {}", project.created_at);
                println!();
            }
        } else {
            // Table format
            println!(
                "  {:<30} {:<20} {:<15} {:<15}",
                "Name", "Architecture", "Technology", "State"
            );
            println!("  {}", "-".repeat(80));
            for project in projects {
                println!(
                    "  {:<30} {:<20} {:<15} {:<15}",
                    project.name, project.architecture, project.technology_stack, project.state
                );
            }
        }

        Ok(())
    }

    /// Handle project info command
    pub async fn info(&self, project: &str) -> Result<()> {
        let project_path = PathBuf::from("projects").join(project);

        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        let metadata = self.load_project_metadata(&project_path)?;

        println!("\n📦 Project Information\n");
        println!("  Name: {}", metadata.name);
        println!("  Path: {}", metadata.path.display());
        println!("  Architecture: {}", metadata.architecture);
        println!("  Technology Stack: {}", metadata.technology_stack);
        println!("  Framework: {}", metadata.framework);
        println!("  Database: {}", metadata.database);
        println!("  Workspace Type: {}", metadata.workspace_type);
        println!("  State: {}", metadata.state);
        println!("  Created: {}", metadata.created_at);
        println!("  Modified: {}", metadata.modified_at);

        if !metadata.compliance_requirements.is_empty() {
            println!("  Compliance Requirements:");
            for req in &metadata.compliance_requirements {
                println!("    - {}", req);
            }
        }

        println!();

        Ok(())
    }

    /// Handle project delete/archive command
    pub async fn archive(&self, project: &str, force: bool) -> Result<()> {
        let project_path = PathBuf::from("projects").join(project);

        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        let mut metadata = self.load_project_metadata(&project_path)?;

        // Check if project is in Active state
        if metadata.state == ProjectState::Active && !force {
            println!("\n⚠️  Cannot archive active project. Please move to archived state first.");
            return Ok(());
        }

        // Require confirmation unless --force
        if !force {
            println!("\n⚠️  This will archive project: {}", project);
            let confirm = Confirm::new()
                .with_prompt("Are you sure?")
                .default(false)
                .interact()?;

            if !confirm {
                println!("Cancelled.");
                return Ok(());
            }
        }

        // Update state to Archived
        metadata.state = ProjectState::Archived;
        metadata.modified_at = Local::now().to_rfc3339();

        // Save updated metadata
        self.save_project_metadata(&metadata)?;

        println!("\n✅ Project archived successfully!");

        Ok(())
    }

    // Private helper methods

    fn validate_project_name(&self, name: &str) -> Result<()> {
        // Validate kebab-case format
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(anyhow!(
                "Project name must be lowercase alphanumeric with hyphens (kebab-case)"
            ));
        }

        if name.starts_with('-') || name.ends_with('-') {
            return Err(anyhow!("Project name cannot start or end with hyphen"));
        }

        Ok(())
    }

    fn validate_architecture(&self, arch: &str) -> Result<()> {
        match arch {
            "microservices" | "monolith" | "serverless" => Ok(()),
            _ => Err(anyhow!(
                "Invalid architecture. Must be: microservices, monolith, or serverless"
            )),
        }
    }

    fn validate_technology(&self, tech: &str) -> Result<()> {
        match tech {
            "rust" | "typescript" | "python" | "go" => Ok(()),
            _ => Err(anyhow!(
                "Invalid technology. Must be: rust, typescript, python, or go"
            )),
        }
    }

    fn validate_workspace_type(&self, ws_type: &str) -> Result<()> {
        match ws_type {
            "personal" | "commercial" | "open-source" => Ok(()),
            _ => Err(anyhow!(
                "Invalid workspace type. Must be: personal, commercial, or open-source"
            )),
        }
    }

    fn prompt_project_name(&self) -> Result<String> {
        let name: String = Input::new()
            .with_prompt("Project name (kebab-case)")
            .validate_with(|input: &String| {
                if input.is_empty() {
                    return Err("Project name cannot be empty");
                }
                if !input
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                {
                    return Err("Must be lowercase alphanumeric with hyphens");
                }
                if input.starts_with('-') || input.ends_with('-') {
                    return Err("Cannot start or end with hyphen");
                }
                Ok(())
            })
            .interact_text()?;

        Ok(name)
    }

    fn prompt_architecture(&self) -> Result<String> {
        let options = vec!["microservices", "monolith", "serverless"];
        let selection = Select::new()
            .with_prompt("Architecture type")
            .items(&options)
            .default(0)
            .interact()?;

        Ok(options[selection].to_string())
    }

    fn prompt_technology(&self) -> Result<String> {
        let options = vec!["rust", "typescript", "python", "go"];
        let selection = Select::new()
            .with_prompt("Technology stack")
            .items(&options)
            .default(0)
            .interact()?;

        Ok(options[selection].to_string())
    }

    fn prompt_framework(&self, technology: &str) -> Result<String> {
        let options = match technology {
            "rust" => vec!["axum", "actix-web", "rocket"],
            "typescript" => vec!["nestjs", "express", "fastify"],
            "python" => vec!["fastapi", "django", "flask"],
            "go" => vec!["gin", "echo", "fiber"],
            _ => vec!["default"],
        };

        let selection = Select::new()
            .with_prompt("Framework")
            .items(&options)
            .default(0)
            .interact()?;

        Ok(options[selection].to_string())
    }

    fn prompt_database(&self) -> Result<String> {
        let options = vec!["postgresql", "mongodb", "dynamodb"];
        let selection = Select::new()
            .with_prompt("Database")
            .items(&options)
            .default(0)
            .interact()?;

        Ok(options[selection].to_string())
    }

    fn prompt_workspace_type(&self) -> Result<String> {
        let options = vec!["personal", "commercial", "open-source"];
        let selection = Select::new()
            .with_prompt("Workspace type")
            .items(&options)
            .default(0)
            .interact()?;

        Ok(options[selection].to_string())
    }

    fn prompt_compliance_requirements(&self) -> Result<Vec<String>> {
        let options = vec!["hipaa", "pci-dss", "sox", "none"];
        let selection = Select::new()
            .with_prompt("Compliance requirements")
            .items(&options)
            .default(3) // Default to "none"
            .interact()?;

        let selected = options[selection];
        if selected == "none" {
            Ok(Vec::new())
        } else {
            Ok(vec![selected.to_string()])
        }
    }

    fn prompt_business_documents(&self) -> Result<Option<String>> {
        let path: String = Input::new()
            .with_prompt("Business documents path (optional, press Enter to skip)")
            .allow_empty(true)
            .interact_text()?;

        if path.is_empty() {
            Ok(None)
        } else {
            Ok(Some(path))
        }
    }

    fn create_project_structure(&self, project_path: &PathBuf) -> Result<()> {
        // Create main project directory
        fs::create_dir_all(project_path)?;

        // Create subdirectories
        fs::create_dir_all(project_path.join("src"))?;
        fs::create_dir_all(project_path.join("tests"))?;
        fs::create_dir_all(project_path.join("docs"))?;
        fs::create_dir_all(project_path.join(".kiro/specs"))?;
        fs::create_dir_all(project_path.join(".kiro/context"))?;

        Ok(())
    }

    fn save_project_metadata(&self, metadata: &ProjectMetadata) -> Result<()> {
        let metadata_path = metadata.path.join(".kiro/project.json");
        let json = serde_json::to_string_pretty(metadata)?;
        fs::write(metadata_path, json)?;
        Ok(())
    }

    fn load_project_metadata(&self, project_path: &Path) -> Result<ProjectMetadata> {
        let metadata_path = project_path.join(".kiro/project.json");

        if !metadata_path.exists() {
            return Err(anyhow!(
                "Project metadata not found at {}",
                metadata_path.display()
            ));
        }

        let json = fs::read_to_string(metadata_path)?;
        let metadata: ProjectMetadata = serde_json::from_str(&json)?;
        Ok(metadata)
    }
}

impl Default for ProjectCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_project_name_valid() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_project_name("my-project").is_ok());
        assert!(handler.validate_project_name("project123").is_ok());
    }

    #[test]
    fn test_validate_project_name_invalid() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_project_name("MyProject").is_err());
        assert!(handler.validate_project_name("-project").is_err());
        assert!(handler.validate_project_name("project-").is_err());
    }

    #[test]
    fn test_validate_architecture() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_architecture("microservices").is_ok());
        assert!(handler.validate_architecture("monolith").is_ok());
        assert!(handler.validate_architecture("serverless").is_ok());
        assert!(handler.validate_architecture("invalid").is_err());
    }

    #[test]
    fn test_validate_technology() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_technology("rust").is_ok());
        assert!(handler.validate_technology("typescript").is_ok());
        assert!(handler.validate_technology("python").is_ok());
        assert!(handler.validate_technology("go").is_ok());
        assert!(handler.validate_technology("java").is_err());
    }

    #[test]
    fn test_validate_workspace_type() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_workspace_type("personal").is_ok());
        assert!(handler.validate_workspace_type("commercial").is_ok());
        assert!(handler.validate_workspace_type("open-source").is_ok());
        assert!(handler.validate_workspace_type("invalid").is_err());
    }

    #[test]
    fn test_project_state_display() {
        assert_eq!(ProjectState::Creation.to_string(), "Creation");
        assert_eq!(ProjectState::Active.to_string(), "Active");
        assert_eq!(ProjectState::Evolution.to_string(), "Evolution");
        assert_eq!(ProjectState::Archived.to_string(), "Archived");
    }
}
