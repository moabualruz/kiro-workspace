//! Workspace abstractions and types
//!
//! Defines the Workspace trait and related types for workspace identity and behavior.

#![allow(dead_code)]

use crate::core::entity::Entity;
use crate::core::error::CoreResult;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Workspace type determines behavior and constraints
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceType {
    /// Personal workspace for individual development
    Personal,
    /// Commercial workspace for organizational development
    Commercial,
    /// Open-source workspace for community projects
    OpenSource,
}

impl std::fmt::Display for WorkspaceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkspaceType::Personal => write!(f, "personal"),
            WorkspaceType::Commercial => write!(f, "commercial"),
            WorkspaceType::OpenSource => write!(f, "open-source"),
        }
    }
}

/// Project purpose classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectPurpose {
    /// Personal project
    Personal,
    /// Commercial/proprietary project
    Commercial,
    /// Open-source project
    OpenSource,
    /// Internal/shared project
    Internal,
}

/// IP classification for projects
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IpClassification {
    /// Personal intellectual property
    Personal,
    /// Proprietary commercial IP
    Proprietary,
    /// Open-source IP
    OpenSource,
    /// Public domain
    Public,
}

/// Role in the workspace
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceRole {
    /// Administrator with full control
    Administrator,
    /// Architect who designs systems
    Architect,
    /// Developer who implements features
    Developer,
    /// Reviewer who approves changes
    Reviewer,
}

/// Workspace behavior configuration driven by identity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceBehavior {
    /// Whether learning includes proprietary projects
    pub learning_includes_proprietary: bool,
    /// Whether learning includes private projects
    pub learning_includes_private: bool,
    /// Whether IP boundaries are enforced
    pub enforces_ip_boundaries: bool,
    /// Namespace strategy
    pub namespace_strategy: NamespaceStrategy,
    /// Licensing enforcement level
    pub licensing_enforcement: LicensingEnforcement,
    /// Allowed project purposes
    pub allowed_purposes: Vec<ProjectPurpose>,
    /// Allowed IP classifications
    pub allowed_ip_classifications: Vec<IpClassification>,
}

/// Namespace strategy for workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NamespaceStrategy {
    /// Personal namespace (personal.*)
    Personal,
    /// Organizational namespace (com.org.*)
    Organizational(String),
    /// Community namespace (org.community.*)
    Community(String),
}

impl NamespaceStrategy {
    /// Get the namespace root
    pub fn root(&self) -> String {
        match self {
            NamespaceStrategy::Personal => "personal".to_string(),
            NamespaceStrategy::Organizational(org) => format!("com.{}", org),
            NamespaceStrategy::Community(community) => format!("org.{}", community),
        }
    }
}

/// Licensing enforcement level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LicensingEnforcement {
    /// Flexible licensing (personal workspaces)
    Flexible,
    /// Strict licensing (commercial workspaces)
    Strict,
    /// OSS-only licensing (open-source workspaces)
    OssOnly,
}

impl WorkspaceType {
    /// Get the namespace root for this workspace type
    pub fn namespace_root(&self, org_or_community: Option<&str>) -> String {
        match self {
            WorkspaceType::Personal => "personal".to_string(),
            WorkspaceType::Commercial => {
                format!("com.{}", org_or_community.unwrap_or("organization"))
            }
            WorkspaceType::OpenSource => {
                format!("org.{}", org_or_community.unwrap_or("community"))
            }
        }
    }

    /// Whether learning includes proprietary projects
    pub fn learning_includes_proprietary(&self) -> bool {
        matches!(self, WorkspaceType::Personal)
    }

    /// Whether learning includes private projects
    pub fn learning_includes_private(&self) -> bool {
        !matches!(self, WorkspaceType::OpenSource)
    }

    /// Whether IP boundaries are enforced
    pub fn enforces_ip_boundaries(&self) -> bool {
        !matches!(self, WorkspaceType::Personal)
    }

