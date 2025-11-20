//! Interactive Workflow Registry
//!
//! Manages registration and discovery of interactive workflows.
//! Provides centralized access to all available interactive workflows.

use super::command_wrapper::InteractiveCommand;
use super::models::InputPrompt;
use super::orchestrator::WorkflowStep;
use std::collections::HashMap;

/// Registry for interactive workflows
pub struct WorkflowRegistry {
    /// Registered workflows
    workflows: HashMap<String, InteractiveCommand>,
}

impl WorkflowRegistry {
    /// Create a new workflow registry
    pub fn new() -> Self {
        WorkflowRegistry {
            workflows: HashMap::new(),
        }
    }

    /// Register a workflow
    pub fn register(&mut self, workflow: InteractiveCommand) {
        self.workflows.insert(workflow.name.clone(), workflow);
    }

    /// Get a workflow by name
    pub fn get(&self, name: &str) -> Option<&InteractiveCommand> {
        self.workflows.get(name)
    }

    /// Get all registered workflows
    pub fn list_all(&self) -> Vec<&InteractiveCommand> {
        self.workflows.values().collect()
    }

    /// Check if a workflow is registered
    pub fn exists(&self, name: &str) -> bool {
        self.workflows.contains_key(name)
    }

    /// Get workflows by category
    pub fn list_by_category(&self, category: &str) -> Vec<&InteractiveCommand> {
        self.workflows
            .values()
            .filter(|w| w.description.contains(category))
            .collect()
    }

    /// Initialize default workflows
    pub fn initialize_defaults(&mut self) {
        // Project creation workflow
        self.register(self.create_project_workflow());

        // Entity creation workflow
        self.register(self.create_entity_workflow());

        // Code generation workflow
        self.register(self.create_generate_workflow());

        // Specification workflow
        self.register(self.create_spec_workflow());
    }

    /// Create project creation workflow
    fn create_project_workflow(&self) -> InteractiveCommand {
        use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};

        let mut cmd = InteractiveCommand::new(
            "project-create".to_string(),
            "Create a new project with interactive prompts".to_string(),
        );

