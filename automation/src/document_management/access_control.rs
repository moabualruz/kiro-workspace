//! Access Control for Document Operations

use crate::document_management::{DocumentError, DocumentResult};
use async_trait::async_trait;
use std::collections::HashMap;
use chrono;

/// User role for document operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocumentRole {
    /// Administrator - full access
    Admin,
    /// Project owner - can manage documents
    Owner,
    /// Developer - can view and use documents
    Developer,
    /// Viewer - read-only access
    Viewer,
}

impl DocumentRole {
    /// Check if role can upload documents
    pub fn can_upload(&self) -> bool {
        matches!(self, DocumentRole::Admin | DocumentRole::Owner)
    }

    /// Check if role can access documents
    pub fn can_access(&self) -> bool {
        matches!(
            self,
            DocumentRole::Admin | DocumentRole::Owner | DocumentRole::Developer | DocumentRole::Viewer
        )
    }

    /// Check if role can delete documents
    pub fn can_delete(&self) -> bool {
        matches!(self, DocumentRole::Admin | DocumentRole::Owner)
    }

    /// Check if role can access audit logs
    pub fn can_access_audit_logs(&self) -> bool {
        matches!(self, DocumentRole::Admin | DocumentRole::Owner)
    }

    /// Check if role can modify audit logs
    pub fn can_modify_audit_logs(&self) -> bool {
        matches!(self, DocumentRole::Admin)
    }
}

/// User context for access control
#[derive(Debug, Clone)]
pub struct UserContext {
    /// User identifier
    pub user_id: String,
    /// User role
    pub role: DocumentRole,
    /// Project IDs the user has access to
    pub accessible_projects: Vec<String>,
    /// IP address (optional)
    pub ip_address: Option<String>,
}

impl UserContext {
    /// Create new user context
    pub fn new(user_id: impl Into<String>, role: DocumentRole) -> Self {
        UserContext {
            user_id: user_id.into(),
            role,
            accessible_projects: Vec::new(),
            ip_address: None,
        }
    }

    /// Add accessible project
    pub fn with_project(mut self, project_id: impl Into<String>) -> Self {
        self.accessible_projects.push(project_id.into());
        self
    }

    /// Add multiple accessible projects
    pub fn with_projects(mut self, projects: Vec<String>) -> Self {
        self.accessible_projects.extend(projects);
        self
    }

    /// Set IP address
    pub fn with_ip_address(mut self, ip_address: impl Into<String>) -> Self {
        self.ip_address = Some(ip_address.into());
        self
    }

    /// Check if user has access to project
    pub fn has_project_access(&self, project_id: &str) -> bool {
        self.role == DocumentRole::Admin || self.accessible_projects.contains(&project_id.to_string())
    }
}

/// Access control trait
#[async_trait]
pub trait AccessControl: Send + Sync {
    /// Check if user can upload documents
    async fn check_upload_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Check if user can access documents
    async fn check_access_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Check if user can delete documents
    async fn check_delete_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Check if user can access audit logs
    async fn check_audit_access_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Check if user can modify audit logs
    async fn check_audit_modify_permission(
        &self,
        user: &UserContext,
    ) -> DocumentResult<()>;

    /// Log access attempt to audit logs
    async fn log_audit_access_attempt(
        &self,
        user: &UserContext,
        project_id: &str,
        success: bool,
    ) -> DocumentResult<()>;

