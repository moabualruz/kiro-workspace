//! Namespace management system for AutoHelper
//!
//! Provides namespace generation, validation, collision detection, and propagation.

use crate::core::error::CoreResult;
use crate::core::workspace::WorkspaceType;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Namespace generator for different workspace types
#[derive(Debug, Clone)]
pub struct NamespaceGenerator {
    /// Workspace type
    workspace_type: WorkspaceType,
    /// Organization or community name
    org_or_community: Option<String>,
}

impl NamespaceGenerator {
    /// Create a new namespace generator
    pub fn new(workspace_type: WorkspaceType, org_or_community: Option<String>) -> Self {
        NamespaceGenerator {
            workspace_type,
            org_or_community,
        }
    }

    /// Generate namespace for a project
    pub fn generate_project_namespace(&self, project_name: &str) -> CoreResult<String> {
        NamespaceValidator::validate_name(project_name)?;

        let namespace = match self.workspace_type {
            WorkspaceType::Personal => {
                format!("personal.{}", project_name)
            }
            WorkspaceType::Commercial => {
                let org = self.org_or_community.as_deref().unwrap_or("organization");
                format!("com.{}.{}", org, project_name)
            }
            WorkspaceType::OpenSource => {
                let community = self.org_or_community.as_deref().unwrap_or("community");
                format!("org.{}.{}", community, project_name)
            }
        };

        Ok(namespace)
    }

    /// Generate namespace for a module within a project
    pub fn generate_module_namespace(
        &self,
        project_namespace: &str,
        module_name: &str,
    ) -> CoreResult<String> {
        NamespaceValidator::validate_name(module_name)?;
        Ok(format!("{}.{}", project_namespace, module_name))
    }

    /// Generate namespace for a component within a module
    pub fn generate_component_namespace(
        &self,
        module_namespace: &str,
        component_name: &str,
    ) -> CoreResult<String> {
        NamespaceValidator::validate_name(component_name)?;
        Ok(format!("{}.{}", module_namespace, component_name))
    }

    /// Generate full namespace path
    pub fn generate_full_namespace(
        &self,
        project_name: &str,
        module_name: Option<&str>,
        component_name: Option<&str>,
    ) -> CoreResult<String> {
        let project_ns = self.generate_project_namespace(project_name)?;

        let with_module = if let Some(module) = module_name {
            self.generate_module_namespace(&project_ns, module)?
        } else {
            project_ns
        };

        if let Some(component) = component_name {
            self.generate_component_namespace(&with_module, component)
        } else {
            Ok(with_module)
        }
    }
}

/// Namespace validator
pub struct NamespaceValidator;

impl NamespaceValidator {
    /// Validate namespace format
    pub fn validate_format(namespace: &str) -> CoreResult<()> {
        if namespace.is_empty() {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Namespace cannot be empty".to_string(),
            ));
        }

        if namespace.len() > 255 {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Namespace exceeds maximum length of 255 characters".to_string(),
            ));
        }

        // Check for valid characters: lowercase, alphanumeric, dots, hyphens
        for part in namespace.split('.') {
            if part.is_empty() {
                return Err(crate::core::error::CoreError::InvalidNamespace(
                    "Namespace parts cannot be empty".to_string(),
                ));
            }

            if !part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                return Err(crate::core::error::CoreError::InvalidNamespace(
                    format!(
                        "Namespace part '{}' contains invalid characters. Only lowercase, digits, and hyphens allowed",
                        part
                    ),
                ));
            }

            // Part cannot start or end with hyphen
            if part.starts_with('-') || part.ends_with('-') {
                return Err(crate::core::error::CoreError::InvalidNamespace(format!(
                    "Namespace part '{}' cannot start or end with hyphen",
                    part
                )));
            }
        }

        Ok(())
    }

    /// Validate a single name component
    pub fn validate_name(name: &str) -> CoreResult<()> {
        if name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Name cannot be empty".to_string(),
            ));
        }

        if name.len() > 63 {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Name exceeds maximum length of 63 characters".to_string(),
            ));
        }

        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Name contains invalid characters. Only lowercase, digits, hyphens, and underscores allowed"
                    .to_string(),
            ));
        }

        if name.starts_with('-') || name.ends_with('-') {
            return Err(crate::core::error::CoreError::InvalidNamespace(
                "Name cannot start or end with hyphen".to_string(),
            ));
        }

        Ok(())
    }

    /// Check if namespace is reserved
    pub fn is_reserved(namespace: &str) -> bool {
        const RESERVED: &[&str] = &[
            "system", "admin", "root", "internal", "reserved", "test", "tmp",
        ];
        RESERVED.iter().any(|r| namespace.starts_with(r))
    }

    /// Validate complete namespace
    pub fn validate(namespace: &str) -> CoreResult<()> {
        Self::validate_format(namespace)?;

        if Self::is_reserved(namespace) {
            return Err(crate::core::error::CoreError::InvalidNamespace(format!(
                "Namespace '{}' is reserved",
                namespace
            )));
        }

        Ok(())
    }
}

