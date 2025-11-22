#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantic_version_parse() {
        let version = SemanticVersion::parse("1.2.3").unwrap();
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
    }

    #[test]
    fn test_semantic_version_display() {
        let version = SemanticVersion::new(1, 2, 3);
        assert_eq!(version.to_string(), "1.2.3");
    }

    #[test]
    fn test_semantic_version_compatibility() {
        let v1 = SemanticVersion::new(1, 2, 3);
        let v2 = SemanticVersion::new(1, 5, 0);
        let v3 = SemanticVersion::new(2, 0, 0);

        assert!(v1.is_compatible_with(&v2));
        assert!(!v1.is_compatible_with(&v3));
    }

    #[test]
    fn test_version_constraint_exact() {
        let constraint = VersionConstraint::Exact(SemanticVersion::new(1, 2, 3));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 3)));
        assert!(!constraint.satisfies(&SemanticVersion::new(1, 2, 4)));
    }

    #[test]
    fn test_version_constraint_minimum() {
        let constraint = VersionConstraint::Minimum(SemanticVersion::new(1, 2, 0));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 0)));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 3)));
        assert!(!constraint.satisfies(&SemanticVersion::new(1, 1, 9)));
    }

    #[test]
    fn test_version_constraint_compatible() {
        let constraint = VersionConstraint::Compatible(SemanticVersion::new(1, 2, 0));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 2, 0)));
        assert!(constraint.satisfies(&SemanticVersion::new(1, 5, 0)));
        assert!(!constraint.satisfies(&SemanticVersion::new(2, 0, 0)));
    }

    #[test]
    fn test_compatibility_matrix() {
        let mut matrix = CompatibilityMatrix::new();
        let entry = CompatibilityEntry {
            source: "template:nestjs".to_string(),
            source_version: SemanticVersion::new(1, 0, 0),
            target: "boilerplate:nestjs".to_string(),
            target_version: SemanticVersion::new(1, 0, 0),
            status: CompatibilityStatus::Compatible,
            notes: None,
        };

        matrix.add_entry(entry);
        assert_eq!(matrix.size(), 1);

        let status = matrix.check_compatibility(
            "template:nestjs",
            &SemanticVersion::new(1, 0, 0),
            "boilerplate:nestjs",
            &SemanticVersion::new(1, 0, 0),
        );
        assert_eq!(status, Some(CompatibilityStatus::Compatible));
    }
}

