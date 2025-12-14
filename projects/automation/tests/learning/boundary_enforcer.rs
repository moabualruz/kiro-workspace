#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_personal_workspace_allows_all_projects() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_commercial_workspace_excludes_proprietary() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::commercial());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_open_source_workspace_excludes_private() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::open_source());

        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Personal));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::Commercial));
        assert!(enforcer.is_project_eligible_for_learning(ProjectType::OpenSource));
        assert!(!enforcer.is_project_eligible_for_learning(ProjectType::Private));
    }

    #[test]
    fn test_data_classification_allowed() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.is_data_classification_allowed(DataClassification::Public));
        assert!(enforcer.is_data_classification_allowed(DataClassification::Internal));
        assert!(enforcer.is_data_classification_allowed(DataClassification::Proprietary));
        assert!(!enforcer.is_data_classification_allowed(DataClassification::Sensitive));
    }

    #[test]
    fn test_anonymize_data() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        let data = "Contact john@example.com or call 555-123-4567";
        let anonymized = enforcer.anonymize_data(data);

        assert!(anonymized.contains("[EMAIL]"));
        assert!(anonymized.contains("[PHONE]"));
        assert!(!anonymized.contains("john@example.com"));
        assert!(!anonymized.contains("555-123-4567"));
    }

    #[test]
    fn test_contains_pii() {
        let enforcer = LearningBoundaryEnforcer::new(LearningBoundaryConfig::personal());

        assert!(enforcer.contains_pii("Contact john@example.com"));
        assert!(enforcer.contains_pii("Call 555-123-4567"));
        assert!(!enforcer.contains_pii("This is normal code"));
    }
}

