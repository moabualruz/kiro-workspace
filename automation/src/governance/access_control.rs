//! Access Control and Role-Based Access Control (RBAC)
//!
//! This module provides role-based access control (RBAC) for the workspace automation system.
//! It defines roles, permissions, and access control enforcement mechanisms.

use std::collections::{HashMap, HashSet};
use std::fmt;

/// Represents a role in the workspace
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Role {
    /// Administrator - full workspace control
    Administrator,
    /// Architect - can design and approve architecture
    Architect,
    /// Developer - can create and modify projects
    Developer,
    /// Compliance Officer - can review compliance
    ComplianceOfficer,
    /// Reviewer - can review and approve code
    Reviewer,
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Administrator => write!(f, "Administrator"),
            Role::Architect => write!(f, "Architect"),
            Role::Developer => write!(f, "Developer"),
            Role::ComplianceOfficer => write!(f, "Compliance Officer"),
            Role::Reviewer => write!(f, "Reviewer"),
        }
    }
}

impl Role {
    /// Get all available roles
    pub fn all() -> Vec<Role> {
        vec![
            Role::Administrator,
            Role::Architect,
            Role::Developer,
            Role::ComplianceOfficer,
            Role::Reviewer,
        ]
    }

    /// Get role from string
    pub fn from_str(s: &str) -> Option<Role> {
        match s.to_lowercase().as_str() {
            "administrator" | "admin" => Some(Role::Administrator),
            "architect" => Some(Role::Architect),
            "developer" => Some(Role::Developer),
            "compliance_officer" | "compliance officer" => Some(Role::ComplianceOfficer),
            "reviewer" => Some(Role::Reviewer),
            _ => None,
        }
    }
}

/// Represents a permission that can be granted to a role
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Permission {
    // Project permissions
    CreateProject,
    ReadProject,
    UpdateProject,
    DeleteProject,

    // Entity permissions
    CreateEntity,
    ReadEntity,
    UpdateEntity,
    DeleteEntity,

    // Generation permissions
    GenerateCode,
    ValidateCode,

    // Approval permissions
    ApproveGeneration,
    ApproveArchitecture,
    ApproveCompliance,
    ApproveCodeReview,

    // Workspace permissions
    ModifyWorkspaceRules,
    ModifyGovernance,
    ManageUsers,
    ManageRoles,

    // Template permissions
    ModifyTemplate,
    ModifyBoilerplate,

    // Audit permissions
    ViewAuditTrail,
    ExportAuditTrail,

    // Learning permissions
    TriggerLearning,
    ApproveImprovement,

    // Custom permission
    Custom(String),
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Permission::CreateProject => write!(f, "create_project"),
            Permission::ReadProject => write!(f, "read_project"),
            Permission::UpdateProject => write!(f, "update_project"),
            Permission::DeleteProject => write!(f, "delete_project"),
            Permission::CreateEntity => write!(f, "create_entity"),
            Permission::ReadEntity => write!(f, "read_entity"),
            Permission::UpdateEntity => write!(f, "update_entity"),
            Permission::DeleteEntity => write!(f, "delete_entity"),
            Permission::GenerateCode => write!(f, "generate_code"),
            Permission::ValidateCode => write!(f, "validate_code"),
            Permission::ApproveGeneration => write!(f, "approve_generation"),
            Permission::ApproveArchitecture => write!(f, "approve_architecture"),
            Permission::ApproveCompliance => write!(f, "approve_compliance"),
            Permission::ApproveCodeReview => write!(f, "approve_code_review"),
            Permission::ModifyWorkspaceRules => write!(f, "modify_workspace_rules"),
            Permission::ModifyGovernance => write!(f, "modify_governance"),
            Permission::ManageUsers => write!(f, "manage_users"),
            Permission::ManageRoles => write!(f, "manage_roles"),
            Permission::ModifyTemplate => write!(f, "modify_template"),
            Permission::ModifyBoilerplate => write!(f, "modify_boilerplate"),
            Permission::ViewAuditTrail => write!(f, "view_audit_trail"),
            Permission::ExportAuditTrail => write!(f, "export_audit_trail"),
            Permission::TriggerLearning => write!(f, "trigger_learning"),
            Permission::ApproveImprovement => write!(f, "approve_improvement"),
            Permission::Custom(name) => write!(f, "custom:{}", name),
        }
    }
}

/// Represents a user in the workspace
#[derive(Debug, Clone)]
pub struct User {
    /// User ID
    pub id: String,
    /// User name
    pub name: String,
    /// User email
    pub email: String,
    /// Roles assigned to this user
    pub roles: HashSet<Role>,
}

impl User {
    /// Create a new user
    pub fn new(id: String, name: String, email: String) -> Self {
        User {
            id,
            name,
            email,
            roles: HashSet::new(),
        }
    }

    /// Add a role to the user
    pub fn add_role(&mut self, role: Role) {
        self.roles.insert(role);
    }

    /// Remove a role from the user
    pub fn remove_role(&mut self, role: &Role) {
        self.roles.remove(role);
    }