    /// Grant project access to user
    async fn grant_project_access(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Revoke project access from user
    async fn revoke_project_access(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> DocumentResult<()>;

    /// Get user role
    async fn get_user_role(&self, user_id: &str) -> DocumentResult<DocumentRole>;

    /// Set user role
    async fn set_user_role(
        &self,
        user_id: &str,
        role: DocumentRole,
    ) -> DocumentResult<()>;
}

/// Access attempt record
#[derive(Debug, Clone)]
pub struct AccessAttempt {
    /// User ID
    pub user_id: String,
    /// Project ID
    pub project_id: String,
    /// Whether access was successful
    pub success: bool,
    /// Timestamp of the attempt
    pub timestamp: String,
    /// IP address (optional)
    pub ip_address: Option<String>,
}

/// Default access control implementation
pub struct DefaultAccessControl {
    /// User roles mapping
    user_roles: std::sync::Arc<tokio::sync::Mutex<HashMap<String, DocumentRole>>>,
    /// Project access mapping
    project_access: std::sync::Arc<tokio::sync::Mutex<HashMap<String, Vec<String>>>>,
    /// Access attempt log
    access_attempts: std::sync::Arc<tokio::sync::Mutex<Vec<AccessAttempt>>>,
}

impl DefaultAccessControl {
    /// Create new access control
    pub fn new() -> Self {
        DefaultAccessControl {
            user_roles: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            project_access: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            access_attempts: std::sync::Arc::new(tokio::sync::Mutex::new(Vec::new())),
        }
    }

    /// Get access attempt log
    pub async fn get_access_attempts(&self) -> Vec<AccessAttempt> {
        self.access_attempts.lock().await.clone()
    }

    /// Get failed access attempts
    pub async fn get_failed_access_attempts(&self) -> Vec<AccessAttempt> {
        self.access_attempts
            .lock()
            .await
            .iter()
            .filter(|attempt| !attempt.success)
            .cloned()
            .collect()
    }

    /// Clear access attempt log
    pub async fn clear_access_attempts(&self) {
        self.access_attempts.lock().await.clear();
    }
}

impl Default for DefaultAccessControl {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AccessControl for DefaultAccessControl {
    async fn check_upload_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()> {
        if !user.role.can_upload() {
            return Err(DocumentError::unauthorized(
                "User does not have permission to upload documents",
            ));
        }

        if !user.has_project_access(project_id) {
            return Err(DocumentError::unauthorized(
                "User does not have access to this project",
            ));
        }

        Ok(())
    }

    async fn check_access_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()> {
        if !user.role.can_access() {
            return Err(DocumentError::unauthorized(
                "User does not have permission to access documents",
            ));
        }

        if !user.has_project_access(project_id) {
            return Err(DocumentError::unauthorized(
                "User does not have access to this project",
            ));
        }

        Ok(())
    }

    async fn check_delete_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()> {
        if !user.role.can_delete() {
            return Err(DocumentError::unauthorized(
                "User does not have permission to delete documents",
            ));
        }

        if !user.has_project_access(project_id) {
            return Err(DocumentError::unauthorized(
                "User does not have access to this project",
            ));
        }

        Ok(())
    }

    async fn check_audit_access_permission(
        &self,
        user: &UserContext,
        project_id: &str,
    ) -> DocumentResult<()> {
        if !user.role.can_access_audit_logs() {
            return Err(DocumentError::unauthorized(
                "User does not have permission to access audit logs",
            ));
        }

        if !user.has_project_access(project_id) {
            return Err(DocumentError::unauthorized(
                "User does not have access to this project",
            ));
        }

        Ok(())
    }

    async fn check_audit_modify_permission(
        &self,
        user: &UserContext,
    ) -> DocumentResult<()> {
        if !user.role.can_modify_audit_logs() {
            return Err(DocumentError::unauthorized(
                "User does not have permission to modify audit logs",
            ));
        }

        Ok(())
    }

    async fn log_audit_access_attempt(
        &self,
        user: &UserContext,
        project_id: &str,
        success: bool,
    ) -> DocumentResult<()> {
        let attempt = AccessAttempt {
            user_id: user.user_id.clone(),
            project_id: project_id.to_string(),
            success,
            timestamp: chrono::Utc::now().to_rfc3339(),
            ip_address: user.ip_address.clone(),
        };

        self.access_attempts.lock().await.push(attempt);
        Ok(())
    }

    async fn grant_project_access(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> DocumentResult<()> {
        let mut access = self.project_access.lock().await;
        access
            .entry(user_id.to_string())
            .or_insert_with(Vec::new)
            .push(project_id.to_string());
        Ok(())
    }

    async fn revoke_project_access(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> DocumentResult<()> {
        let mut access = self.project_access.lock().await;
        if let Some(projects) = access.get_mut(user_id) {
            projects.retain(|p| p != project_id);
        }
        Ok(())
    }

    async fn get_user_role(&self, user_id: &str) -> DocumentResult<DocumentRole> {
        let roles = self.user_roles.lock().await;
        roles
            .get(user_id)
            .copied()
            .ok_or_else(|| DocumentError::not_found(format!("User {} not found", user_id)))
    }

    async fn set_user_role(
        &self,
        user_id: &str,
        role: DocumentRole,
    ) -> DocumentResult<()> {
        let mut roles = self.user_roles.lock().await;
        roles.insert(user_id.to_string(), role);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_role_permissions() {
        assert!(DocumentRole::Admin.can_upload());
        assert!(DocumentRole::Admin.can_access());
        assert!(DocumentRole::Admin.can_delete());
        assert!(DocumentRole::Admin.can_access_audit_logs());
        assert!(DocumentRole::Admin.can_modify_audit_logs());

        assert!(DocumentRole::Owner.can_upload());
        assert!(DocumentRole::Owner.can_access());
        assert!(DocumentRole::Owner.can_delete());
        assert!(DocumentRole::Owner.can_access_audit_logs());
        assert!(!DocumentRole::Owner.can_modify_audit_logs());

        assert!(!DocumentRole::Developer.can_upload());
        assert!(DocumentRole::Developer.can_access());
        assert!(!DocumentRole::Developer.can_delete());
        assert!(!DocumentRole::Developer.can_access_audit_logs());
        assert!(!DocumentRole::Developer.can_modify_audit_logs());

        assert!(!DocumentRole::Viewer.can_upload());
        assert!(DocumentRole::Viewer.can_access());
        assert!(!DocumentRole::Viewer.can_delete());
        assert!(!DocumentRole::Viewer.can_access_audit_logs());
        assert!(!DocumentRole::Viewer.can_modify_audit_logs());
    }

    #[test]
    fn test_user_context_creation() {
        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1")
            .with_project("proj-2");

        assert_eq!(user.user_id, "user-1");
        assert_eq!(user.role, DocumentRole::Owner);
        assert_eq!(user.accessible_projects.len(), 2);
        assert!(user.has_project_access("proj-1"));
        assert!(user.has_project_access("proj-2"));
        assert!(!user.has_project_access("proj-3"));
    }

    #[test]
    fn test_user_context_admin_access() {
        let user = UserContext::new("user-1", DocumentRole::Admin);

        // Admin should have access to all projects
        assert!(user.has_project_access("proj-1"));
        assert!(user.has_project_access("proj-2"));
        assert!(user.has_project_access("any-project"));
    }

    #[tokio::test]
    async fn test_access_control_upload_permission() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Should succeed
        assert!(ac.check_upload_permission(&user, "proj-1").await.is_ok());

        // Should fail - no project access
        assert!(ac.check_upload_permission(&user, "proj-2").await.is_err());

        // Should fail - insufficient role
        let developer = UserContext::new("user-2", DocumentRole::Developer)
            .with_project("proj-1");
        assert!(ac.check_upload_permission(&developer, "proj-1").await.is_err());
    }

    #[tokio::test]
    async fn test_access_control_delete_permission() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Should succeed
        assert!(ac.check_delete_permission(&user, "proj-1").await.is_ok());

        // Should fail - insufficient role
        let viewer = UserContext::new("user-2", DocumentRole::Viewer)
            .with_project("proj-1");
        assert!(ac.check_delete_permission(&viewer, "proj-1").await.is_err());
    }

    #[tokio::test]
    async fn test_access_control_audit_permission() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Should succeed
        assert!(ac.check_audit_access_permission(&user, "proj-1").await.is_ok());

        // Should fail - insufficient role
        let developer = UserContext::new("user-2", DocumentRole::Developer)
            .with_project("proj-1");
        assert!(ac.check_audit_access_permission(&developer, "proj-1").await.is_err());

        // Modify permission should only be for admin
        assert!(ac.check_audit_modify_permission(&user).await.is_err());

        let admin = UserContext::new("user-3", DocumentRole::Admin);
        assert!(ac.check_audit_modify_permission(&admin).await.is_ok());
    }

    #[tokio::test]
    async fn test_grant_revoke_project_access() {
        let ac = DefaultAccessControl::new();

        ac.grant_project_access("user-1", "proj-1").await.unwrap();
        ac.grant_project_access("user-1", "proj-2").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Developer);
        // Note: User context doesn't have projects, but we can check the access control directly

        ac.revoke_project_access("user-1", "proj-1").await.unwrap();

        // Verify revocation by checking the internal state
        let access = ac.project_access.lock().await;
        let projects = access.get("user-1").unwrap();
        assert!(!projects.contains(&"proj-1".to_string()));
        assert!(projects.contains(&"proj-2".to_string()));
    }

    #[tokio::test]
    async fn test_user_role_management() {
        let ac = DefaultAccessControl::new();

        ac.set_user_role("user-1", DocumentRole::Developer).await.unwrap();
        let role = ac.get_user_role("user-1").await.unwrap();
        assert_eq!(role, DocumentRole::Developer);

        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        let role = ac.get_user_role("user-1").await.unwrap();
        assert_eq!(role, DocumentRole::Owner);

        // Non-existent user should fail
        let result = ac.get_user_role("user-999").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_log_audit_access_attempt() {
        let ac = DefaultAccessControl::new();

        let user = UserContext::new("user-1", DocumentRole::Admin)
            .with_ip_address("192.168.1.1");

        // Log successful access
        ac.log_audit_access_attempt(&user, "proj-1", true).await.unwrap();

        // Log failed access
        ac.log_audit_access_attempt(&user, "proj-1", false).await.unwrap();

        let attempts = ac.get_access_attempts().await;
        assert_eq!(attempts.len(), 2);
        assert!(attempts[0].success);
        assert!(!attempts[1].success);
        assert_eq!(attempts[0].user_id, "user-1");
        assert_eq!(attempts[0].project_id, "proj-1");
        assert_eq!(attempts[0].ip_address, Some("192.168.1.1".to_string()));
    }

    #[tokio::test]
    async fn test_get_failed_access_attempts() {
        let ac = DefaultAccessControl::new();

        let user = UserContext::new("user-1", DocumentRole::Developer)
            .with_ip_address("192.168.1.1");

        // Log multiple attempts
        ac.log_audit_access_attempt(&user, "proj-1", true).await.unwrap();
        ac.log_audit_access_attempt(&user, "proj-1", false).await.unwrap();
        ac.log_audit_access_attempt(&user, "proj-2", false).await.unwrap();
        ac.log_audit_access_attempt(&user, "proj-2", true).await.unwrap();

        let failed = ac.get_failed_access_attempts().await;
        assert_eq!(failed.len(), 2);
        assert!(!failed[0].success);
        assert!(!failed[1].success);
    }

    #[tokio::test]
    async fn test_clear_access_attempts() {
        let ac = DefaultAccessControl::new();

        let user = UserContext::new("user-1", DocumentRole::Admin);

        ac.log_audit_access_attempt(&user, "proj-1", true).await.unwrap();
        ac.log_audit_access_attempt(&user, "proj-1", false).await.unwrap();

        let attempts = ac.get_access_attempts().await;
        assert_eq!(attempts.len(), 2);

        ac.clear_access_attempts().await;

        let attempts = ac.get_access_attempts().await;
        assert_eq!(attempts.len(), 0);
    }
}
