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

