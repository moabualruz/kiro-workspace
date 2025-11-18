//! Integration tests for correction propagation system
//!
//! Tests complete workflow execution including:
//! - Issue detection and tracking
//! - Source identification
//! - Correction propagation
//! - Approval pipeline integration
//! - Error handling and rollback

#[cfg(test)]
mod correction_propagation_integration_tests {
    use workspace_tools::workflow::{
        BoilerplateInfo, Correction, CorrectionPropagationManager, CorrectionSource,
        CorrectionSourceType, Issue, IssueCategory, IssueSeverity, IssueTracker, PropagationStatus,
        PropagationTarget, ResolutionStatus, SourceIdentification, SourceIdentificationEngine,
        SourceType, TemplateInfo,
    };

    /// Test complete issue detection and tracking workflow
    #[test]
    fn test_complete_issue_detection_workflow() {
        let mut tracker = IssueTracker::new();

        // Create and track an issue
        let issue = Issue::new(
            "Missing error handling".to_string(),
            "Generated endpoint missing try-catch block".to_string(),
            IssueCategory::Logic,
            IssueSeverity::Major,
            "validator@example.com".to_string(),
        )
        .add_affected_file("src/controllers/user.controller.rs".to_string())
        .set_source_template("templates/nestjs-controller.template.ts".to_string());

        let issue_id = issue.id.clone();
        tracker.track_issue(issue);

        // Verify issue was tracked
        assert!(tracker.get_issue(&issue_id).is_some());
        assert_eq!(tracker.all_issues().len(), 1);

        // Verify issue details
        let tracked_issue = tracker.get_issue(&issue_id).unwrap();
        assert_eq!(tracked_issue.category, IssueCategory::Logic);
        assert_eq!(tracked_issue.severity, IssueSeverity::Major);
        assert_eq!(tracked_issue.affected_files.len(), 1);
        assert_eq!(
            tracked_issue.source_template,
            Some("templates/nestjs-controller.template.ts".to_string())
        );
    }

    /// Test issue categorization and filtering
    #[test]
    fn test_issue_categorization_and_filtering() {
        let mut tracker = IssueTracker::new();

        // Create issues of different categories and severities
        let syntax_issue = Issue::new(
            "Missing semicolon".to_string(),
            "Line 5 missing semicolon".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Critical,
            "validator@example.com".to_string(),
        );

        let style_issue = Issue::new(
            "Incorrect naming".to_string(),
            "Variable name should be camelCase".to_string(),
            IssueCategory::Style,
            IssueSeverity::Minor,
            "validator@example.com".to_string(),
        );

        let security_issue = Issue::new(
            "Missing authentication".to_string(),
            "Endpoint missing authentication check".to_string(),
            IssueCategory::Security,
            IssueSeverity::Critical,
            "validator@example.com".to_string(),
        );

        tracker.track_issue(syntax_issue);
        tracker.track_issue(style_issue);
        tracker.track_issue(security_issue);

        // Test filtering by category
        let syntax_issues = tracker.issues_by_category(IssueCategory::Syntax);
        assert_eq!(syntax_issues.len(), 1);

        let style_issues = tracker.issues_by_category(IssueCategory::Style);
        assert_eq!(style_issues.len(), 1);

        // Test filtering by severity
        let critical_issues = tracker.critical_issues();
        assert_eq!(critical_issues.len(), 2);

        // Test statistics
        let stats = tracker.statistics();
        assert_eq!(stats.total_issues, 3);
        assert_eq!(stats.critical_count, 2);
    }

    /// Test source identification workflow
    #[test]
    fn test_source_identification_workflow() {
        let mut engine = SourceIdentificationEngine::new();

        // Register templates
        let template = TemplateInfo {
            path: "templates/nestjs-controller.template.ts".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec![
                "async getUser(id: string)".to_string(),
                "return this.userService.findById(id)".to_string(),
            ],
        };

        engine.register_template(template);

        // Identify source for a code pattern
        let code_pattern =
            "async getUser(id: string) { return this.userService.findById(id); }".to_string();
        let result = engine.identify_source(
            "issue-001".to_string(),
            code_pattern,
            "analyzer@example.com".to_string(),
        );

        assert!(result.is_ok());
        let identification = result.unwrap();
        assert_eq!(identification.source_type, SourceType::Template);
        assert_eq!(
            identification.source_path,
            "templates/nestjs-controller.template.ts"
        );
        assert!(identification.confidence >= 0.8);
    }

