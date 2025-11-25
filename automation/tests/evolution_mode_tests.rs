use workspace_tools::learning::evolution_result_documenter::{
    AppliedChangeRecord, ApprovalRecord, DiscoveredPatternRecord, EvolutionResultDocumenter,
    ProposedImprovementRecord,
};
use workspace_tools::learning::evolution_state_manager::{
    EvolutionPhase, EvolutionSessionStatus, EvolutionState, EvolutionStateManager,
};

#[test]
fn test_evolution_state_manager_initial_state() {
    let manager = EvolutionStateManager::new();
    assert_eq!(manager.current_state(), EvolutionState::Operational);
    assert_eq!(manager.current_phase(), None);
    assert!(manager.is_operational());
    assert!(!manager.is_in_evolution());
    assert!(!manager.is_locked());
}

#[test]
fn test_evolution_state_transitions() {
    let mut manager = EvolutionStateManager::new();

    // Transition to Evolution
    let result = manager.transition_to_state(
        EvolutionState::Evolution,
        "admin".to_string(),
        "Starting evolution cycle".to_string(),
    );
    assert!(result.is_ok());
    assert_eq!(manager.current_state(), EvolutionState::Evolution);
    assert!(manager.is_in_evolution());

    // Transition to Locked
    let result = manager.transition_to_state(
        EvolutionState::Locked,
        "admin".to_string(),
        "Locking workspace".to_string(),
    );
    assert!(result.is_ok());
    assert_eq!(manager.current_state(), EvolutionState::Locked);
    assert!(manager.is_locked());

    // Transition back to Operational
    let result = manager.transition_to_state(
        EvolutionState::Operational,
        "admin".to_string(),
        "Resuming operations".to_string(),
    );
    assert!(result.is_ok());
    assert_eq!(manager.current_state(), EvolutionState::Operational);
    assert!(manager.is_operational());
}

#[test]
fn test_evolution_invalid_state_transition() {
    let mut manager = EvolutionStateManager::new();

    // Try invalid transition from Operational to Locked
    let result = manager.transition_to_state(
        EvolutionState::Locked,
        "admin".to_string(),
        "Invalid transition".to_string(),
    );
    assert!(result.is_err());
    assert_eq!(manager.current_state(), EvolutionState::Operational);
}

#[test]
fn test_evolution_phase_transitions() {
    let mut manager = EvolutionStateManager::new();

    // Enter Evolution state
    manager
        .transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Start evolution".to_string(),
        )
        .unwrap();

    // Test all phase transitions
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
fn test_evolution_phase_outside_evolution_state() {
    let mut manager = EvolutionStateManager::new();

    // Try to transition to phase while in Operational state
    let result = manager.transition_to_phase(
        EvolutionPhase::Analysis,
        "admin".to_string(),
        "Invalid phase transition".to_string(),
    );
    assert!(result.is_err());
}

#[test]
fn test_evolution_session_lifecycle() {
    let mut manager = EvolutionStateManager::new();

    // Enter Evolution state
    manager
        .transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Start evolution".to_string(),
        )
        .unwrap();

    // Start session
    let result = manager.start_evolution_session("session-1".to_string(), "admin".to_string());
    assert!(result.is_ok());

    let session = manager.current_session().unwrap();
    assert_eq!(session.session_id, "session-1");
    assert_eq!(session.initiated_by, "admin");
    assert_eq!(session.status, EvolutionSessionStatus::InProgress);

    // Update stats
    manager
        .update_session_stats(Some(5), Some(10), Some(3), Some(2), Some(1))
        .unwrap();

    let session = manager.current_session().unwrap();
    assert_eq!(session.projects_analyzed, 5);
    assert_eq!(session.patterns_discovered, 10);
    assert_eq!(session.improvements_proposed, 3);
    assert_eq!(session.improvements_approved, 2);
    assert_eq!(session.improvements_applied, 1);

    // Complete session
    manager.complete_evolution_session().unwrap();
    let session = manager.current_session().unwrap();
    assert_eq!(session.status, EvolutionSessionStatus::Completed);
    assert!(session.ended_at.is_some());
}

#[test]
fn test_evolution_session_failure() {
    let mut manager = EvolutionStateManager::new();

    manager
        .transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Start evolution".to_string(),
        )
        .unwrap();

    manager
        .start_evolution_session("session-1".to_string(), "admin".to_string())
        .unwrap();

    // Fail the session
    manager
        .fail_evolution_session("Analysis failed".to_string())
        .unwrap();

    let session = manager.current_session().unwrap();
    assert_eq!(session.status, EvolutionSessionStatus::Failed);
    assert_eq!(session.error, Some("Analysis failed".to_string()));
}

