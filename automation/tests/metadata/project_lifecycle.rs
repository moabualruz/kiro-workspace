#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_state_display() {
        assert_eq!(ProjectState::Creation.to_string(), "Creation");
        assert_eq!(ProjectState::Active.to_string(), "Active");
        assert_eq!(ProjectState::Evolution.to_string(), "Evolution");
        assert_eq!(ProjectState::Archived.to_string(), "Archived");
    }

    #[test]
    fn test_state_allows_operations() {
        assert!(ProjectState::Creation.allows_entity_addition());
        assert!(ProjectState::Active.allows_generation());
        assert!(!ProjectState::Evolution.allows_generation());
        assert!(!ProjectState::Archived.allows_metadata_modification());
    }

    #[test]
    fn test_lifecycle_creation() {
        let lifecycle = ProjectLifecycle::new("test-project");
        assert_eq!(lifecycle.current_state(), ProjectState::Creation);
        assert_eq!(lifecycle.transition_count(), 0);
    }

    #[test]
    fn test_valid_transition_creation_to_active() {
        let mut lifecycle = ProjectLifecycle::new("test-project");
        let result = lifecycle.transition_to(ProjectState::Active, "Metadata complete", "system");
        assert!(result.is_ok());
        assert_eq!(lifecycle.current_state(), ProjectState::Active);
        assert_eq!(lifecycle.transition_count(), 1);
    }

    #[test]
    fn test_invalid_transition_creation_to_archived() {
        let mut lifecycle = ProjectLifecycle::new("test-project");
        let result =
            lifecycle.transition_to(ProjectState::Archived, "Invalid transition", "system");
        assert!(result.is_err());
        assert_eq!(lifecycle.current_state(), ProjectState::Creation);
    }

    #[test]
    fn test_valid_next_states() {
        let lifecycle = ProjectLifecycle::new("test-project");
        let next_states = lifecycle.valid_next_states();
        assert_eq!(next_states, vec![ProjectState::Active]);
    }

    #[test]
    fn test_can_transition_to() {
        let lifecycle = ProjectLifecycle::new("test-project");
        assert!(lifecycle.can_transition_to(ProjectState::Active));
        assert!(!lifecycle.can_transition_to(ProjectState::Archived));
    }

    #[test]
    fn test_full_lifecycle_transition() {
        let mut lifecycle = ProjectLifecycle::new("test-project");

        // Creation -> Active
        assert!(lifecycle
            .transition_to(ProjectState::Active, "Ready", "user")
            .is_ok());
        assert_eq!(lifecycle.current_state(), ProjectState::Active);

        // Active -> Evolution
        assert!(lifecycle
            .transition_to(ProjectState::Evolution, "Learning", "system")
            .is_ok());
        assert_eq!(lifecycle.current_state(), ProjectState::Evolution);

        // Evolution -> Active
        assert!(lifecycle
            .transition_to(ProjectState::Active, "Complete", "system")
            .is_ok());
        assert_eq!(lifecycle.current_state(), ProjectState::Active);

        // Active -> Archived
        assert!(lifecycle
            .transition_to(ProjectState::Archived, "Retired", "admin")
            .is_ok());
        assert_eq!(lifecycle.current_state(), ProjectState::Archived);

        // Verify history
        assert_eq!(lifecycle.transition_count(), 4);
    }

    #[test]
    fn test_state_history() {
        let mut lifecycle = ProjectLifecycle::new("test-project");
        lifecycle
            .transition_to(ProjectState::Active, "Ready", "user")
            .ok();
        lifecycle
            .transition_to(ProjectState::Evolution, "Learning", "system")
            .ok();

        let history = lifecycle.history();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].from_state, ProjectState::Creation);
        assert_eq!(history[0].to_state, ProjectState::Active);
        assert_eq!(history[1].from_state, ProjectState::Active);
        assert_eq!(history[1].to_state, ProjectState::Evolution);
    }

    #[test]
    fn test_transitions_for_state() {
        let mut lifecycle = ProjectLifecycle::new("test-project");
        lifecycle
            .transition_to(ProjectState::Active, "Ready", "user")
            .ok();
        lifecycle
            .transition_to(ProjectState::Evolution, "Learning", "system")
            .ok();
        lifecycle
            .transition_to(ProjectState::Active, "Complete", "system")
            .ok();

        let active_transitions = lifecycle.transitions_for_state(ProjectState::Active);
        assert_eq!(active_transitions.len(), 2);
    }

    #[test]
    fn test_lifecycle_validator_creation_to_active() {
        assert!(LifecycleValidator::validate_creation_to_active(true).is_ok());
        assert!(LifecycleValidator::validate_creation_to_active(false).is_err());
    }

    #[test]
    fn test_lifecycle_validator_active_to_evolution() {
        assert!(LifecycleValidator::validate_active_to_evolution(true).is_ok());
        assert!(LifecycleValidator::validate_active_to_evolution(false).is_err());
    }

    #[test]
    fn test_lifecycle_validator_evolution_to_active() {
        assert!(LifecycleValidator::validate_evolution_to_active(true).is_ok());
        assert!(LifecycleValidator::validate_evolution_to_active(false).is_err());
    }

    #[test]
    fn test_lifecycle_validator_active_to_archived() {
        assert!(LifecycleValidator::validate_active_to_archived(true).is_ok());
        assert!(LifecycleValidator::validate_active_to_archived(false).is_err());
    }
}

