//! Project Isolation Enforcement
//!
//! This module provides project isolation enforcement to prevent cross-project contamination
//! and ensure that projects remain independent unless explicitly instructed to share resources.
//!
//! Key concepts:
//! - **Isolation by Default**: Projects are isolated unless explicitly shared
//! - **Explicit Sharing**: Sharing requires explicit declaration and approval
//! - **Isolation Validation**: Validates that operations respect project boundaries
//! - **Cross-Project Prevention**: Prevents unintended cross-project references

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Project scope identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectScope {
    /// Project name
    pub project_name: String,
    /// Project path (e.g., "projects/my-project" or "projects/product-1/mobile-app")
    pub project_path: String,
    /// Parent product (if grouped)
    pub parent_product: Option<String>,
}

impl ProjectScope {
    /// Create a new project scope
    pub fn new(project_name: String, project_path: String) -> Self {
        Self {
            project_name,
            project_path,
            parent_product: None,
        }
    }

    /// Create a project scope with parent product
    pub fn with_parent(project_name: String, project_path: String, parent_product: String) -> Self {
        Self {
            project_name,
            project_path,
            parent_product: Some(parent_product),
        }
    }

    /// Check if this scope is in the same product as another
    pub fn same_product(&self, other: &ProjectScope) -> bool {
        match (&self.parent_product, &other.parent_product) {
            (Some(p1), Some(p2)) => p1 == p2,
            _ => false,
        }
    }
}

/// Sharing declaration for cross-project resources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingDeclaration {
    /// Unique identifier for this sharing
    pub id: String,
    /// Type of shared resource
    pub resource_type: SharingType,
    /// Projects that share this resource
    pub shared_projects: Vec<String>,
    /// Location of shared resource
    pub resource_location: String,
    /// Whether approval is required
    pub approval_required: bool,
    /// Approval status
    pub approval_status: ApprovalStatus,
    /// When this sharing was declared
    pub created_at: DateTime<Utc>,
    /// Who declared this sharing
    pub created_by: String,
    /// Description of what is shared
    pub description: String,
}

/// Type of shared resource
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SharingType {
    /// Shared service or library
    Service,
    /// Shared data types or schemas
    Schema,
    /// Shared utilities or helpers
    Utility,
    /// Shared API definitions
    Api,
    /// Shared configuration
    Configuration,
    /// Shared SDK
    Sdk,
    /// Other shared resource
    Other,
}

/// Approval status for sharing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalStatus {
    /// Pending approval
    Pending,
    /// Approved
    Approved,
    /// Rejected
    Rejected,
    /// Revoked
    Revoked,
}

/// Cross-project reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossProjectReference {
    /// Source project
    pub source_project: String,
    /// Target project
    pub target_project: String,
    /// Type of reference
    pub reference_type: ReferenceType,
    /// Location in source code
    pub location: String,
    /// Whether this reference is allowed
    pub is_allowed: bool,
    /// Reason if not allowed
    pub reason: Option<String>,
}

/// Type of cross-project reference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReferenceType {
    /// Import or include
    Import,
    /// Dependency
    Dependency,
    /// API call
    ApiCall,
    /// Data access
    DataAccess,
    /// Event subscription
    EventSubscription,
    /// Other reference
    Other,
}

/// Isolation violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolationViolation {
    /// Violation ID
    pub id: String,
    /// Source project
    pub source_project: String,
    /// Target project
    pub target_project: String,
    /// Type of violation
    pub violation_type: ViolationType,
    /// Severity of violation
    pub severity: ViolationSeverity,
    /// Location of violation
    pub location: String,
    /// Description of violation
    pub description: String,
    /// When violation was detected
    pub detected_at: DateTime<Utc>,
    /// Whether violation has been resolved
    pub resolved: bool,
}

/// Type of isolation violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViolationType {
    /// Unintended cross-project reference
    UnintendedReference,
    /// Cross-project namespace collision
    NamespaceCollision,
    /// Cross-project metadata reference
    MetadataReference,
    /// Cross-project data access
    DataAccess,
    /// Other violation
    Other,
}

/// Severity of isolation violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ViolationSeverity {
    /// Low severity
    Low,
    /// Medium severity
    Medium,
    /// High severity
    High,
    /// Critical severity
    Critical,
}

