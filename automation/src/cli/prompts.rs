/// Interactive CLI Prompts Module
use anyhow::{anyhow, Result};
use dialoguer::{Confirm, Input, Select, MultiSelect};

/// Project creation wizard
pub struct ProjectCreationWizard;

impl ProjectCreationWizard {
    pub fn run() -> Result<ProjectCreationInput> {
        println!("\n📋 Project Creation Wizard\n");
        
        println!("Step 1/6: Basic Information");
        let name = Input::new()
            .with_prompt("Project name (kebab-case)")
            .validate_with(|s: &String| {
                if s.is_empty() {
                    Err("Project name cannot be empty")
                } else if !s.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                    Err("Project name must contain only alphanumeric characters, hyphens, and underscores")
                } else {
                    Ok(())
                }
            })
            .interact_text()?;
        
        println!("\nStep 2/6: Architecture Type");
        let architecture_options = vec!["microservices", "monolith", "serverless"];
        let arch_idx = Select::new()
            .with_prompt("Architecture type")
            .items(&architecture_options)
            .default(0)
            .interact()?;
        let architecture = architecture_options[arch_idx].to_string();
        
        println!("\nStep 3/6: Technology Stack");
        let tech_options = vec!["rust", "typescript", "python", "go"];
        let tech_idx = Select::new()
            .with_prompt("Technology stack")
            .items(&tech_options)
            .default(0)
            .interact()?;
        let technology = tech_options[tech_idx].to_string();
        
        println!("\nStep 4/6: Workspace Type");
        let ws_options = vec!["personal", "commercial", "open-source"];
        let ws_idx = Select::new()
            .with_prompt("Workspace type")
            .items(&ws_options)
            .default(0)
            .interact()?;
        let workspace_type = ws_options[ws_idx].to_string();
        
        println!("\nStep 5/6: Compliance Requirements");
        let compliance_options = vec!["none", "hipaa", "pci-dss", "sox", "gdpr"];
        let compliance_indices = MultiSelect::new()
            .with_prompt("Compliance requirements (select all that apply)")
            .items(&compliance_options)
            .interact()?;
        let compliance: Vec<String> = compliance_indices
            .iter()
            .map(|&i| compliance_options[i].to_string())
            .collect();
        
        println!("\nStep 6/6: Review and Confirm");
        println!("\n📝 Project Summary:");
        println!("  Name: {}", name);
        println!("  Architecture: {}", architecture);
        println!("  Technology: {}", technology);
        println!("  Workspace Type: {}", workspace_type);
        println!("  Compliance: {}", compliance.join(", "));
        
        let confirmed = Confirm::new()
            .with_prompt("Create project with these settings?")
            .default(true)
            .interact()?;
        
        if !confirmed {
            return Err(anyhow!("Project creation cancelled"));
        }
        
