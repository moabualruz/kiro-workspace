#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_learning_session_creation() {
        let session = LearningSession {
            id: "test-session".to_string(),
            timestamp: Utc::now(),
            workspace_type: "personal".to_string(),
            patterns_discovered: vec![],
            improvements_proposed: vec![],
            approvals: vec![],
            applied_changes: vec![],
            status: SessionStatus::PendingApproval,
        };

        assert_eq!(session.id, "test-session");
        assert_eq!(session.workspace_type, "personal");
        assert_eq!(session.status, SessionStatus::PendingApproval);
    }

    #[test]
    fn test_session_status_transitions() {
        let mut session = LearningSession {
            id: "test".to_string(),
            timestamp: Utc::now(),
            workspace_type: "personal".to_string(),
            patterns_discovered: vec![],
            improvements_proposed: vec![],
            approvals: vec![],
            applied_changes: vec![],
            status: SessionStatus::PendingApproval,
        };

        assert_eq!(session.status, SessionStatus::PendingApproval);

        session.status = SessionStatus::Approved;
        assert_eq!(session.status, SessionStatus::Approved);

        session.status = SessionStatus::Applied;
        assert_eq!(session.status, SessionStatus::Applied);
    }

}