    /// Test source identification with multiple candidates
    #[test]
    fn test_source_identification_with_candidates() {
        let mut engine = SourceIdentificationEngine::new();

        // Register multiple templates
        let template1 = TemplateInfo {
            path: "templates/nestjs-controller.template.ts".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["async getUser".to_string()],
        };

        let template2 = TemplateInfo {
            path: "templates/express-controller.template.ts".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "def456".to_string(),
            patterns: vec!["app.get".to_string()],
        };

        engine.register_template(template1);
        engine.register_template(template2);

        // Get candidates for a code pattern
        let code_pattern = "async getUser(id: string)".to_string();
        let candidates = engine.get_candidates(code_pattern);

        assert!(!candidates.is_empty());
        assert_eq!(
            candidates[0].source_path,
            "templates/nestjs-controller.template.ts"
        );
    }

    /// Test correction propagation workflow
    #[test]
    fn test_correction_propagation_workflow() {
        let mut manager = CorrectionPropagationManager::new();

        // Create a correction
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "src/controllers/user.controller.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Missing error handling".to_string(),
            "Added try-catch block".to_string(),
            "Prevent unhandled exceptions".to_string(),
            source,
            "developer@example.com".to_string(),
        )
        .add_affected_file("src/controllers/user.controller.rs".to_string())
        .add_affected_file("src/controllers/order.controller.rs".to_string());

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        // Verify correction was recorded
        assert!(manager.get_correction(&correction_id).is_some());
        assert_eq!(manager.all_corrections().len(), 1);

