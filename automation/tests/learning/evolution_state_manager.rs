#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let manager = EvolutionStateManager::new();
        assert_eq!(manager.current_state(), EvolutionState::Operational);
        assert_eq!(manager.current_phase(), None);
        assert!(manager.is_operational());
    }

    #[test]
    fn test_transition_to_evolution() {
        let mut manager = EvolutionStateManager::new();
        let result = manager.transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Starting evolution cycle".to_string(),
        );
        assert!(result.is_ok());
        assert_eq!(manager.current_state(), EvolutionState::Evolution);
        assert!(manager.is_in_evolution());
    }

    #[test]
    fn test_invalid_transition() {
        let mut manager = EvolutionStateManager::new();
        let result = manager.transition_to_state(
            EvolutionState::Locked,
            "admin".to_string(),
            "Invalid transition".to_string(),
        );
        assert!(result.is_err());
        assert_eq!(manager.current_state(), EvolutionState::Operational);
    }

    #[test]
    fn test_evolution_phases() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        // Test phase transitions
        let phases = vec![
            EvolutionPhase::Analysis,
            EvolutionPhase::Proposal,
            EvolutionPhase::Review,
            EvolutionPhase::Approval,
            EvolutionPhase::Application,
            EvolutionPhase::Validation,
            EvolutionPhase::Documentation,
        ];

        for phase in phases {
            let result = manager.transition_to_phase(
                phase,
                "admin".to_string(),
                format!("Transitioning to {:?}", phase),
            );
            assert!(result.is_ok());
            assert_eq!(manager.current_phase(), Some(phase));
        }
    }

    #[test]
    fn test_evolution_session() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        let result = manager.start_evolution_session("session-1".to_string(), "admin".to_string());
        assert!(result.is_ok());
        assert!(manager.current_session().is_some());

        let session = manager.current_session().unwrap();
        assert_eq!(session.session_id, "session-1");
        assert_eq!(session.status, EvolutionSessionStatus::InProgress);

        // Update stats
        manager
            .update_session_stats(Some(5), Some(10), Some(3), None, None)
            .unwrap();

        let session = manager.current_session().unwrap();
        assert_eq!(session.projects_analyzed, 5);
        assert_eq!(session.patterns_discovered, 10);
        assert_eq!(session.improvements_proposed, 3);

        // Complete session
        manager.complete_evolution_session().unwrap();
        let session = manager.current_session().unwrap();
        assert_eq!(session.status, EvolutionSessionStatus::Completed);
        assert!(session.ended_at.is_some());
    }

    #[test]
    fn test_state_transition_history() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();
        manager
            .transition_to_state(
                EvolutionState::Locked,
                "admin".to_string(),
                "Lock workspace".to_string(),
            )
            .unwrap();

        let history = manager.state_transition_history();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].from_state, EvolutionState::Operational);
        assert_eq!(history[0].to_state, EvolutionState::Evolution);
        assert_eq!(history[1].from_state, EvolutionState::Evolution);
        assert_eq!(history[1].to_state, EvolutionState::Locked);
    }

    #[test]
    fn test_next_phase() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        assert_eq!(manager.next_phase(), Some(EvolutionPhase::Analysis));

        manager
            .transition_to_phase(
                EvolutionPhase::Analysis,
                "admin".to_string(),
                "Start analysis".to_string(),
            )
            .unwrap();

        assert_eq!(manager.next_phase(), Some(EvolutionPhase::Proposal));
    }
}

