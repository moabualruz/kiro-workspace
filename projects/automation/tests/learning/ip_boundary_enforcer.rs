#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cross_project_contamination_detection() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_permission_grants_access() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());
        enforcer.grant_permission("project_b", "project_a");

        let result = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_cross_type_contamination_detection() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "commercial_project",
            ProjectType::Commercial,
            "opensource_project",
            ProjectType::OpenSource,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_proprietary_learning_requires_permission() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Commercial, IPBoundaryRules::default());

        let result = enforcer.check_boundary_violation(
            "proprietary_project",
            ProjectType::Commercial,
            "other_project",
            ProjectType::Personal,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_violation_statistics() {
        let mut enforcer =
            IPBoundaryEnforcer::new(WorkspaceType::Personal, IPBoundaryRules::default());

        let _ = enforcer.check_boundary_violation(
            "project_a",
            ProjectType::Personal,
            "project_b",
            ProjectType::Personal,
        );

        let stats = enforcer.get_violation_statistics();
        assert_eq!(stats.get("total_violations"), Some(&1));
    }
}

