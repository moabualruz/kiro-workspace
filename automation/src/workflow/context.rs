use crate::core::error::CoreError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Context types that can be loaded and applied during workflow phases
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ContextType {
    Business,
    Domain,
    Technical,
    Compliance,
    Custom(String),
}

/// Metadata about a context file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMetadata {
    pub context_type: ContextType,
    pub file_path: PathBuf,
    pub created_at: DateTime<Utc>,
    pub last_modified: DateTime<Utc>,
    pub source: String,
    pub version: String,
}

/// A loaded context item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    pub metadata: ContextMetadata,
    pub content: String,
    pub parsed: Option<serde_json::Value>,
}

/// Context validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub completeness_score: f32,
}

/// Context for a workflow phase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowContext {
    pub project_id: String,
    pub phase: String,
    pub items: HashMap<ContextType, Vec<ContextItem>>,
    pub validation_results: HashMap<ContextType, ContextValidationResult>,
    pub loaded_at: DateTime<Utc>,
}

impl WorkflowContext {
    /// Create a new empty workflow context
    pub fn new(project_id: String, phase: String) -> Self {
        Self {
            project_id,
            phase,
            items: HashMap::new(),
            validation_results: HashMap::new(),
            loaded_at: Utc::now(),
        }
    }

    /// Add a context item
    pub fn add_item(&mut self, context_type: ContextType, item: ContextItem) {
        self.items
            .entry(context_type)
            .or_insert_with(Vec::new)
            .push(item);
    }

    /// Get context items by type
    pub fn get_items(&self, context_type: &ContextType) -> Option<&Vec<ContextItem>> {
        self.items.get(context_type)
    }

    /// Get all context items
    pub fn get_all_items(&self) -> Vec<&ContextItem> {
        self.items.values().flat_map(|items| items.iter()).collect()
    }

    /// Add validation result
    pub fn add_validation_result(
        &mut self,
        context_type: ContextType,
        result: ContextValidationResult,
    ) {
        self.validation_results.insert(context_type, result);
    }

    /// Check if all context is valid
    pub fn is_all_valid(&self) -> bool {
        self.validation_results.values().all(|r| r.is_valid)
    }

    /// Get validation errors
    pub fn get_validation_errors(&self) -> Vec<String> {
        self.validation_results
            .values()
            .flat_map(|r| r.errors.clone())
            .collect()
    }

    /// Get validation warnings
    pub fn get_validation_warnings(&self) -> Vec<String> {
        self.validation_results
            .values()
            .flat_map(|r| r.warnings.clone())
            .collect()
    }
}

/// Context loader trait
pub trait ContextLoader {
    /// Load context from filesystem
    fn load_context(
        &self,
        project_id: &str,
        context_type: &ContextType,
    ) -> Result<Vec<ContextItem>, CoreError>;

    /// Load all context for a project
    fn load_all_context(
        &self,
        project_id: &str,
    ) -> Result<HashMap<ContextType, Vec<ContextItem>>, CoreError>;
}

/// Context validator trait
pub trait ContextValidator {
    /// Validate context items
    fn validate(&self, items: &[ContextItem]) -> ContextValidationResult;

    /// Validate completeness
    fn validate_completeness(&self, items: &[ContextItem]) -> f32;

    /// Validate consistency
    fn validate_consistency(&self, items: &[ContextItem]) -> Vec<String>;

    /// Validate freshness
    fn validate_freshness(&self, items: &[ContextItem]) -> Vec<String>;

    /// Validate compliance
    fn validate_compliance(&self, items: &[ContextItem]) -> Vec<String>;
}

/// Context applier trait
pub trait ContextApplier {
    /// Apply context to workflow state
    fn apply_to_workflow(
        &self,
        context: &WorkflowContext,
        workflow_state: &mut serde_json::Value,
    ) -> Result<(), CoreError>;

    /// Apply context to generation
    fn apply_to_generation(
        &self,
        context: &WorkflowContext,
        generation_config: &mut serde_json::Value,
    ) -> Result<(), CoreError>;

    /// Apply context constraints
    fn apply_constraints(
        &self,
        context: &WorkflowContext,
        constraints: &mut Vec<String>,
    ) -> Result<(), CoreError>;
}

/// Context registry for tracking available context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRegistry {
    pub project_id: String,
    pub available_context: HashMap<ContextType, Vec<ContextMetadata>>,
}

impl ContextRegistry {
    /// Create a new context registry
    pub fn new(project_id: String) -> Self {
        Self {
            project_id,
            available_context: HashMap::new(),
        }
    }

    /// Register context metadata
    pub fn register(&mut self, context_type: ContextType, metadata: ContextMetadata) {
        self.available_context
            .entry(context_type)
            .or_insert_with(Vec::new)
            .push(metadata);
    }

    /// Get registered context metadata
    pub fn get_metadata(&self, context_type: &ContextType) -> Option<&Vec<ContextMetadata>> {
        self.available_context.get(context_type)
    }

    /// Get all registered metadata
    pub fn get_all_metadata(&self) -> Vec<&ContextMetadata> {
        self.available_context
            .values()
            .flat_map(|items| items.iter())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_context_creation() {
        let context = WorkflowContext::new("project-1".to_string(), "analysis".to_string());
        assert_eq!(context.project_id, "project-1");
        assert_eq!(context.phase, "analysis");
        assert!(context.items.is_empty());
    }

    #[test]
    fn test_workflow_context_add_item() {
        let mut context = WorkflowContext::new("project-1".to_string(), "analysis".to_string());
        let metadata = ContextMetadata {
            context_type: ContextType::Business,
            file_path: PathBuf::from("requirements.md"),
            created_at: Utc::now(),
            last_modified: Utc::now(),
            source: "developer".to_string(),
            version: "1.0.0".to_string(),
        };
        let item = ContextItem {
            metadata,
            content: "Business requirements".to_string(),
            parsed: None,
        };
        context.add_item(ContextType::Business, item);
        assert_eq!(context.get_items(&ContextType::Business).unwrap().len(), 1);
    }

    #[test]
    fn test_context_registry_creation() {
        let registry = ContextRegistry::new("project-1".to_string());
        assert_eq!(registry.project_id, "project-1");
        assert!(registry.available_context.is_empty());
    }

    #[test]
    fn test_context_registry_register() {
        let mut registry = ContextRegistry::new("project-1".to_string());
        let metadata = ContextMetadata {
            context_type: ContextType::Business,
            file_path: PathBuf::from("requirements.md"),
            created_at: Utc::now(),
            last_modified: Utc::now(),
            source: "developer".to_string(),
            version: "1.0.0".to_string(),
        };
        registry.register(ContextType::Business, metadata);
        assert_eq!(
            registry.get_metadata(&ContextType::Business).unwrap().len(),
            1
        );
    }
}
