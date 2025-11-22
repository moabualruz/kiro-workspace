#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conflict_resolver_creation() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::PrecedenceBased);
        assert_eq!(
            resolver.strategy,
            ConflictResolutionStrategy::PrecedenceBased
        );
    }

    #[test]
    fn test_automatic_merge_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::AutomaticMerge);
        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseGenerated);
    }

    #[test]
    fn test_precedence_based_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::PrecedenceBased)
            .add_precedence_rule("rule1".to_string(), 10)
            .add_precedence_rule("rule2".to_string(), 5);

        let conflict = RegenerationConflict::RuleConflict {
            rule_id: "rule1".to_string(),
            conflicting_rule: "rule2".to_string(),
            description: "test conflict".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseCurrent);
    }

    #[test]
    fn test_manual_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::Manual)
            .add_manual_resolution(
                "metadata:User:email".to_string(),
                ResolutionDecision::UseGenerated,
            );

        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseGenerated);
    }

    #[test]
    fn test_resolve_all() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::AutomaticMerge);
        let conflicts = vec![
            RegenerationConflict::MetadataConflict {
                entity: "User".to_string(),
                field: "email".to_string(),
                current: "string".to_string(),
                new: "email".to_string(),
            },
            RegenerationConflict::MetadataConflict {
                entity: "User".to_string(),
                field: "name".to_string(),
                current: "string".to_string(),
                new: "string".to_string(),
            },
        ];

        let resolutions = resolver.resolve_all(conflicts);
        assert_eq!(resolutions.len(), 2);
    }
}

