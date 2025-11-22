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