    /// Create behavior configuration for this workspace type
    pub fn create_behavior(&self, org_or_community: Option<String>) -> WorkspaceBehavior {
        match self {
            WorkspaceType::Personal => WorkspaceBehavior {
                learning_includes_proprietary: true,
                learning_includes_private: true,
                enforces_ip_boundaries: false,
                namespace_strategy: NamespaceStrategy::Personal,
                licensing_enforcement: LicensingEnforcement::Flexible,
                allowed_purposes: vec![ProjectPurpose::Personal, ProjectPurpose::Internal],
                allowed_ip_classifications: vec![
                    IpClassification::Personal,
                    IpClassification::Public,
                ],
            },
            WorkspaceType::Commercial => WorkspaceBehavior {
                learning_includes_proprietary: false,
                learning_includes_private: false,
                enforces_ip_boundaries: true,
                namespace_strategy: NamespaceStrategy::Organizational(
                    org_or_community.unwrap_or_else(|| "organization".to_string()),
                ),
                licensing_enforcement: LicensingEnforcement::Strict,
                allowed_purposes: vec![
                    ProjectPurpose::Commercial,
                    ProjectPurpose::Internal,
                    ProjectPurpose::OpenSource,
                ],
                allowed_ip_classifications: vec![
                    IpClassification::Proprietary,
                    IpClassification::OpenSource,
                    IpClassification::Public,
                ],
            },
            WorkspaceType::OpenSource => WorkspaceBehavior {
                learning_includes_proprietary: true,
                learning_includes_private: false,
                enforces_ip_boundaries: true,
                namespace_strategy: NamespaceStrategy::Community(
                    org_or_community.unwrap_or_else(|| "community".to_string()),
                ),
                licensing_enforcement: LicensingEnforcement::OssOnly,
                allowed_purposes: vec![ProjectPurpose::OpenSource, ProjectPurpose::Internal],
                allowed_ip_classifications: vec![
                    IpClassification::OpenSource,
                    IpClassification::Public,
                ],
            },
        }
    }
}

/// Workspace identity declaration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceIdentity {
    /// Type of workspace
    pub workspace_type: WorkspaceType,
    /// Name of the workspace
    pub name: String,
    /// Organization name (for commercial workspaces)
    pub organization: Option<String>,
    /// Community name (for open-source workspaces)
    pub community: Option<String>,
    /// Behavior configuration driven by identity
    #[serde(skip)]
    pub behavior: Option<WorkspaceBehavior>,
}

impl WorkspaceIdentity {
    /// Create a new personal workspace identity
    pub fn personal(name: impl Into<String>) -> Self {
        let name = name.into();
        let behavior = WorkspaceType::Personal.create_behavior(None);
        WorkspaceIdentity {
            workspace_type: WorkspaceType::Personal,
            name,
            organization: None,
            community: None,
            behavior: Some(behavior),
        }
    }

    /// Create a new commercial workspace identity
    pub fn commercial(name: impl Into<String>, organization: impl Into<String>) -> Self {
        let name = name.into();
        let org = organization.into();
        let behavior = WorkspaceType::Commercial.create_behavior(Some(org.clone()));
        WorkspaceIdentity {
            workspace_type: WorkspaceType::Commercial,
            name,
            organization: Some(org),
            community: None,
            behavior: Some(behavior),
        }
    }

    /// Create a new open-source workspace identity
    pub fn open_source(name: impl Into<String>, community: impl Into<String>) -> Self {
        let name = name.into();
        let comm = community.into();
        let behavior = WorkspaceType::OpenSource.create_behavior(Some(comm.clone()));
        WorkspaceIdentity {
            workspace_type: WorkspaceType::OpenSource,
            name,
            organization: None,
            community: Some(comm),
            behavior: Some(behavior),
        }
    }

    /// Get the namespace root for this workspace
    pub fn namespace_root(&self) -> String {
        let org_or_community = self.organization.as_deref().or(self.community.as_deref());
        self.workspace_type.namespace_root(org_or_community)
    }

    /// Get the behavior configuration
    pub fn behavior(&self) -> CoreResult<&WorkspaceBehavior> {
        self.behavior.as_ref().ok_or_else(|| {
            crate::core::error::CoreError::InvalidIdentity(
                "Workspace behavior not initialized".to_string(),
            )
        })
    }

    /// Initialize behavior if not already initialized
    pub fn ensure_behavior(&mut self) -> CoreResult<()> {
        if self.behavior.is_none() {
            let org_or_community = self.organization.clone().or_else(|| self.community.clone());
            self.behavior = Some(self.workspace_type.create_behavior(org_or_community));
        }
        Ok(())
    }