#[test]
fn test_evolution_state_transition_history() {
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

    manager
        .transition_to_state(
            EvolutionState::Operational,
            "admin".to_string(),
            "Resume operations".to_string(),
        )
        .unwrap();

    let history = manager.state_transition_history();
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].from_state, EvolutionState::Operational);
    assert_eq!(history[0].to_state, EvolutionState::Evolution);
    assert_eq!(history[1].from_state, EvolutionState::Evolution);
    assert_eq!(history[1].to_state, EvolutionState::Locked);
    assert_eq!(history[2].from_state, EvolutionState::Locked);
    assert_eq!(history[2].to_state, EvolutionState::Operational);
}

#[test]
fn test_evolution_phase_transition_history() {
    let mut manager = EvolutionStateManager::new();

    manager
        .transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Start evolution".to_string(),
        )
        .unwrap();

    manager
        .transition_to_phase(
            EvolutionPhase::Analysis,
            "admin".to_string(),
            "Start analysis".to_string(),
        )
        .unwrap();

    manager
        .transition_to_phase(
            EvolutionPhase::Proposal,
            "admin".to_string(),
            "Start proposal".to_string(),
        )
        .unwrap();

    let history = manager.phase_transition_history();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].from_phase, None);
    assert_eq!(history[0].to_phase, EvolutionPhase::Analysis);
    assert_eq!(history[1].from_phase, Some(EvolutionPhase::Analysis));
    assert_eq!(history[1].to_phase, EvolutionPhase::Proposal);
}

#[test]
fn test_evolution_next_phase() {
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

    manager
        .transition_to_phase(
            EvolutionPhase::Proposal,
            "admin".to_string(),
            "Start proposal".to_string(),
        )
        .unwrap();

    assert_eq!(manager.next_phase(), Some(EvolutionPhase::Review));
}

#[test]
fn test_evolution_result_documenter_create_cycle() {
    let doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    assert_eq!(doc.cycle_id, "cycle-1");
    assert_eq!(doc.initiated_by, "admin");
    assert_eq!(doc.patterns_discovered.len(), 0);
    assert_eq!(doc.improvements_proposed.len(), 0);
    assert_eq!(doc.approvals.len(), 0);
    assert_eq!(doc.applied_changes.len(), 0);
}

#[test]
fn test_evolution_result_documenter_add_pattern() {
    let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    let pattern = DiscoveredPatternRecord {
        pattern_id: "pattern-1".to_string(),
        name: "naming-convention".to_string(),
        pattern_type: "naming".to_string(),
        frequency: 0.85,
        projects: vec!["project-1".to_string(), "project-2".to_string()],
        example: "camelCase".to_string(),
        confidence: 0.9,
        discovered_at: chrono::Utc::now(),
        rationale: "Found in 85% of projects".to_string(),
    };

    EvolutionResultDocumenter::add_discovered_pattern(&mut doc, pattern);
    assert_eq!(doc.patterns_discovered.len(), 1);
    assert_eq!(doc.summary.total_patterns_discovered, 1);
}

#[test]
fn test_evolution_result_documenter_add_improvement() {
    let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    let improvement = ProposedImprovementRecord {
        improvement_id: "improvement-1".to_string(),
        pattern_id: "pattern-1".to_string(),
        improvement_type: "template".to_string(),
        target: "naming-template".to_string(),
        change_description: "Add camelCase naming convention".to_string(),
        estimated_impact: 0.85,
        risk_level: "low".to_string(),
        proposed_at: chrono::Utc::now(),
        rationale: "Standardize naming across projects".to_string(),
        affected_projects: vec!["project-1".to_string(), "project-2".to_string()],
    };

    EvolutionResultDocumenter::add_proposed_improvement(&mut doc, improvement);
    assert_eq!(doc.improvements_proposed.len(), 1);
    assert_eq!(doc.summary.total_improvements_proposed, 1);
}