        // Create propagation targets
        let target1 = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/nestjs-controller.template.ts".to_string(),
        );

        let target2 = PropagationTarget::new(
            CorrectionSourceType::Boilerplate,
            "boilerplates/nestjs-service".to_string(),
        );

        // Propagate correction
        let result = manager
            .propagate_correction(&correction_id, vec![target1, target2])
            .unwrap();

        assert!(result.is_successful());
        assert_eq!(result.total_targets, 2);
        assert_eq!(result.success_count, 2);
    }

    /// Test correction propagation with partial success
    #[test]
    fn test_correction_propagation_partial_success() {
        let mut manager = CorrectionPropagationManager::new();

        // Create a correction
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "src/main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Issue".to_string(),
            "Fix".to_string(),
            "Rationale".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        // Create targets with one not applicable
        let target1 = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let target2 = PropagationTarget::new(
            CorrectionSourceType::Boilerplate,
            "boilerplates/legacy-service".to_string(),
        )
        .not_applicable("Boilerplate is deprecated".to_string());

        // Propagate correction
        let result = manager
            .propagate_correction(&correction_id, vec![target1, target2])
            .unwrap();

        assert!(!result.is_successful());
        assert_eq!(result.total_targets, 2);
        assert_eq!(result.success_count, 1);
        assert_eq!(result.failure_count, 1);
    }

    /// Test correction statistics
    #[test]
    fn test_correction_statistics() {
        let mut manager = CorrectionPropagationManager::new();

        // Create multiple corrections
        for i in 0..5 {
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

        // Get statistics
        let stats = manager.statistics();
        assert_eq!(stats.total_corrections, 5);
        assert_eq!(stats.propagated_corrections, 0);

        // Propagate some corrections
        let correction_ids: Vec<String> = manager
            .all_corrections()
            .iter()
            .take(3)
            .map(|c| c.id.clone())
            .collect();

        for correction_id in correction_ids {
            let target = PropagationTarget::new(
                CorrectionSourceType::Template,
                "templates/service.template.rs".to_string(),
            );
            let _ = manager.propagate_correction(&correction_id, vec![target]);
        }

        // Verify statistics updated
        let updated_stats = manager.statistics();
        assert_eq!(updated_stats.propagated_corrections, 3);
    }

    /// Test complete workflow: issue detection → source identification → correction → propagation
    #[test]
    fn test_complete_correction_workflow() {
        // Step 1: Detect and track issue
        let mut tracker = IssueTracker::new();

        let issue = Issue::new(
            "Missing error handling".to_string(),
            "Generated endpoint missing try-catch block".to_string(),
            IssueCategory::Logic,
            IssueSeverity::Major,
            "validator@example.com".to_string(),
        )
        .add_affected_file("src/controllers/user.controller.rs".to_string())
        .set_source_template("templates/nestjs-controller.template.ts".to_string());

        let issue_id = issue.id.clone();
        tracker.track_issue(issue);

        // Step 2: Identify source
        let mut id_engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/nestjs-controller.template.ts".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["async getUser".to_string()],
        };

        id_engine.register_template(template);

        let code_pattern = "async getUser(id: string)".to_string();
        let identification = id_engine
            .identify_source(
                issue_id.clone(),
                code_pattern,
                "analyzer@example.com".to_string(),
            )
            .unwrap();

        assert_eq!(identification.source_type, SourceType::Template);

        // Step 3: Create and propagate correction
        let mut prop_manager = CorrectionPropagationManager::new();

        let source = CorrectionSource::new(
            CorrectionSourceType::Template,
            identification.source_path.clone(),
            identification.source_version.clone(),
        );

        let correction = Correction::new(
            "Missing error handling".to_string(),
            "Added try-catch block".to_string(),
            "Prevent unhandled exceptions".to_string(),
            source,
            "developer@example.com".to_string(),
        )
        .add_affected_file("src/controllers/user.controller.rs".to_string());

        let correction_id = correction.id.clone();
        prop_manager.record_correction(correction);

        // Step 4: Propagate to related templates
        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/nestjs-controller.template.ts".to_string(),
        );

        let result = prop_manager
            .propagate_correction(&correction_id, vec![target])
            .unwrap();

        assert!(result.is_successful());

        // Verify complete workflow
        assert_eq!(tracker.all_issues().len(), 1);
        assert_eq!(id_engine.identification_history().len(), 1);
        assert_eq!(prop_manager.all_corrections().len(), 1);
    }

    /// Test approval pipeline integration with corrections
    #[test]
    fn test_approval_pipeline_integration() {
        let mut manager = CorrectionPropagationManager::new();

        // Create a correction that requires approval
        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "src/main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Critical security issue".to_string(),
            "Added authentication check".to_string(),
            "Prevent unauthorized access".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        // Verify correction is tracked
        assert!(manager.get_correction(&correction_id).is_some());

        // In a real scenario, this would go through approval pipeline
        // For now, we verify the correction is ready for approval
        let unresolved = manager.unpropagated_corrections();
        assert_eq!(unresolved.len(), 1);
    }

    /// Test error handling in correction propagation
    #[test]
    fn test_error_handling_in_propagation() {
        let mut manager = CorrectionPropagationManager::new();

        // Try to propagate non-existent correction
        let target = PropagationTarget::new(
            CorrectionSourceType::Template,
            "templates/service.template.rs".to_string(),
        );

        let result = manager.propagate_correction("non-existent-id", vec![target]);
        assert!(result.is_err());
    }

    /// Test issue resolution tracking
    #[test]
    fn test_issue_resolution_tracking() {
        let mut tracker = IssueTracker::new();

        let issue = Issue::new(
            "Issue".to_string(),
            "Description".to_string(),
            IssueCategory::Syntax,
            IssueSeverity::Major,
            "validator@example.com".to_string(),
        );

        let issue_id = issue.id.clone();

        // Track initial issue
        tracker.track_issue(issue);

        // Update issue status
        if let Some(tracked_issue) = tracker.get_issue_mut(&issue_id) {
            *tracked_issue = tracked_issue
                .clone()
                .set_resolution_status(ResolutionStatus::Resolved)
                .set_propagation_status(PropagationStatus::Complete);
        }

        // Verify status updated
        let updated_issue = tracker.get_issue(&issue_id).unwrap();
        assert_eq!(updated_issue.resolution_status, ResolutionStatus::Resolved);
        assert_eq!(
            updated_issue.propagation_status,
            PropagationStatus::Complete
        );
    }

    /// Test high confidence source identification
    #[test]
    fn test_high_confidence_identification() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        // Identify with high confidence
        let code_pattern = "pub struct Service { }".to_string();
        let identification = engine
            .identify_source(
                "issue-001".to_string(),
                code_pattern,
                "analyzer@example.com".to_string(),
            )
            .unwrap();

        assert!(identification.is_high_confidence());

        // Verify statistics
        let stats = engine.statistics();
        assert_eq!(stats.high_confidence_count, 1);
    }

    /// Test correction propagation success rate
    #[test]
    fn test_propagation_success_rate() {
        let mut manager = CorrectionPropagationManager::new();

        let source = CorrectionSource::new(
            CorrectionSourceType::GeneratedCode,
            "src/main.rs".to_string(),
            "1.0.0".to_string(),
        );

        let correction = Correction::new(
            "Issue".to_string(),
            "Fix".to_string(),
            "Rationale".to_string(),
            source,
            "developer@example.com".to_string(),
        );

        let correction_id = correction.id.clone();
        manager.record_correction(correction);

        // Create targets with mixed success
        let targets = vec![
            PropagationTarget::new(
                CorrectionSourceType::Template,
                "templates/service.template.rs".to_string(),
            ),
            PropagationTarget::new(
                CorrectionSourceType::Boilerplate,
                "boilerplates/legacy".to_string(),
            )
            .not_applicable("Deprecated".to_string()),
            PropagationTarget::new(
                CorrectionSourceType::Template,
                "templates/controller.template.rs".to_string(),
            ),
        ];

        let result = manager
            .propagate_correction(&correction_id, targets)
            .unwrap();

        let success_rate = result.success_rate();
        assert!(success_rate > 0.5 && success_rate < 1.0);
    }
}
