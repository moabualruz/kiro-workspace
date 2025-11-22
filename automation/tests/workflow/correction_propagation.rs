#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correction_creation() {
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        assert_eq!(correction.issue, "Missing semicolon");
        assert!(!correction.propagated);
    }

    #[test]
    fn test_correction_with_affected_files() {
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        )
        .add_affected_file("main.rs".to_string())
        .add_affected_file("lib.rs".to_string());

        assert_eq!(correction.affected_files.len(), 2);
    }

    #[test]
    fn test_propagation_target() {
        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        assert!(target.applicable);
        assert_eq!(target.reason, None);

        let target = target.not_applicable("Template is deprecated".to_string());
        assert!(!target.applicable);
        assert_eq!(target.reason, Some("Template is deprecated".to_string()));
    }

    #[test]
    fn test_propagation_result() {
        let mut result = PropagationResult::new("correction-001".to_string());

        let target1 = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let target2 = PropagationTarget::new(
            CorrectionSourceType::Boilerplate,
            "boilerplates/nestjs-service".to_string(),
        )
        .not_applicable("Boilerplate is legacy".to_string());

        result = result.add_updated_target(target1);
        result = result.add_skipped_target(target2);

        assert_eq!(result.total_targets, 2);
        assert_eq!(result.success_count, 1);
        assert_eq!(result.failure_count, 1);
        assert!(!result.is_successful());
    }

    #[test]
    fn test_correction_propagation_manager() {
        let mut manager = CorrectionPropagationManager::new();

        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing semicolon".to_string(),
            "let x = 5;".to_string(),
            "Added missing semicolon".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        assert_eq!(manager.all_corrections().len(), 1);
        assert_eq!(manager.unpropagated_corrections().len(), 1);

        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let result = manager
            .propagate_correction(&correction_id, vec![target])
            .unwrap();

        assert!(result.is_successful());
        assert_eq!(manager.unpropagated_corrections().len(), 0);
    }

    #[test]
    fn test_correction_statistics() {
        let mut manager = CorrectionPropagationManager::new();

        for i in 0..3 {
            let source = CorrectionSource::new(
                CorrectionSourceType::GeneratedCode,
                format!("file{}.rs", i),
                "1.0.0".to_string(),
            );

            let correction = Correction::new(
                format!("Issue {}", i),
                format!("Fix {}", i),
                format!("Rationale {}", i),
                source,
                "developer@example.com".to_string(),
            );

            manager.record_correction(correction);
        }

        let stats = manager.statistics();
        assert_eq!(stats.total_corrections, 3);
        assert_eq!(stats.propagated_corrections, 0);
    }
}

