#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_cycle_documentation() {
        let doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        assert_eq!(doc.cycle_id, "cycle-1");
        assert_eq!(doc.initiated_by, "admin");
        assert_eq!(doc.patterns_discovered.len(), 0);
        assert_eq!(doc.improvements_proposed.len(), 0);
    }

    #[test]
    fn test_add_discovered_pattern() {
        let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        let pattern = DiscoveredPatternRecord {
            pattern_id: "pattern-1".to_string(),
            name: "naming-convention".to_string(),
            pattern_type: "naming".to_string(),
            frequency: 0.85,
            projects: vec!["project-1".to_string()],
            example: "camelCase".to_string(),
            confidence: 0.9,
            discovered_at: Utc::now(),
            rationale: "Found in 85% of projects".to_string(),
        };

        EvolutionResultDocumenter::add_discovered_pattern(&mut doc, pattern);
        assert_eq!(doc.patterns_discovered.len(), 1);
        assert_eq!(doc.summary.total_patterns_discovered, 1);
    }

    #[test]
    fn test_finalize_documentation() {
        let mut doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        doc.summary.projects_analyzed = 5;
        doc.summary.total_patterns_discovered = 10;

        EvolutionResultDocumenter::finalize_documentation(&mut doc, "Completed".to_string());

        assert_eq!(doc.summary.status, "Completed");
    }

    #[test]
    fn test_generate_summary_string() {
        let doc = EvolutionResultDocumenter::create_cycle_documentation(
            "cycle-1".to_string(),
            "admin".to_string(),
        );

        let summary = EvolutionResultDocumenter::generate_summary_string(&doc);
        assert!(summary.contains("cycle-1"));
        assert!(summary.contains("admin"));
    }

    #[test]
    fn test_create_rollback_snapshot() {
        let rollback =
            EvolutionResultDocumenter::create_rollback_snapshot("snapshot-1".to_string());

        assert_eq!(rollback.snapshot_id, "snapshot-1");
        assert!(!rollback.rollback_performed);
        assert!(rollback.rollback_performed_at.is_none());
    }

    #[test]
    fn test_mark_rollback_performed() {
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
    }
}

