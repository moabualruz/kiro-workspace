//! Access Control Manager
//!
//! This module provides the main access control manager that enforces role-based access control
//! and manages approval workflows.

use super::access_control::*;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Access Control Manager
///
/// Manages role-based access control, permission checking, and approval workflows.
pub struct AccessControlManager {
    /// Users in the workspace
    users: Arc<RwLock<HashMap<String, User>>>,
    /// Role permissions
    role_permissions: Arc<RwLock<HashMap<Role, RolePermissions>>>,
    /// Access log
    access_log: Arc<RwLock<Vec<AccessLogEntry>>>,
    /// Approval requests
    approval_requests: Arc<RwLock<HashMap<String, ApprovalRequest>>>,
}

impl AccessControlManager {
    /// Create a new access control manager
    pub fn new() -> Self {
        let mut role_permissions = HashMap::new();

        // Initialize default role permissions
        let mut admin_perms = RolePermissions::new(Role::Administrator);
        admin_perms.add_permission(Permission::CreateProject);
        admin_perms.add_permission(Permission::ReadProject);
        admin_perms.add_permission(Permission::UpdateProject);
        admin_perms.add_permission(Permission::DeleteProject);
        admin_perms.add_permission(Permission::CreateEntity);
        admin_perms.add_permission(Permission::ReadEntity);
        admin_perms.add_permission(Permission::UpdateEntity);
        admin_perms.add_permission(Permission::DeleteEntity);
        admin_perms.add_permission(Permission::GenerateCode);
        admin_perms.add_permission(Permission::ValidateCode);
        admin_perms.add_permission(Permission::ApproveGeneration);
        admin_perms.add_permission(Permission::ApproveArchitecture);
        admin_perms.add_permission(Permission::ApproveCompliance);
        admin_perms.add_permission(Permission::ApproveCodeReview);
        admin_perms.add_permission(Permission::ModifyWorkspaceRules);
        admin_perms.add_permission(Permission::ModifyGovernance);
        admin_perms.add_permission(Permission::ManageUsers);
        admin_perms.add_permission(Permission::ManageRoles);
        admin_perms.add_permission(Permission::ModifyTemplate);
        admin_perms.add_permission(Permission::ModifyBoilerplate);
        admin_perms.add_permission(Permission::ViewAuditTrail);
        admin_perms.add_permission(Permission::ExportAuditTrail);
        admin_perms.add_permission(Permission::TriggerLearning);
        admin_perms.add_permission(Permission::ApproveImprovement);
        role_permissions.insert(Role::Administrator, admin_perms);

        // Architect permissions
        let mut architect_perms = RolePermissions::new(Role::Architect);
        architect_perms.add_permission(Permission::CreateProject);
        architect_perms.add_permission(Permission::ReadProject);
        architect_perms.add_permission(Permission::UpdateProject);
        architect_perms.add_permission(Permission::CreateEntity);
        architect_perms.add_permission(Permission::ReadEntity);
        architect_perms.add_permission(Permission::UpdateEntity);
        architect_perms.add_permission(Permission::GenerateCode);
        architect_perms.add_permission(Permission::ValidateCode);
        architect_perms.add_permission(Permission::ApproveGeneration);
        architect_perms.add_permission(Permission::ApproveArchitecture);
        architect_perms.add_permission(Permission::ModifyTemplate);
        architect_perms.add_permission(Permission::ModifyBoilerplate);
        architect_perms.add_permission(Permission::ViewAuditTrail);
        architect_perms.add_permission(Permission::ApproveImprovement);
        role_permissions.insert(Role::Architect, architect_perms);

        // Developer permissions
        let mut developer_perms = RolePermissions::new(Role::Developer);
        developer_perms.add_permission(Permission::CreateProject);
        developer_perms.add_permission(Permission::ReadProject);
        developer_perms.add_permission(Permission::UpdateProject);
        developer_perms.add_permission(Permission::CreateEntity);
        developer_perms.add_permission(Permission::ReadEntity);
        developer_perms.add_permission(Permission::UpdateEntity);
        developer_perms.add_permission(Permission::GenerateCode);
        developer_perms.add_permission(Permission::ValidateCode);
        developer_perms.add_permission(Permission::ViewAuditTrail);
        role_permissions.insert(Role::Developer, developer_perms);

        // Compliance Officer permissions
        let mut compliance_perms = RolePermissions::new(Role::ComplianceOfficer);
        compliance_perms.add_permission(Permission::ReadProject);
        compliance_perms.add_permission(Permission::ReadEntity);
        compliance_perms.add_permission(Permission::ApproveCompliance);
        compliance_perms.add_permission(Permission::ViewAuditTrail);
        compliance_perms.add_permission(Permission::ExportAuditTrail);
        role_permissions.insert(Role::ComplianceOfficer, compliance_perms);

        // Reviewer permissions
        let mut reviewer_perms = RolePermissions::new(Role::Reviewer);
        reviewer_perms.add_permission(Permission::ReadProject);
        reviewer_perms.add_permission(Permission::ReadEntity);
        reviewer_perms.add_permission(Permission::ApproveCodeReview);
        reviewer_perms.add_permission(Permission::ViewAuditTrail);
        role_permissions.insert(Role::Reviewer, reviewer_perms);

        AccessControlManager {
            users: Arc::new(RwLock::new(HashMap::new())),
            role_permissions: Arc::new(RwLock::new(role_permissions)),
            access_log: Arc::new(RwLock::new(Vec::new())),
            approval_requests: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a user
    pub fn register_user(&self, user: User) -> Result<(), String> {
        let mut users = self.users.write().map_err(|e| e.to_string())?;
        if users.contains_key(&user.id) {
            return Err(format!("User {} already exists", user.id));
        }
        users.insert(user.id.clone(), user);
        Ok(())
    }

    /// Get a user
    pub fn get_user(&self, user_id: &str) -> Result<Option<User>, String> {
        let users = self.users.read().map_err(|e| e.to_string())?;
        Ok(users.get(user_id).cloned())
    }

    /// Assign a role to a user
    pub fn assign_role(&self, user_id: &str, role: Role) -> Result<(), String> {
        let mut users = self.users.write().map_err(|e| e.to_string())?;
        let user = users
            .get_mut(user_id)
            .ok_or_else(|| format!("User {} not found", user_id))?;
        user.add_role(role);
        Ok(())
    }

    /// Remove a role from a user
    pub fn remove_role(&self, user_id: &str, role: &Role) -> Result<(), String> {
        let mut users = self.users.write().map_err(|e| e.to_string())?;
        let user = users
            .get_mut(user_id)
            .ok_or_else(|| format!("User {} not found", user_id))?;
        user.remove_role(role);
        Ok(())
    }

    /// Check if a user has a permission
    pub fn has_permission(&self, user_id: &str, permission: &Permission) -> Result<bool, String> {
        let users = self.users.read().map_err(|e| e.to_string())?;
        let user = users
            .get(user_id)
            .ok_or_else(|| format!("User {} not found", user_id))?;

        let role_permissions = self.role_permissions.read().map_err(|e| e.to_string())?;

        for role in &user.roles {
            if let Some(perms) = role_permissions.get(role) {
                if perms.has_permission(permission) {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Check access for an action
    pub fn check_access(
        &self,
        context: &AccessControlContext,
    ) -> Result<AccessControlResult, String> {
        let users = self.users.read().map_err(|e| e.to_string())?;
        let user = users
            .get(&context.user_id)
            .ok_or_else(|| format!("User {} not found", &context.user_id))?;

        let role_permissions = self.role_permissions.read().map_err(|e| e.to_string())?;

        // Check if user has required permission
        let permission = self.action_to_permission(&context.action);

        for role in &user.roles {
            if let Some(perms) = role_permissions.get(role) {
                if perms.has_permission(&permission) {
                    // Log the access
                    self.log_access(
                        &context.user_id,
                        user.roles.iter().cloned().collect(),
                        &context.action,
                        &context.resource,
                        AccessDecision::Allow,
                        "User has required permission".to_string(),
                    )?;

                    return Ok(AccessControlResult::allow(
                        "User has required permission".to_string(),
                    ));
                }
            }
        }

        // Check if action requires approval
        if self.action_requires_approval(&context.action) {
            let required_approvers = self.get_required_approvers(&context.action);

            // Log the access
            self.log_access(
                &context.user_id,
                user.roles.iter().cloned().collect(),
                &context.action,
                &context.resource,
                AccessDecision::RequireApproval,
                "Approval required for this action".to_string(),
            )?;

            return Ok(AccessControlResult::require_approval(
                "Approval required for this action".to_string(),
                required_approvers,
            ));
        }

        // Access denied
        self.log_access(
            &context.user_id,
            user.roles.iter().cloned().collect(),
            &context.action,
            &context.resource,
            AccessDecision::Deny,
            "User lacks required permission".to_string(),
        )?;

        Ok(AccessControlResult::deny(
            "User lacks required permission".to_string(),
        ))
    }

    /// Create an approval request
    pub fn create_approval_request(
        &self,
        id: String,
        requester_id: String,
        action: String,
        resource: String,
        required_approvers: Vec<Role>,
    ) -> Result<(), String> {
        let timestamp = Utc::now().to_rfc3339();
        let request = ApprovalRequest::new(
            id.clone(),
            requester_id,
            action,
            resource,
            required_approvers,
            timestamp,
        );

        let mut requests = self.approval_requests.write().map_err(|e| e.to_string())?;
        if requests.contains_key(&id) {
            return Err(format!("Approval request {} already exists", id));
        }
        requests.insert(id, request);
        Ok(())
    }

    /// Get an approval request
    pub fn get_approval_request(
        &self,
        request_id: &str,
    ) -> Result<Option<ApprovalRequest>, String> {
        let requests = self.approval_requests.read().map_err(|e| e.to_string())?;
        Ok(requests.get(request_id).cloned())
    }

    /// Approve an approval request
    pub fn approve_request(&self, request_id: &str, approver_role: Role) -> Result<(), String> {
        let mut requests = self.approval_requests.write().map_err(|e| e.to_string())?;
        let request = requests
            .get_mut(request_id)
            .ok_or_else(|| format!("Approval request {} not found", request_id))?;
        request.add_approval(approver_role);
        Ok(())
    }

    /// Reject an approval request
    pub fn reject_request(&self, request_id: &str) -> Result<(), String> {
        let mut requests = self.approval_requests.write().map_err(|e| e.to_string())?;
        let request = requests
            .get_mut(request_id)
            .ok_or_else(|| format!("Approval request {} not found", request_id))?;
        request.reject();
        Ok(())
    }

    /// Get access log
    pub fn get_access_log(&self) -> Result<Vec<AccessLogEntry>, String> {
        let log = self.access_log.read().map_err(|e| e.to_string())?;
        Ok(log.clone())
    }

    /// Get access log for a user
    pub fn get_access_log_for_user(&self, user_id: &str) -> Result<Vec<AccessLogEntry>, String> {
        let log = self.access_log.read().map_err(|e| e.to_string())?;
        Ok(log
            .iter()
            .filter(|entry| entry.user_id == user_id)
            .cloned()
            .collect())
    }

    /// Get access log for an action
    pub fn get_access_log_for_action(&self, action: &str) -> Result<Vec<AccessLogEntry>, String> {
        let log = self.access_log.read().map_err(|e| e.to_string())?;
        Ok(log
            .iter()
            .filter(|entry| entry.action == action)
            .cloned()
            .collect())
    }

    /// Clear access log (for testing)
    pub fn clear_access_log(&self) -> Result<(), String> {
        let mut log = self.access_log.write().map_err(|e| e.to_string())?;
        log.clear();
        Ok(())
    }

    /// Get role permissions
    pub fn get_role_permissions(&self, role: &Role) -> Result<Option<RolePermissions>, String> {
        let perms = self.role_permissions.read().map_err(|e| e.to_string())?;
        Ok(perms.get(role).cloned())
    }

    /// Update role permissions
    pub fn update_role_permissions(&self, role_perms: RolePermissions) -> Result<(), String> {
        let mut perms = self.role_permissions.write().map_err(|e| e.to_string())?;
        perms.insert(role_perms.role.clone(), role_perms);
        Ok(())
    }

    // Helper methods

    /// Convert action to permission
    fn action_to_permission(&self, action: &str) -> Permission {
        match action {
            "create_project" => Permission::CreateProject,
            "read_project" => Permission::ReadProject,
            "update_project" => Permission::UpdateProject,
            "delete_project" => Permission::DeleteProject,
            "create_entity" => Permission::CreateEntity,
            "read_entity" => Permission::ReadEntity,
            "update_entity" => Permission::UpdateEntity,
            "delete_entity" => Permission::DeleteEntity,
            "generate_code" => Permission::GenerateCode,
            "validate_code" => Permission::ValidateCode,
            "approve_generation" => Permission::ApproveGeneration,
            "approve_architecture" => Permission::ApproveArchitecture,
            "approve_compliance" => Permission::ApproveCompliance,
            "approve_code_review" => Permission::ApproveCodeReview,
            "modify_workspace_rules" => Permission::ModifyWorkspaceRules,
            "modify_governance" => Permission::ModifyGovernance,
            "manage_users" => Permission::ManageUsers,
            "manage_roles" => Permission::ManageRoles,
            "modify_template" => Permission::ModifyTemplate,
            "modify_boilerplate" => Permission::ModifyBoilerplate,
            "view_audit_trail" => Permission::ViewAuditTrail,
            "export_audit_trail" => Permission::ExportAuditTrail,
            "trigger_learning" => Permission::TriggerLearning,
            "approve_improvement" => Permission::ApproveImprovement,
            _ => Permission::Custom(action.to_string()),
        }
    }

    /// Check if action requires approval
    fn action_requires_approval(&self, action: &str) -> bool {
        matches!(
            action,
            "modify_workspace_rules"
                | "modify_governance"
                | "manage_users"
                | "manage_roles"
                | "trigger_learning"
        )
    }

    /// Get required approvers for an action
    fn get_required_approvers(&self, action: &str) -> Vec<Role> {
        match action {
            "modify_workspace_rules" => vec![Role::Administrator, Role::Architect],
            "modify_governance" => vec![Role::Administrator],
            "manage_users" => vec![Role::Administrator],
            "manage_roles" => vec![Role::Administrator],
            "trigger_learning" => vec![Role::Architect],
            _ => vec![],
        }
    }

    /// Log access
    fn log_access(
        &self,
        user_id: &str,
        roles: Vec<Role>,
        action: &str,
        resource: &str,
        decision: AccessDecision,
        reason: String,
    ) -> Result<(), String> {
        let timestamp = Utc::now().to_rfc3339();
        let entry = AccessLogEntry::new(
            timestamp,
            user_id.to_string(),
            roles,
            action.to_string(),
            resource.to_string(),
            decision,
            reason,
        );

        let mut log = self.access_log.write().map_err(|e| e.to_string())?;
        log.push(entry);
        Ok(())
    }
}

impl Default for AccessControlManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manager_creation() {
        let manager = AccessControlManager::new();
        assert!(manager.get_access_log().is_ok());
    }

    #[test]
    fn test_register_user() {
        let manager = AccessControlManager::new();
        let user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        assert!(manager.register_user(user).is_ok());
    }

    #[test]
    fn test_assign_role() {
        let manager = AccessControlManager::new();
        let user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        manager.register_user(user).unwrap();
        assert!(manager.assign_role("user1", Role::Developer).is_ok());
    }

    #[test]
    fn test_check_permission() {
        let manager = AccessControlManager::new();
        let mut user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        user.add_role(Role::Developer);
        manager.register_user(user).unwrap();

        assert!(manager
            .has_permission("user1", &Permission::CreateProject)
            .unwrap());
        assert!(!manager
            .has_permission("user1", &Permission::ModifyWorkspaceRules)
            .unwrap());
    }

    #[test]
    fn test_check_access() {
        let manager = AccessControlManager::new();
        let mut user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        user.add_role(Role::Developer);
        manager.register_user(user).unwrap();

        let context = AccessControlContext::new(
            "user1".to_string(),
            vec![Role::Developer],
            "create_project".to_string(),
            "my-project".to_string(),
        );

        let result = manager.check_access(&context).unwrap();
        assert!(result.is_allowed());
    }

    #[test]
    fn test_approval_request() {
        let manager = AccessControlManager::new();

        manager
            .create_approval_request(
                "req1".to_string(),
                "user1".to_string(),
                "modify_workspace_rules".to_string(),
                "workspace".to_string(),
                vec![Role::Administrator, Role::Architect],
            )
            .unwrap();

        let request = manager.get_approval_request("req1").unwrap().unwrap();
        assert_eq!(request.get_status(), ApprovalStatus::Pending);

        manager
            .approve_request("req1", Role::Administrator)
            .unwrap();
        let request = manager.get_approval_request("req1").unwrap().unwrap();
        assert_eq!(request.get_status(), ApprovalStatus::Pending);

        manager.approve_request("req1", Role::Architect).unwrap();
        let request = manager.get_approval_request("req1").unwrap().unwrap();
        assert_eq!(request.get_status(), ApprovalStatus::Approved);
    }

    #[test]
    fn test_access_log() {
        let manager = AccessControlManager::new();
        let mut user = User::new(
            "user1".to_string(),
            "John Doe".to_string(),
            "john@example.com".to_string(),
        );
        user.add_role(Role::Developer);
        manager.register_user(user).unwrap();

        let context = AccessControlContext::new(
            "user1".to_string(),
            vec![Role::Developer],
            "create_project".to_string(),
            "my-project".to_string(),
        );

        manager.check_access(&context).unwrap();

        let log = manager.get_access_log().unwrap();
        assert!(!log.is_empty());
        assert_eq!(log[0].user_id, "user1");
        assert_eq!(log[0].action, "create_project");
    }
}