#[test]
fn test_evolution_result_documenter_add_approval() {
    let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    let approval = ApprovalRecord {
        approval_id: "approval-1".to_string(),
        improvement_id: "improvement-1".to_string(),
        approver_role: "architect".to_string(),
        approver_name: "alice".to_string(),
        decision: "Approved".to_string(),
        decided_at: chrono::Utc::now(),
        rationale: "Aligns with project standards".to_string(),
        comments: Some("Good improvement".to_string()),
    };

    EvolutionResultDocumenter::add_approval(&mut doc, approval);
    assert_eq!(doc.approvals.len(), 1);
    assert_eq!(doc.summary.total_approvals, 1);
}

#[test]
fn test_evolution_result_documenter_add_applied_change() {
    let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    let change = AppliedChangeRecord {
        change_id: "change-1".to_string(),
        improvement_id: "improvement-1".to_string(),
        change_type: "template".to_string(),
        target: "naming-template".to_string(),
        change_description: "Updated naming convention".to_string(),
        applied_at: chrono::Utc::now(),
        validation_result: "passed".to_string(),
        success: true,
        error: None,
        rollback_snapshot_id: Some("snapshot-1".to_string()),
    };

    EvolutionResultDocumenter::add_applied_change(&mut doc, change);
    assert_eq!(doc.applied_changes.len(), 1);
    assert_eq!(doc.summary.total_changes_applied, 1);
}

#[test]
fn test_evolution_result_documenter_finalize() {
    let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    doc.summary.projects_analyzed = 5;
    doc.summary.total_patterns_discovered = 10;

    EvolutionResultDocumenter::finalize_documentation(&mut doc, "Completed".to_string());

    assert_eq!(doc.summary.status, "Completed");
    assert!(doc.summary.duration_seconds > 0 || doc.summary.duration_seconds == 0);
}

#[test]
fn test_evolution_result_documenter_generate_summary() {
    let doc = EvolutionResultDocumenter::create_cycle_documentation(
        "cycle-1".to_string(),
        "admin".to_string(),
    );

    let summary = EvolutionResultDocumenter::generate_summary_string(&doc);
    assert!(summary.contains("cycle-1"));
    assert!(summary.contains("admin"));
    assert!(summary.contains("Evolution Cycle"));
}

#[test]
fn test_evolution_result_documenter_rollback_snapshot() {
    let rollback = EvolutionResultDocumenter::create_rollback_snapshot("snapshot-1".to_string());

    assert_eq!(rollback.snapshot_id, "snapshot-1");
    assert!(!rollback.rollback_performed);
    assert!(rollback.rollback_performed_at.is_none());
    assert!(rollback.rolled_back_by.is_none());
}

#[test]
fn test_evolution_result_documenter_mark_rollback() {
    let mut rollback =
        EvolutionResultDocumenter::create_rollback_snapshot("snapshot-1".to_string());

    EvolutionResultDocumenter::mark_rollback_performed(
        &mut rollback,
        "admin".to_string(),
        "Issues detected".to_string(),
    );

    assert!(rollback.rollback_performed);
    assert_eq!(rollback.rolled_back_by, Some("admin".to_string()));
    assert_eq!(
        rollback.rollback_reason,
        Some("Issues detected".to_string())
    );
    assert!(rollback.rollback_performed_at.is_some());
}

#[test]
fn test_evolution_complete_workflow() {
    let mut manager = EvolutionStateManager::new();

    // Start evolution
    manager
        .transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Start evolution cycle".to_string(),
        )
        .unwrap();

    // Start session
    manager
        .start_evolution_session("session-1".to_string(), "admin".to_string())
        .unwrap();

    // Go through phases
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
        manager
            .transition_to_phase(
                phase,
                "admin".to_string(),
                format!("Transitioning to {:?}", phase),
            )
            .unwrap();
    }

    // Update stats
    manager
        .update_session_stats(Some(5), Some(10), Some(3), Some(2), Some(1))
        .unwrap();

    // Complete session
    manager.complete_evolution_session().unwrap();

    // Lock workspace
    manager
        .transition_to_state(
            EvolutionState::Locked,
            "admin".to_string(),
            "Lock workspace".to_string(),
        )
        .unwrap();

    // Resume operations
    manager
        .transition_to_state(
            EvolutionState::Operational,
            "admin".to_string(),
            "Resume operations".to_string(),
        )
        .unwrap();

    // Verify final state
    assert!(manager.is_operational());
    assert_eq!(manager.current_phase(), None);
    assert_eq!(manager.state_transition_history().len(), 3);
    assert_eq!(manager.phase_transition_history().len(), 7);
}