/// Isolation validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolationValidationResult {
    /// Whether validation passed
    pub is_valid: bool,
    /// Violations found
    pub violations: Vec<IsolationViolation>,
    /// Warnings
    pub warnings: Vec<String>,
    /// Timestamp of validation
    pub validated_at: DateTime<Utc>,
}

/// Project Isolation Enforcer
///
/// Enforces project isolation and prevents cross-project contamination.
pub struct ProjectIsolationEnforcer {
    /// Registered projects
    projects: Arc<RwLock<HashMap<String, ProjectScope>>>,
    /// Sharing declarations
    sharing_declarations: Arc<RwLock<HashMap<String, SharingDeclaration>>>,
    /// Cross-project references
    cross_project_references: Arc<RwLock<Vec<CrossProjectReference>>>,
    /// Isolation violations
    violations: Arc<RwLock<Vec<IsolationViolation>>>,
}

impl ProjectIsolationEnforcer {
    /// Create a new project isolation enforcer
    pub fn new() -> Self {
        Self {
            projects: Arc::new(RwLock::new(HashMap::new())),
            sharing_declarations: Arc::new(RwLock::new(HashMap::new())),
            cross_project_references: Arc::new(RwLock::new(Vec::new())),
            violations: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Register a project
    pub fn register_project(&self, scope: ProjectScope) -> Result<(), String> {
        let mut projects = self.projects.write().map_err(|e| e.to_string())?;

        // Check for namespace collisions
        for existing in projects.values() {
            if existing.project_name == scope.project_name
                && existing.project_path != scope.project_path
            {
                return Err(format!(
                    "Project name collision: {} already exists at {}",
                    scope.project_name, existing.project_path
                ));
            }
        }

        projects.insert(scope.project_name.clone(), scope);
        Ok(())
    }

    /// Unregister a project
    pub fn unregister_project(&self, project_name: &str) -> Result<(), String> {
        let mut projects = self.projects.write().map_err(|e| e.to_string())?;
        projects.remove(project_name);
        Ok(())
    }

    /// Get a registered project
    pub fn get_project(&self, project_name: &str) -> Result<Option<ProjectScope>, String> {
        let projects = self.projects.read().map_err(|e| e.to_string())?;
        Ok(projects.get(project_name).cloned())
    }

    /// Declare sharing between projects
    pub fn declare_sharing(
        &self,
        id: String,
        resource_type: SharingType,
        shared_projects: Vec<String>,
        resource_location: String,
        description: String,
    ) -> Result<SharingDeclaration, String> {
        // Validate that all projects exist
        let projects = self.projects.read().map_err(|e| e.to_string())?;
        for project in &shared_projects {
            if !projects.contains_key(project) {
                return Err(format!("Project {} not found", project));
            }
        }
        drop(projects);

        let declaration = SharingDeclaration {
            id: id.clone(),
            resource_type,
            shared_projects,
            resource_location,
            approval_required: true,
            approval_status: ApprovalStatus::Pending,
            created_at: Utc::now(),
            created_by: "system".to_string(),
            description,
        };

        let mut declarations = self
            .sharing_declarations
            .write()
            .map_err(|e| e.to_string())?;
        declarations.insert(id, declaration.clone());
        Ok(declaration)
    }

    /// Approve sharing declaration
    pub fn approve_sharing(&self, id: &str) -> Result<(), String> {
        let mut declarations = self
            .sharing_declarations
            .write()
            .map_err(|e| e.to_string())?;

        if let Some(declaration) = declarations.get_mut(id) {
            declaration.approval_status = ApprovalStatus::Approved;
            Ok(())
        } else {
            Err(format!("Sharing declaration {} not found", id))
        }
    }

    /// Reject sharing declaration
    pub fn reject_sharing(&self, id: &str) -> Result<(), String> {
        let mut declarations = self
            .sharing_declarations
            .write()
            .map_err(|e| e.to_string())?;

        if let Some(declaration) = declarations.get_mut(id) {
            declaration.approval_status = ApprovalStatus::Rejected;
            Ok(())
        } else {
            Err(format!("Sharing declaration {} not found", id))
        }
    }

    /// Get sharing declarations
    pub fn get_sharing_declarations(&self) -> Result<Vec<SharingDeclaration>, String> {
        let declarations = self
            .sharing_declarations
            .read()
            .map_err(|e| e.to_string())?;
        Ok(declarations.values().cloned().collect())
    }

    /// Check if cross-project reference is allowed
    pub fn is_cross_project_allowed(
        &self,
        source_project: &str,
        target_project: &str,
    ) -> Result<bool, String> {
        if source_project == target_project {
            return Ok(true); // Same project is always allowed
        }

        let declarations = self
            .sharing_declarations
            .read()
            .map_err(|e| e.to_string())?;

        // Check if there's an approved sharing declaration
        for declaration in declarations.values() {
            if declaration.approval_status == ApprovalStatus::Approved {
                if declaration
                    .shared_projects
                    .contains(&source_project.to_string())
                    && declaration
                        .shared_projects
                        .contains(&target_project.to_string())
                {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Record a cross-project reference
    pub fn record_reference(
        &self,
        source_project: String,
        target_project: String,
        reference_type: ReferenceType,
        location: String,
    ) -> Result<(), String> {
        let is_allowed = self.is_cross_project_allowed(&source_project, &target_project)?;

        let reference = CrossProjectReference {
            source_project,
            target_project,
            reference_type,
            location,
            is_allowed,
            reason: if !is_allowed {
                Some("Cross-project reference not explicitly shared".to_string())
            } else {
                None
            },
        };

        let mut references = self
            .cross_project_references
            .write()
            .map_err(|e| e.to_string())?;
        references.push(reference);
        Ok(())
    }

    /// Get cross-project references
    pub fn get_cross_project_references(&self) -> Result<Vec<CrossProjectReference>, String> {
        let references = self
            .cross_project_references
            .read()
            .map_err(|e| e.to_string())?;
        Ok(references.clone())
    }

    /// Record an isolation violation
    pub fn record_violation(
        &self,
        source_project: String,
        target_project: String,
        violation_type: ViolationType,
        severity: ViolationSeverity,
        location: String,
        description: String,
    ) -> Result<(), String> {
        let violation = IsolationViolation {
            id: format!("violation-{}", uuid::Uuid::new_v4()),
            source_project,
            target_project,
            violation_type,
            severity,
            location,
            description,
            detected_at: Utc::now(),
            resolved: false,
        };

        let mut violations = self.violations.write().map_err(|e| e.to_string())?;
        violations.push(violation);
        Ok(())
    }

    /// Get isolation violations
    pub fn get_violations(&self) -> Result<Vec<IsolationViolation>, String> {
        let violations = self.violations.read().map_err(|e| e.to_string())?;
        Ok(violations.clone())
    }

    /// Validate project isolation
    pub fn validate_isolation(&self) -> Result<IsolationValidationResult, String> {
        let references = self
            .cross_project_references
            .read()
            .map_err(|e| e.to_string())?;

        let mut violations = Vec::new();

        for reference in references.iter() {
            if !reference.is_allowed {
                violations.push(IsolationViolation {
                    id: format!("violation-{}", uuid::Uuid::new_v4()),
                    source_project: reference.source_project.clone(),
                    target_project: reference.target_project.clone(),
                    violation_type: ViolationType::UnintendedReference,
                    severity: ViolationSeverity::High,
                    location: reference.location.clone(),
                    description: format!(
                        "Unintended cross-project reference from {} to {}",
                        reference.source_project, reference.target_project
                    ),
                    detected_at: Utc::now(),
                    resolved: false,
                });
            }
        }

        let is_valid = violations.is_empty();

        Ok(IsolationValidationResult {
            is_valid,
            violations,
            warnings: Vec::new(),
            validated_at: Utc::now(),
        })
    }

    /// Get all registered projects
    pub fn get_all_projects(&self) -> Result<Vec<ProjectScope>, String> {
        let projects = self.projects.read().map_err(|e| e.to_string())?;
        Ok(projects.values().cloned().collect())
    }

    /// Check if projects are in same product
    pub fn same_product(&self, project1: &str, project2: &str) -> Result<bool, String> {
        let projects = self.projects.read().map_err(|e| e.to_string())?;

        let p1 = projects
            .get(project1)
            .ok_or_else(|| format!("Project {} not found", project1))?;
        let p2 = projects
            .get(project2)
            .ok_or_else(|| format!("Project {} not found", project2))?;

        Ok(p1.same_product(p2))
    }
}

impl Default for ProjectIsolationEnforcer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "isolation_tests.rs"]
mod tests;