/// Namespace metadata for tracking and relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceMetadata {
    /// Namespace string
    pub namespace: String,
    /// Associated project name
    pub project_name: String,
    /// Parent namespace (if any)
    pub parent_namespace: Option<String>,
    /// Creation timestamp
    pub created_at: String,
    /// Creator identifier
    pub created_by: String,
    /// Namespace status
    pub status: NamespaceStatus,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Namespace status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NamespaceStatus {
    /// Active namespace
    Active,
    /// Deprecated namespace
    Deprecated,
    /// Reserved for future use
    Reserved,
}

/// Enhanced namespace registry with metadata tracking
#[derive(Debug, Clone)]
pub struct EnhancedNamespaceRegistry {
    /// All registered namespaces with metadata
    namespaces: HashMap<String, NamespaceMetadata>,
    /// Namespace hierarchy (parent -> children)
    hierarchy: HashMap<String, HashSet<String>>,
    /// Project to namespaces mapping
    project_namespaces: HashMap<String, Vec<String>>,
}

impl EnhancedNamespaceRegistry {
    /// Create a new enhanced namespace registry
    pub fn new() -> Self {
        EnhancedNamespaceRegistry {
            namespaces: HashMap::new(),
            hierarchy: HashMap::new(),
            project_namespaces: HashMap::new(),
        }
    }

    /// Register a namespace with metadata
    pub fn register_with_metadata(
        &mut self,
        namespace: impl Into<String>,
        project_name: impl Into<String>,
        created_by: impl Into<String>,
    ) -> CoreResult<()> {
        let ns = namespace.into();
        let proj = project_name.into();
        let creator = created_by.into();

        // Validate namespace
        NamespaceValidator::validate(&ns)?;

        // Check for collision
        if self.namespaces.contains_key(&ns) {
            return Err(crate::core::error::CoreError::NamespaceCollision(format!(
                "Namespace '{}' is already registered",
                ns
            )));
        }

        // Check for partial collisions (parent/child relationships)
        if self.has_collision(&ns) {
            return Err(crate::core::error::CoreError::NamespaceCollision(format!(
                "Namespace '{}' conflicts with existing namespaces",
                ns
            )));
        }

        // Determine parent namespace
        let parent_namespace = self.find_parent_namespace(&ns);

        // Create metadata
        let metadata = NamespaceMetadata {
            namespace: ns.clone(),
            project_name: proj.clone(),
            parent_namespace: parent_namespace.clone(),
            created_at: chrono::Utc::now().to_rfc3339(),
            created_by: creator,
            status: NamespaceStatus::Active,
            metadata: HashMap::new(),
        };

        // Register namespace
        self.namespaces.insert(ns.clone(), metadata);

        // Update hierarchy
        if let Some(parent) = parent_namespace {
            self.hierarchy
                .entry(parent)
                .or_insert_with(HashSet::new)
                .insert(ns.clone());
        }

        // Update project mapping
        self.project_namespaces
            .entry(proj)
            .or_insert_with(Vec::new)
            .push(ns);

        Ok(())
    }

    /// Check if namespace has collision with existing namespaces
    fn has_collision(&self, namespace: &str) -> bool {
        // Check if any existing namespace is a parent or child
        for existing in self.namespaces.keys() {
            if namespace.starts_with(&format!("{}.", existing))
                || existing.starts_with(&format!("{}.", namespace))
            {
                return true;
            }
        }
        false
    }

