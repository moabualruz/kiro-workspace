#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_ordering() {
        assert_eq!(WorkflowPhase::Request.next(), Some(WorkflowPhase::Analysis));
        assert_eq!(
            WorkflowPhase::Analysis.next(),
            Some(WorkflowPhase::Clarification)
        );
        assert_eq!(
            WorkflowPhase::Clarification.next(),
            Some(WorkflowPhase::Refinement)
        );
        assert_eq!(
            WorkflowPhase::Refinement.next(),
            Some(WorkflowPhase::Generation)
        );
        assert_eq!(
            WorkflowPhase::Generation.next(),
            Some(WorkflowPhase::Validation)
        );
        assert_eq!(
            WorkflowPhase::Validation.next(),
            Some(WorkflowPhase::BusinessLogic)
        );
        assert_eq!(WorkflowPhase::BusinessLogic.next(), None);
    }

    #[test]
    fn test_phase_previous() {
        assert_eq!(WorkflowPhase::Request.previous(), None);
        assert_eq!(
            WorkflowPhase::Analysis.previous(),
            Some(WorkflowPhase::Request)
        );
        assert_eq!(
            WorkflowPhase::BusinessLogic.previous(),
            Some(WorkflowPhase::Validation)
        );
    }

    #[test]
    fn test_phase_is_final() {
        assert!(!WorkflowPhase::Request.is_final());
        assert!(WorkflowPhase::BusinessLogic.is_final());
    }

    #[test]
    fn test_all_phases() {
        let phases = WorkflowPhase::all_phases();
        assert_eq!(phases.len(), 7);
        assert_eq!(phases[0], WorkflowPhase::Request);
        assert_eq!(phases[6], WorkflowPhase::BusinessLogic);
    }

    #[test]
    fn test_phase_output() {
        let output = PhaseOutput::new(WorkflowPhase::Request)
            .with_message("Test message".to_string())
            .with_approval_required("Developer approval needed".to_string());

        assert!(output.success);
        assert_eq!(output.messages.len(), 1);
        assert!(output.requires_approval);
        assert_eq!(
            output.approval_reason,
            Some("Developer approval needed".to_string())
        );
    }
}