    /// Check if user has a role
    pub fn has_role(&self, role: &Role) -> bool {
        self.roles.contains(role)
    }

    /// Get all roles for the user
    pub fn get_roles(&self) -> Vec<Role> {
        self.roles.iter().cloned().collect()
    }
}

/// Represents the permission matrix for a role
#[derive(Debug, Clone)]
pub struct RolePermissions {
    /// Role
    pub role: Role,
    /// Permissions granted to this role
    pub permissions: HashSet<Permission>,
}

impl RolePermissions {
    /// Create a new role permissions
    pub fn new(role: Role) -> Self {
        RolePermissions {
            role,
            permissions: HashSet::new(),
        }
    }

    /// Add a permission to the role
    pub fn add_permission(&mut self, permission: Permission) {
        self.permissions.insert(permission);
    }

    /// Remove a permission from the role
    pub fn remove_permission(&mut self, permission: &Permission) {
        self.permissions.remove(permission);
    }

    /// Check if role has a permission
    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.permissions.contains(permission)
    }

    /// Get all permissions for the role
    pub fn get_permissions(&self) -> Vec<Permission> {
        self.permissions.iter().cloned().collect()
    }
}

/// Represents an access control context
#[derive(Debug, Clone)]
pub struct AccessControlContext {
    /// User performing the action
    pub user_id: String,
    /// User roles
    pub roles: Vec<Role>,
    /// Action being performed
    pub action: String,
    /// Resource being accessed
    pub resource: String,
    /// Additional context
    pub context: HashMap<String, String>,
}

impl AccessControlContext {
    /// Create a new access control context
    pub fn new(user_id: String, roles: Vec<Role>, action: String, resource: String) -> Self {
        AccessControlContext {
            user_id,
            roles,
            action,
            resource,
            context: HashMap::new(),
        }
    }

    /// Add context information
    pub fn with_context(mut self, key: String, value: String) -> Self {
        self.context.insert(key, value);
        self
    }
}

/// Represents an access control decision
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessDecision {
    /// Access allowed
    Allow,
    /// Access denied
    Deny,
    /// Access requires approval
    RequireApproval,
}

impl fmt::Display for AccessDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessDecision::Allow => write!(f, "Allow"),
            AccessDecision::Deny => write!(f, "Deny"),
            AccessDecision::RequireApproval => write!(f, "Require Approval"),
        }
    }
}

/// Represents an access control result
#[derive(Debug, Clone)]
pub struct AccessControlResult {
    /// Decision
    pub decision: AccessDecision,
    /// Reason for the decision
    pub reason: String,
    /// Required approvers (if RequireApproval)
    pub required_approvers: Vec<Role>,
}

impl AccessControlResult {
    /// Create an allow result
    pub fn allow(reason: String) -> Self {
        AccessControlResult {
            decision: AccessDecision::Allow,
            reason,
            required_approvers: Vec::new(),
        }
    }

    /// Create a deny result
    pub fn deny(reason: String) -> Self {
        AccessControlResult {
            decision: AccessDecision::Deny,
            reason,
            required_approvers: Vec::new(),
        }
    }

    /// Create a require approval result
    pub fn require_approval(reason: String, required_approvers: Vec<Role>) -> Self {
        AccessControlResult {
            decision: AccessDecision::RequireApproval,
            reason,
            required_approvers,
        }
    }

    /// Check if access is allowed
    pub fn is_allowed(&self) -> bool {
        self.decision == AccessDecision::Allow
    }

    /// Check if access is denied
    pub fn is_denied(&self) -> bool {
        self.decision == AccessDecision::Deny
    }

    /// Check if approval is required
    pub fn requires_approval(&self) -> bool {
        self.decision == AccessDecision::RequireApproval
    }
}

/// Represents an access log entry
#[derive(Debug, Clone)]
pub struct AccessLogEntry {
    /// Timestamp
    pub timestamp: String,
    /// User ID
    pub user_id: String,
    /// User roles
    pub roles: Vec<Role>,
    /// Action
    pub action: String,
    /// Resource
    pub resource: String,
    /// Result (Allow, Deny, RequireApproval)
    pub result: AccessDecision,
    /// Reason
    pub reason: String,
    /// IP address (optional)
    pub ip_address: Option<String>,
}

impl AccessLogEntry {
    /// Create a new access log entry
    pub fn new(
        timestamp: String,
        user_id: String,
        roles: Vec<Role>,
        action: String,
        resource: String,
        result: AccessDecision,
        reason: String,
    ) -> Self {
        AccessLogEntry {
            timestamp,
            user_id,
            roles,
            action,
            resource,
            result,
            reason,
            ip_address: None,
        }
    }

    /// Set IP address
    pub fn with_ip_address(mut self, ip_address: String) -> Self {
        self.ip_address = Some(ip_address);
        self
    }
}

