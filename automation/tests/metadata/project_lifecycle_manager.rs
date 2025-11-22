#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_project() {
        let manager = ProjectLifecycleManager::new();
        assert!(manager.initialize_project("test-project").is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Creation
        );
    }

    #[test]
    fn test_initialize_duplicate_project() {
        let manager = ProjectLifecycleManager::new();
        assert!(manager.initialize_project("test-project").is_ok());
        assert!(manager.initialize_project("test-project").is_err());
    }

    #[test]
    fn test_activate_project() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager
            .activate_project("test-project", true, "user")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Active
        );
    }

    #[test]
    fn test_activate_project_incomplete_metadata() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager
            .activate_project("test-project", false, "user")
            .is_err());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Creation
        );
    }

    #[test]
    fn test_enter_evolution() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        assert!(manager
            .enter_evolution("test-project", true, "system")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Evolution
        );
    }

    #[test]
    fn test_exit_evolution() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        assert!(manager
            .exit_evolution("test-project", true, "system")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Active
        );
    }

    #[test]
    fn test_archive_project() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        assert!(manager
            .archive_project("test-project", true, "admin")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Archived
        );
    }

    #[test]
    fn test_allows_generation() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(!manager.allows_generation("test-project").unwrap());

        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        assert!(manager.allows_generation("test-project").unwrap());

        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();
        assert!(!manager.allows_generation("test-project").unwrap());
    }

    #[test]
    fn test_allows_entity_addition() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager.allows_entity_addition("test-project").unwrap());

        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        assert!(manager.allows_entity_addition("test-project").unwrap());

        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();
        assert!(!manager.allows_entity_addition("test-project").unwrap());
    }

    #[test]
    fn test_validate_operation() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        // In Creation state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_err());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_ok());

        // Activate project
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        // In Active state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_ok());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_ok());

        // Enter evolution
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        // In Evolution state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_err());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_err());
    }

    #[test]
    fn test_get_valid_next_states() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        let next_states = manager.get_valid_next_states("test-project").unwrap();
        assert_eq!(next_states, vec![ProjectState::Active]);

        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        let next_states = manager.get_valid_next_states("test-project").unwrap();
        assert!(next_states.contains(&ProjectState::Evolution));
        assert!(next_states.contains(&ProjectState::Archived));
    }

    #[test]
    fn test_get_state_history() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        let history = manager.get_state_history("test-project").unwrap();
        assert_eq!(history.len(), 2);
    }
}

