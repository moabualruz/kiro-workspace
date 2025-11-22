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