    /// Find parent namespace
    fn find_parent_namespace(&self, namespace: &str) -> Option<String> {
        let parts: Vec<&str> = namespace.split('.').collect();
        for i in (1..parts.len()).rev() {
            let potential_parent = parts[..i].join(".");
            if self.namespaces.contains_key(&potential_parent) {
                return Some(potential_parent);
            }
        }
        None
    }

    /// Get namespace metadata
    pub fn get_metadata(&self, namespace: &str) -> Option<&NamespaceMetadata> {
        self.namespaces.get(namespace)
    }

    /// Get all namespaces for a project
    pub fn get_project_namespaces(&self, project_name: &str) -> Vec<String> {
        self.project_namespaces
            .get(project_name)
            .cloned()
            .unwrap_or_default()
    }

    /// Get child namespaces
    pub fn get_children(&self, namespace: &str) -> Vec<String> {
        self.hierarchy
            .get(namespace)
            .map(|children| children.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Check if namespace is available
    pub fn is_available(&self, namespace: &str) -> bool {
        !self.namespaces.contains_key(namespace) && !self.has_collision(namespace)
    }

    /// Suggest alternative namespaces
    pub fn suggest_alternatives(&self, base_namespace: &str, count: usize) -> Vec<String> {
        let mut suggestions = Vec::new();
        for i in 1..=count {
            let candidate = format!("{}-{}", base_namespace, i);
            if self.is_available(&candidate) {
                suggestions.push(candidate);
            }
        }
        suggestions
    }

    /// Unregister a namespace
    pub fn unregister(&mut self, namespace: &str) -> CoreResult<()> {
        if let Some(metadata) = self.namespaces.remove(namespace) {
            // Remove from project mapping
            if let Some(namespaces) = self.project_namespaces.get_mut(&metadata.project_name) {
                namespaces.retain(|ns| ns != namespace);
            }

            // Remove from hierarchy
            if let Some(parent) = &metadata.parent_namespace {
                if let Some(children) = self.hierarchy.get_mut(parent) {
                    children.remove(namespace);
                }
            }

            // Remove as parent
            self.hierarchy.remove(namespace);

            Ok(())
        } else {
            Err(crate::core::error::CoreError::NamespaceNotFound(format!(
                "Namespace '{}' not found",
                namespace
            )))
        }
    }

    /// Get all registered namespaces
    pub fn all_namespaces(&self) -> Vec<String> {
        self.namespaces.keys().cloned().collect()
    }

    /// Get all projects
    pub fn all_projects(&self) -> Vec<String> {
        self.project_namespaces.keys().cloned().collect()
    }
}

impl Default for EnhancedNamespaceRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Namespace propagation engine for updating references
#[derive(Debug, Clone)]
pub struct NamespacePropagationEngine {
    /// Change log for tracking propagation
    changes: Vec<NamespaceChange>,
}

/// Namespace change record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceChange {
    /// Old namespace
    pub old_namespace: String,
    /// New namespace
    pub new_namespace: String,
    /// Type of change
    pub change_type: ChangeType,
    /// Timestamp
    pub timestamp: String,
    /// Status
    pub status: PropagationStatus,
}

/// Type of namespace change
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeType {
    /// Namespace was created
    Created,
    /// Namespace was renamed
    Renamed,
    /// Namespace was deprecated
    Deprecated,
    /// Namespace was deleted
    Deleted,
}

/// Propagation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PropagationStatus {
    /// Propagation pending
    Pending,
    /// Propagation in progress
    InProgress,
    /// Propagation completed
    Completed,
    /// Propagation failed
    Failed,
}

impl NamespacePropagationEngine {
    /// Create a new propagation engine
    pub fn new() -> Self {
        NamespacePropagationEngine {
            changes: Vec::new(),
        }
    }

    /// Record a namespace change
    pub fn record_change(
        &mut self,
        old_namespace: impl Into<String>,
        new_namespace: impl Into<String>,
        change_type: ChangeType,
    ) -> CoreResult<()> {
        let change = NamespaceChange {
            old_namespace: old_namespace.into(),
            new_namespace: new_namespace.into(),
            change_type,
            timestamp: chrono::Utc::now().to_rfc3339(),
            status: PropagationStatus::Pending,
        };

        self.changes.push(change);
        Ok(())
    }

    /// Get all changes
    pub fn get_changes(&self) -> &[NamespaceChange] {
        &self.changes
    }