        // Add input prompts
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "project_name".to_string(),
            description: "Project name".to_string(),
            format: "text (alphanumeric and hyphens)".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(3),
                    max_length: Some(50),
                    pattern: Some("^[a-zA-Z0-9-]+$".to_string()),
                    allowed_values: None,
                },
                format_description: Some("alphanumeric and hyphens".to_string()),
            },
            help_text: None,
        });

        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "architecture".to_string(),
            description: "Architecture type".to_string(),
            format: "choice: modular-monolith, microservices, hexagonal".to_string(),
            is_optional: true,
            default_value: Some("modular-monolith".to_string()),
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec![
                    "modular-monolith".to_string(),
                    "microservices".to_string(),
                    "hexagonal".to_string(),
                ]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "technology".to_string(),
            description: "Technology stack".to_string(),
            format: "choice: typescript, python, rust, go, kotlin, java".to_string(),
            is_optional: true,
            default_value: Some("typescript".to_string()),
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec![
                    "typescript".to_string(),
                    "python".to_string(),
                    "rust".to_string(),
                    "go".to_string(),
                    "kotlin".to_string(),
                    "java".to_string(),
                ]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        // Add workflow steps
        cmd = cmd.add_step(WorkflowStep {
            name: "Validate inputs".to_string(),
            description: "Validate project configuration".to_string(),
            action: "validate_project_config".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Create project structure".to_string(),
            description: "Create project directory and files".to_string(),
            action: "create_project_structure".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Initialize repository".to_string(),
            description: "Initialize git repository".to_string(),
            action: "init_repository".to_string(),
            timeout: None,
        });

        cmd
    }

    /// Create entity creation workflow
    fn create_entity_workflow(&self) -> InteractiveCommand {
        use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};

        let mut cmd = InteractiveCommand::new(
            "entity-create".to_string(),
            "Create a new entity with interactive prompts".to_string(),
        );

        // Add input prompts
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "project".to_string(),
            description: "Project name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(1),
                    max_length: Some(100),
                    pattern: None,
                    allowed_values: None,
                },
                format_description: None,
            },
            help_text: None,
        });

        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "entity_name".to_string(),
            description: "Entity name".to_string(),
            format: "text (PascalCase)".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(1),
                    max_length: Some(100),
                    pattern: Some("^[A-Z][a-zA-Z0-9]*$".to_string()),
                    allowed_values: None,
                },
                format_description: Some("PascalCase".to_string()),
            },
            help_text: None,
        });

        // Add workflow steps
        cmd = cmd.add_step(WorkflowStep {
            name: "Validate entity".to_string(),
            description: "Validate entity configuration".to_string(),
            action: "validate_entity".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Create entity files".to_string(),
            description: "Create entity source files".to_string(),
            action: "create_entity_files".to_string(),
            timeout: None,
        });

        cmd
    }

    /// Create code generation workflow
    fn create_generate_workflow(&self) -> InteractiveCommand {
        use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};

        let mut cmd = InteractiveCommand::new(
            "generate-code".to_string(),
            "Generate code with interactive options".to_string(),
        );

        // Add input prompts
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "project".to_string(),
            description: "Project name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(1),
                    max_length: Some(100),
                    pattern: None,
                    allowed_values: None,
                },
                format_description: None,
            },
            help_text: None,
        });

        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "skip_validation".to_string(),
            description: "Skip validation".to_string(),
            format: "choice: yes, no".to_string(),
            is_optional: true,
            default_value: Some("no".to_string()),
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec!["yes".to_string(), "no".to_string()]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        // Add workflow steps
        cmd = cmd.add_step(WorkflowStep {
            name: "Validate project".to_string(),
            description: "Validate project configuration".to_string(),
            action: "validate_project".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Generate code".to_string(),
            description: "Generate code from specifications".to_string(),
            action: "generate_code".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Format code".to_string(),
            description: "Format generated code".to_string(),
            action: "format_code".to_string(),
            timeout: None,
        });

        cmd
    }

    /// Create specification workflow
    fn create_spec_workflow(&self) -> InteractiveCommand {
        use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};

        let mut cmd = InteractiveCommand::new(
            "spec-create".to_string(),
            "Create a specification with interactive prompts".to_string(),
        );

        // Add input prompts
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "project".to_string(),
            description: "Project name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(1),
                    max_length: Some(100),
                    pattern: None,
                    allowed_values: None,
                },
                format_description: None,
            },
            help_text: None,
        });

        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "force".to_string(),
            description: "Force creation (overwrite existing)".to_string(),
            format: "choice: yes, no".to_string(),
            is_optional: true,
            default_value: Some("no".to_string()),
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec!["yes".to_string(), "no".to_string()]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        // Add workflow steps
        cmd = cmd.add_step(WorkflowStep {
            name: "Validate project".to_string(),
            description: "Validate project exists".to_string(),
            action: "validate_project".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Create specification".to_string(),
            description: "Create specification files".to_string(),
            action: "create_spec".to_string(),
            timeout: None,
        });

        cmd
    }
}

impl Default for WorkflowRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_registry() {
        let registry = WorkflowRegistry::new();
        assert_eq!(registry.list_all().len(), 0);
    }

    #[test]
    fn test_register_workflow() {
        let mut registry = WorkflowRegistry::new();
        let cmd = InteractiveCommand::new(
            "test-workflow".to_string(),
            "Test workflow".to_string(),
        );

        registry.register(cmd);
        assert!(registry.exists("test-workflow"));
        assert!(registry.get("test-workflow").is_some());
    }

    #[test]
    fn test_list_all_workflows() {
        let mut registry = WorkflowRegistry::new();
        let cmd1 = InteractiveCommand::new(
            "workflow1".to_string(),
            "First workflow".to_string(),
        );
        let cmd2 = InteractiveCommand::new(
            "workflow2".to_string(),
            "Second workflow".to_string(),
        );

        registry.register(cmd1);
        registry.register(cmd2);

        assert_eq!(registry.list_all().len(), 2);
    }

    #[test]
    fn test_initialize_defaults() {
        let mut registry = WorkflowRegistry::new();
        registry.initialize_defaults();

        assert!(registry.exists("project-create"));
        assert!(registry.exists("entity-create"));
        assert!(registry.exists("generate-code"));
        assert!(registry.exists("spec-create"));
    }

    #[test]
    fn test_get_nonexistent_workflow() {
        let registry = WorkflowRegistry::new();
        assert!(registry.get("nonexistent").is_none());
    }
}