/// Represents an approval request
#[derive(Debug, Clone)]
pub struct ApprovalRequest {
    /// Request ID
    pub id: String,
    /// User requesting approval
    pub requester_id: String,
    /// Action being requested
    pub action: String,
    /// Resource being accessed
    pub resource: String,
    /// Required approvers
    pub required_approvers: Vec<Role>,
    /// Approvals received
    pub approvals: HashMap<Role, bool>,
    /// Status
    pub status: ApprovalStatus,
    /// Timestamp
    pub timestamp: String,
}

impl ApprovalRequest {
    /// Create a new approval request
    pub fn new(
        id: String,
        requester_id: String,
        action: String,
        resource: String,
        required_approvers: Vec<Role>,
        timestamp: String,
    ) -> Self {
        let mut approvals = HashMap::new();
        for role in &required_approvers {
            approvals.insert(role.clone(), false);
        }

        ApprovalRequest {
            id,
            requester_id,
            action,
            resource,
            required_approvers,
            approvals,
            status: ApprovalStatus::Pending,
            timestamp,
        }
    }

    /// Add an approval
    pub fn add_approval(&mut self, role: Role) {
        if let std::collections::hash_map::Entry::Occupied(mut e) = self.approvals.entry(role) {
            e.insert(true);
            self.check_status();
        }
    }

    /// Reject the approval request
    pub fn reject(&mut self) {
        self.status = ApprovalStatus::Rejected;
    }

    /// Check if all approvals are received
    fn check_status(&mut self) {
        let all_approved = self.approvals.values().all(|&approved| approved);
        if all_approved {
            self.status = ApprovalStatus::Approved;
        }
    }

    /// Get approval status
    pub fn get_status(&self) -> ApprovalStatus {
        self.status.clone()
    }

    /// Get pending approvers
    pub fn get_pending_approvers(&self) -> Vec<Role> {
        self.approvals
            .iter()
            .filter(|(_, &approved)| !approved)
            .map(|(role, _)| role.clone())
            .collect()
    }
}

/// Represents the status of an approval request
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalStatus {
    /// Pending approval
    Pending,
    /// Approved
    Approved,
    /// Rejected
    Rejected,
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApprovalStatus::Pending => write!(f, "Pending"),
            ApprovalStatus::Approved => write!(f, "Approved"),
            ApprovalStatus::Rejected => write!(f, "Rejected"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_creation() {
        let role = Role::Administrator;
        assert_eq!(role.to_string(), "Administrator");
    }

    #[test]
    fn test_role_from_str() {
        assert_eq!(Role::from_str("administrator"), Some(Role::Administrator));
        assert_eq!(Role::from_str("admin"), Some(Role::Administrator));
        assert_eq!(Role::from_str("architect"), Some(Role::Architect));
        assert_eq!(Role::from_str("developer"), Some(Role::Developer));
        assert_eq!(
            Role::from_str("compliance_officer"),
            Some(Role::ComplianceOfficer)
        );
        assert_eq!(Role::from_str("reviewer"), Some(Role::Reviewer));
        assert_eq!(Role::from_str("invalid"), None);
    }

    #[test]
    fn test_user_creation() {
        let user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        assert_eq!(user.id, "user1");
        assert_eq!(user.name, "John Doe");
        assert_eq!(user.email, "john@example.com");
        assert!(user.roles.is_empty());
    }

    #[test]
    fn test_user_add_role() {
        let mut user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        user.add_role(Role::Developer);
        assert!(user.has_role(&Role::Developer));
        assert!(!user.has_role(&Role::Administrator));
    }

    #[test]
    fn test_role_permissions() {
        let mut role_perms = RolePermissions::new(Role::Developer);
        role_perms.add_permission(Permission::CreateProject);
        role_perms.add_permission(Permission::ReadProject);

        assert!(role_perms.has_permission(&Permission::CreateProject));
        assert!(role_perms.has_permission(&Permission::ReadProject));
        assert!(!role_perms.has_permission(&Permission::DeleteProject));
    }

    #[test]
    fn test_access_control_result() {
        let allow_result = AccessControlResult::allow("User has permission".to_string());
        assert!(allow_result.is_allowed());
        assert!(!allow_result.is_denied());

        let deny_result = AccessControlResult::deny("User lacks permission".to_string());
        assert!(deny_result.is_denied());
        assert!(!deny_result.is_allowed());

        let approval_result = AccessControlResult::require_approval(
            "Approval required".to_string(),
            vec![Role::Architect],
        );
        assert!(approval_result.requires_approval());
    }

    #[test]
    fn test_approval_request() {
        let mut request = ApprovalRequest::new(
            "req1".to_string(),
            "user1".to_string(),
            "create_project".to_string(),
            "my-project".to_string(),
            vec![Role::Architect, Role::Administrator],
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert_eq!(request.get_status(), ApprovalStatus::Pending);

        request.add_approval(Role::Architect);
        assert_eq!(request.get_status(), ApprovalStatus::Pending);

        request.add_approval(Role::Administrator);
        assert_eq!(request.get_status(), ApprovalStatus::Approved);
    }
}