        Ok(ProjectCreationInput {
            name,
            architecture,
            technology,
            workspace_type,
            compliance,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ProjectCreationInput {
    pub name: String,
    pub architecture: String,
    pub technology: String,
    pub workspace_type: String,
    pub compliance: Vec<String>,
}

/// Entity creation wizard
pub struct EntityCreationWizard;

impl EntityCreationWizard {
    pub fn run(project_name: &str) -> Result<EntityCreationInput> {
        println!("\n📋 Entity Creation Wizard for {}\n", project_name);
        
        println!("Step 1/4: Entity Information");
        let name = Input::new()
            .with_prompt("Entity name (PascalCase)")
            .validate_with(|s: &String| {
                if s.is_empty() {
                    Err("Entity name cannot be empty")
                } else if !s.chars().next().unwrap().is_uppercase() {
                    Err("Entity name must start with uppercase letter")
                } else {
                    Ok(())
                }
            })
            .interact_text()?;
        
        println!("\nStep 2/4: Define Fields");
        let fields = Self::build_fields()?;
        
        println!("\nStep 3/4: Define Relationships");
        let relationships = Self::build_relationships()?;
        
        println!("\nStep 4/4: Review and Confirm");
        println!("\n📝 Entity Summary:");
        println!("  Name: {}", name);
        println!("  Fields: {}", fields.len());
        for (field_name, field_type) in &fields {
            println!("    - {}: {}", field_name, field_type);
        }
        if !relationships.is_empty() {
            println!("  Relationships: {}", relationships.len());
            for rel in &relationships {
                println!("    - {}", rel);
            }
        }
        
        let confirmed = Confirm::new()
            .with_prompt("Create entity with these settings?")
            .default(true)
            .interact()?;
        
        if !confirmed {
            return Err(anyhow!("Entity creation cancelled"));
        }
        
        Ok(EntityCreationInput {
            name,
            fields,
            relationships,
        })
    }
    
    fn build_fields() -> Result<Vec<(String, String)>> {
        let mut fields = Vec::new();
        
        loop {
            let add_field = if fields.is_empty() {
                true
            } else {
                Confirm::new()
                    .with_prompt("Add another field?")
                    .default(true)
                    .interact()?
            };
            
            if !add_field {
                break;
            }
            
            let field_name = Input::new()
                .with_prompt("Field name (snake_case)")
                .validate_with(|s: &String| {
                    if s.is_empty() {
                        Err("Field name cannot be empty")
                    } else {
                        Ok(())
                    }
                })
                .interact_text()?;
            
            let field_types = vec!["string", "integer", "boolean", "timestamp", "uuid", "decimal", "json"];
            let type_idx = Select::new()
                .with_prompt("Field type")
                .items(&field_types)
                .default(0)
                .interact()?;
            let field_type = field_types[type_idx].to_string();
            
            fields.push((field_name, field_type));
        }
        
        if fields.is_empty() {
            return Err(anyhow!("Entity must have at least one field"));
        }
        
        Ok(fields)
    }
    
    fn build_relationships() -> Result<Vec<String>> {
        let mut relationships = Vec::new();
        
        loop {
            let add_rel = Confirm::new()
                .with_prompt("Add a relationship?")
                .default(false)
                .interact()?;
            
            if !add_rel {
                break;
            }
            
            let rel_types = vec!["has_many", "has_one", "belongs_to", "many_to_many"];
            let type_idx = Select::new()
                .with_prompt("Relationship type")
                .items(&rel_types)
                .default(0)
                .interact()?;
            let rel_type = rel_types[type_idx];
            
            let target_entity: String = Input::new()
                .with_prompt("Target entity name")
                .interact_text()?;
            
            relationships.push(format!("{}: {}", rel_type, target_entity));
        }
        
        Ok(relationships)
    }
}

#[derive(Debug, Clone)]
pub struct EntityCreationInput {
    pub name: String,
    pub fields: Vec<(String, String)>,
    pub relationships: Vec<String>,
}

/// Approval checkpoint prompt
pub struct ApprovalCheckpoint;

impl ApprovalCheckpoint {
    pub fn prompt(
        title: &str,
        changes: Vec<String>,
    ) -> Result<ApprovalDecision> {
        println!("\n⚠️  Approval Required: {}\n", title);
        println!("Changes to be applied:");
        for (i, change) in changes.iter().enumerate() {
            println!("  {}. {}", i + 1, change);
        }
        
        let options = vec!["approve", "review", "reject"];
        let decision_idx = Select::new()
            .with_prompt("What would you like to do?")
            .items(&options)
            .default(0)
            .interact()?;
        
        match options[decision_idx] {
            "approve" => {
                let rationale = Input::new()
                    .with_prompt("Approval rationale (optional)")
                    .allow_empty(true)
                    .interact_text()
                    .ok();
                Ok(ApprovalDecision::Approved { rationale })
            }
            "review" => Ok(ApprovalDecision::Review),
            "reject" => {
                let reason = Input::new()
                    .with_prompt("Rejection reason")
                    .interact_text()?;
                Ok(ApprovalDecision::Rejected { reason })
            }
            _ => Err(anyhow!("Invalid decision")),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ApprovalDecision {
    Approved { rationale: Option<String> },
    Review,
    Rejected { reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_project_creation_input_structure() {
        let input = ProjectCreationInput {
            name: "test-project".to_string(),
            architecture: "microservices".to_string(),
            technology: "rust".to_string(),
            workspace_type: "personal".to_string(),
            compliance: vec![],
        };
        
        assert_eq!(input.name, "test-project");
        assert_eq!(input.architecture, "microservices");
        assert_eq!(input.technology, "rust");
    }
    
    #[test]
    fn test_entity_creation_input_structure() {
        let input = EntityCreationInput {
            name: "User".to_string(),
            fields: vec![
                ("id".to_string(), "string".to_string()),
                ("email".to_string(), "string".to_string()),
            ],
            relationships: vec![],
        };
        
        assert_eq!(input.name, "User");
        assert_eq!(input.fields.len(), 2);
    }
    
    #[test]
    fn test_approval_decision_approved() {
        let decision = ApprovalDecision::Approved {
            rationale: Some("Looks good".to_string()),
        };
        
        match decision {
            ApprovalDecision::Approved { rationale } => {
                assert!(rationale.is_some());
            }
            _ => panic!("Expected Approved decision"),
        }
    }
    
    #[test]
    fn test_approval_decision_rejected() {
        let decision = ApprovalDecision::Rejected {
            reason: "Needs review".to_string(),
        };
        
        match decision {
            ApprovalDecision::Rejected { reason } => {
                assert_eq!(reason, "Needs review");
            }
            _ => panic!("Expected Rejected decision"),
        }
    }
}