    /// Validate the workspace identity
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidIdentity(
                "Workspace name cannot be empty".to_string(),
            ));
        }

        // Validate name format (alphanumeric, hyphens, underscores)
        if !self
            .name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return Err(crate::core::error::CoreError::InvalidIdentity(
                "Workspace name must contain only alphanumeric characters, hyphens, and underscores"
                    .to_string(),
            ));
        }

        match self.workspace_type {
            WorkspaceType::Personal => {
                if self.organization.is_some() || self.community.is_some() {
                    return Err(crate::core::error::CoreError::InvalidIdentity(
                        "Personal workspace should not have organization or community".to_string(),
                    ));
                }
            }
            WorkspaceType::Commercial => {
                if self.organization.is_none() {
                    return Err(crate::core::error::CoreError::InvalidIdentity(
                        "Commercial workspace must have organization".to_string(),
                    ));
                }
                if let Some(org) = &self.organization {
                    if org.is_empty() {
                        return Err(crate::core::error::CoreError::InvalidIdentity(
                            "Organization name cannot be empty".to_string(),
                        ));
                    }
                }
            }
            WorkspaceType::OpenSource => {
                if self.community.is_none() {
                    return Err(crate::core::error::CoreError::InvalidIdentity(
                        "Open-source workspace must have community".to_string(),
                    ));
                }
                if let Some(comm) = &self.community {
                    if comm.is_empty() {
                        return Err(crate::core::error::CoreError::InvalidIdentity(
                            "Community name cannot be empty".to_string(),
                        ));
                    }
                }
            }
        }

        Ok(())
    }
}

/// Workspace trait defines the interface for workspace operations
pub trait Workspace: Send + Sync {
    /// Get the workspace identity
    fn identity(&self) -> &WorkspaceIdentity;

    /// Get the workspace type
    fn workspace_type(&self) -> WorkspaceType {
        self.identity().workspace_type
    }

    /// Get the namespace root
    fn namespace_root(&self) -> String {
        self.identity().namespace_root()
    }

    /// Get all projects in the workspace
    fn projects(&self) -> CoreResult<Vec<String>>;

    /// Get a specific project by name
    fn get_project(&self, name: &str) -> CoreResult<Option<Box<dyn Project>>>;

    /// Create a new project
    fn create_project(&mut self, name: &str, metadata: ProjectMetadata) -> CoreResult<()>;

    /// Get workspace metadata
    fn metadata(&self) -> CoreResult<HashMap<String, serde_json::Value>>;

    /// Update workspace metadata
    fn update_metadata(&mut self, key: &str, value: serde_json::Value) -> CoreResult<()>;
}

