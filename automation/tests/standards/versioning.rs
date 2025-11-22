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
    fn test_semantic_version_comparison() {
        let v1 = SemanticVersion::parse("1.2.3").unwrap();
        let v2 = SemanticVersion::parse("1.2.4").unwrap();
        assert!(v1 < v2);
    }

    #[test]
    fn test_semantic_version_compatibility() {
        let version = SemanticVersion::parse("1.2.3").unwrap();
        assert!(version.is_compatible_with(">= 1.0.0").unwrap());
        assert!(!version.is_compatible_with(">= 2.0.0").unwrap());
    }

    #[test]
    fn test_conflict_detection() {
        let conflict = ConflictDetector::detect_conflict(
            "naming",
            "typescript.md",
            "kebab-case",
            "typescript-nestjs.md",
            "snake_case",
        );
        assert!(conflict.is_some());
    }

    #[test]
    fn test_conflict_resolution_precedence() {
        let winner = ConflictResolver::resolve_by_precedence(
            "best-practices/project-structures/typescript-nestjs.md",
            "style-guides/typescript.md",
        );
        assert_eq!(
            winner,
            "best-practices/project-structures/typescript-nestjs.md"
        );
    }
}

