#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_creation_input_structure() {
        let input = ProjectCreationInput {
            name: "test-project".to_string(),
            architecture: "microservices".to_string(),
            technology: "rust".to_string(),
            workspace_type: "personal".to_string(),
            compliance: vec![],
        };

        assert_eq!(input.name, "test-project");
        assert_eq!(input.architecture, "microservices");
        assert_eq!(input.technology, "rust");
    }

    #[test]
    fn test_entity_creation_input_structure() {
        let input = EntityCreationInput {
            name: "User".to_string(),
            fields: vec![
                ("id".to_string(), "string".to_string()),
                ("email".to_string(), "string".to_string()),
            ],
            relationships: vec![],
        };

        assert_eq!(input.name, "User");
        assert_eq!(input.fields.len(), 2);
    }

    #[test]
    fn test_approval_decision_approved() {
        let decision = ApprovalDecision::Approved {
            rationale: Some("Looks good".to_string()),
        };

        match decision {
            ApprovalDecision::Approved { rationale } => {
                assert!(rationale.is_some());
            }
            _ => panic!("Expected Approved decision"),
        }
    }

    #[test]
    fn test_approval_decision_rejected() {
        let decision = ApprovalDecision::Rejected {
            reason: "Needs review".to_string(),
        };

        match decision {
            ApprovalDecision::Rejected { reason } => {
                assert_eq!(reason, "Needs review");
            }
            _ => panic!("Expected Rejected decision"),
        }
    }
}