/// Project metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// Project name
    pub name: String,
    /// Project description
    pub description: Option<String>,
    /// Technology stack
    pub technology_stack: Option<String>,
    /// Architecture type
    pub architecture: Option<String>,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ProjectMetadata {
    /// Create new project metadata
    pub fn new(name: impl Into<String>) -> Self {
        ProjectMetadata {
            name: name.into(),
            description: None,
            technology_stack: None,
            architecture: None,
            metadata: HashMap::new(),
        }
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set technology stack
    pub fn with_technology_stack(mut self, stack: impl Into<String>) -> Self {
        self.technology_stack = Some(stack.into());
        self
    }

    /// Set architecture
    pub fn with_architecture(mut self, architecture: impl Into<String>) -> Self {
        self.architecture = Some(architecture.into());
        self
    }

    /// Validate project metadata
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidMetadata(
                "Project name cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Project trait defines the interface for project operations
pub trait Project: Send + Sync {
    /// Get the project name
    fn name(&self) -> &str;

    /// Get the project metadata
    fn metadata(&self) -> CoreResult<ProjectMetadata>;

    /// Get all entities in the project
    fn entities(&self) -> CoreResult<Vec<String>>;

    /// Get a specific entity by name
    fn get_entity(&self, name: &str) -> CoreResult<Option<Box<dyn Entity>>>;

    /// Add an entity to the project
    fn add_entity(&mut self, entity: Box<dyn Entity>) -> CoreResult<()>;

    /// Get project-level metadata
    fn get_metadata(&self, key: &str) -> CoreResult<Option<serde_json::Value>>;

    /// Update project-level metadata
    fn set_metadata(&mut self, key: &str, value: serde_json::Value) -> CoreResult<()>;
}

/// Access control manager for workspace operations
#[derive(Debug, Clone)]
pub struct AccessControlManager {
    /// Role-based permissions
    permissions: HashMap<WorkspaceRole, HashSet<String>>,
}

impl AccessControlManager {
    /// Create a new access control manager with default permissions
    pub fn new() -> Self {
        let mut permissions = HashMap::new();

        // Administrator: all permissions
        let admin_perms = vec![
            "create_workspace",
            "modify_workspace_rules",
            "create_project",
            "modify_project",
            "delete_project",
            "approve_changes",
            "manage_users",
            "configure_governance",
            "modify_templates",
            "enforce_consistency",
            "archive_project",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect();
        permissions.insert(WorkspaceRole::Administrator, admin_perms);

        // Architect: design and consistency
        let architect_perms = vec![
            "create_project",
            "modify_project",
            "approve_changes",
            "modify_templates",
            "enforce_consistency",
            "archive_project",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect();
        permissions.insert(WorkspaceRole::Architect, architect_perms);

        // Developer: create and modify
        let developer_perms = vec![
            "create_project",
            "modify_project",
            "request_approval",
            "execute_generation",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect();
        permissions.insert(WorkspaceRole::Developer, developer_perms);

        // Reviewer: review and approve
        let reviewer_perms = vec!["review_changes", "approve_changes"]
            .into_iter()
            .map(|s| s.to_string())
            .collect();
        permissions.insert(WorkspaceRole::Reviewer, reviewer_perms);

        AccessControlManager { permissions }
    }

    /// Check if a role has permission for an action
    pub fn has_permission(&self, role: WorkspaceRole, action: &str) -> bool {
        self.permissions
            .get(&role)
            .map(|perms| perms.contains(action))
            .unwrap_or(false)
    }

    /// Get all permissions for a role
    pub fn get_permissions(&self, role: WorkspaceRole) -> Vec<String> {
        self.permissions
            .get(&role)
            .map(|perms| perms.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Add a permission to a role
    pub fn add_permission(&mut self, role: WorkspaceRole, action: impl Into<String>) {
        self.permissions
            .entry(role)
            .or_default()
            .insert(action.into());
    }

    /// Remove a permission from a role
    pub fn remove_permission(&mut self, role: WorkspaceRole, action: &str) -> bool {
        self.permissions
            .get_mut(&role)
            .map(|perms| perms.remove(action))
            .unwrap_or(false)
    }
}

impl Default for AccessControlManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Namespace registry for collision detection and management
#[derive(Debug, Clone)]
pub struct NamespaceRegistry {
    /// All registered namespaces
    namespaces: HashMap<String, String>, // namespace -> project_name
    /// Reserved namespaces
    reserved: HashSet<String>,
}

impl NamespaceRegistry {
    /// Create a new namespace registry
    pub fn new() -> Self {
        NamespaceRegistry {
            namespaces: HashMap::new(),
            reserved: HashSet::new(),
        }
    }

    /// Register a namespace for a project
    pub fn register(
        &mut self,
        namespace: impl Into<String>,
        project: impl Into<String>,
    ) -> CoreResult<()> {
        let ns = namespace.into();
        let proj = project.into();

        if self.namespaces.contains_key(&ns) || self.reserved.contains(&ns) {
            return Err(crate::core::error::CoreError::NamespaceCollision(format!(
                "Namespace '{}' is already in use",
                ns
            )));
        }

        self.namespaces.insert(ns, proj);
        Ok(())
    }

    /// Reserve a namespace
    pub fn reserve(&mut self, namespace: impl Into<String>) -> CoreResult<()> {
        let ns = namespace.into();

        if self.namespaces.contains_key(&ns) || self.reserved.contains(&ns) {
            return Err(crate::core::error::CoreError::NamespaceCollision(format!(
                "Namespace '{}' is already reserved",
                ns
            )));
        }

        self.reserved.insert(ns);
        Ok(())
    }

    /// Check if a namespace is available
    pub fn is_available(&self, namespace: &str) -> bool {
        !self.namespaces.contains_key(namespace) && !self.reserved.contains(namespace)
    }

    /// Get the project for a namespace
    pub fn get_project(&self, namespace: &str) -> Option<String> {
        self.namespaces.get(namespace).cloned()
    }

    /// Unregister a namespace
    pub fn unregister(&mut self, namespace: &str) -> bool {
        self.namespaces.remove(namespace).is_some()
    }

    /// Generate alternative namespaces if collision detected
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

    /// Get all registered namespaces
    pub fn all_namespaces(&self) -> Vec<String> {
        self.namespaces.keys().cloned().collect()
    }
}

impl Default for NamespaceRegistry {
    fn default() -> Self {
        Self::new()
    }
}