    /// Get changes for a namespace
    pub fn get_changes_for_namespace(&self, namespace: &str) -> Vec<&NamespaceChange> {
        self.changes
            .iter()
            .filter(|c| c.old_namespace == namespace || c.new_namespace == namespace)
            .collect()
    }

    /// Mark change as completed
    pub fn mark_completed(&mut self, index: usize) -> CoreResult<()> {
        if index < self.changes.len() {
            self.changes[index].status = PropagationStatus::Completed;
            Ok(())
        } else {
            Err(crate::core::error::CoreError::InvalidIndex(
                "Change index out of bounds".to_string(),
            ))
        }
    }

    /// Mark change as failed
    pub fn mark_failed(&mut self, index: usize) -> CoreResult<()> {
        if index < self.changes.len() {
            self.changes[index].status = PropagationStatus::Failed;
            Ok(())
        } else {
            Err(crate::core::error::CoreError::InvalidIndex(
                "Change index out of bounds".to_string(),
            ))
        }
    }

    /// Clear completed changes
    pub fn clear_completed(&mut self) {
        self.changes
            .retain(|c| c.status != PropagationStatus::Completed);
    }
}

impl Default for NamespacePropagationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_namespace_generator_personal() {
        let gen = NamespaceGenerator::new(WorkspaceType::Personal, None);
        let ns = gen.generate_project_namespace("my-project").unwrap();
        assert_eq!(ns, "personal.my-project");
    }

    #[test]
    fn test_namespace_generator_commercial() {
        let gen = NamespaceGenerator::new(WorkspaceType::Commercial, Some("acme".to_string()));
        let ns = gen.generate_project_namespace("api").unwrap();
        assert_eq!(ns, "com.acme.api");
    }

    #[test]
    fn test_namespace_generator_opensource() {
        let gen = NamespaceGenerator::new(WorkspaceType::OpenSource, Some("apache".to_string()));
        let ns = gen.generate_project_namespace("kafka").unwrap();
        assert_eq!(ns, "org.apache.kafka");
    }

    #[test]
    fn test_namespace_validator_format() {
        assert!(NamespaceValidator::validate_format("personal.my-project").is_ok());
        assert!(NamespaceValidator::validate_format("com.acme.api").is_ok());
        assert!(NamespaceValidator::validate_format("org.apache.kafka").is_ok());
    }

    #[test]
    fn test_namespace_validator_invalid_format() {
        assert!(NamespaceValidator::validate_format("Personal.MyProject").is_err());
        assert!(NamespaceValidator::validate_format("com..acme").is_err());
        assert!(NamespaceValidator::validate_format("-invalid").is_err());
    }

    #[test]
    fn test_namespace_validator_reserved() {
        assert!(NamespaceValidator::is_reserved("system.admin"));
        assert!(NamespaceValidator::is_reserved("admin.users"));
        assert!(!NamespaceValidator::is_reserved("personal.my-project"));
    }

    #[test]
    fn test_enhanced_registry_register() {
        let mut registry = EnhancedNamespaceRegistry::new();
        assert!(registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .is_ok());
        assert!(registry.get_metadata("personal.my-project").is_some());
    }

    #[test]
    fn test_enhanced_registry_collision() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();
        assert!(registry
            .register_with_metadata("personal.my-project", "other-project", "user1")
            .is_err());
    }

    #[test]
    fn test_enhanced_registry_hierarchy() {
        let mut registry = EnhancedNamespaceRegistry::new();
        registry
            .register_with_metadata("personal.my-project", "my-project", "user1")
            .unwrap();
        registry
            .register_with_metadata("personal.my-project.users", "my-project", "user1")
            .unwrap();

        let children = registry.get_children("personal.my-project");
        assert_eq!(children.len(), 1);
        assert_eq!(children[0], "personal.my-project.users");
    }

    #[test]
    fn test_propagation_engine() {
        let mut engine = NamespacePropagationEngine::new();
        engine
            .record_change(
                "personal.old-name",
                "personal.new-name",
                ChangeType::Renamed,
            )
            .unwrap();

        assert_eq!(engine.get_changes().len(), 1);
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Pending);

        engine.mark_completed(0).unwrap();
        assert_eq!(engine.get_changes()[0].status, PropagationStatus::Completed);
    }
}
