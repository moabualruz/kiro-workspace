#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = WorkflowError::InvalidTransition {
            from: "Request".to_string(),
            to: "Generation".to_string(),
            reason: "Missing clarification phase".to_string(),
        };

        let msg = err.to_string();
        assert!(msg.contains("Invalid transition"));
        assert!(msg.contains("Request"));
        assert!(msg.contains("Generation"));
    }

    #[test]
    fn test_approval_required_error() {
        let err = WorkflowError::ApprovalRequired {
            phase: "Refinement".to_string(),
            reason: "Developer approval needed".to_string(),
        };

        let msg = err.to_string();
        assert!(msg.contains("Approval required"));
        assert!(msg.contains("Refinement"));
    }
}

