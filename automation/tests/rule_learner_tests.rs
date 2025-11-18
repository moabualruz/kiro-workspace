use workspace_tools::learning::prelude::*;

#[test]
fn test_rule_improvement_proposal_creation() {
    let impact = RuleImpactAssessment::new(
        0.5,
        RuleRiskLevel::Medium,
        0.8,
        0.3,
        5,
        10,
        true,
        true,
        0.4,
        14,
    );

    let proposal = RuleImprovementProposal::new(
        "test-proposal-1",
        RuleImprovementType::NamingConvention,
        "naming-rule",
        "Enforce camelCase for entity names",
        "80% of projects use camelCase",
        0.85,
        impact,
        EnforcementLevel::Warning,
        vec!["project-1".to_string(), "project-2".to_string()],
        vec!["naming-pattern-1".to_string()],
        "# Naming Convention Rule\n\nEnforce camelCase",
        "Revert to previous version",
    );

    assert_eq!(proposal.id, "test-proposal-1");
    assert_eq!(
        proposal.improvement_type,
        RuleImprovementType::NamingConvention
    );
    assert_eq!(proposal.confidence, 0.85);
    assert_eq!(proposal.status, RuleProposalStatus::Proposed);
    assert!(proposal.is_ready_for_approval());
}

#[test]
fn test_rule_impact_assessment_scoring() {
    let impact = RuleImpactAssessment::new(
        0.8,
        RuleRiskLevel::High,
        0.9,
        0.2,
        8,
        15,
        true,
        true,
        0.6,
        21,
    );

    let score = impact.overall_score();
    assert!(score > 0.0);
    assert!(score <= 1.0);
    assert!(!impact.is_low_risk());
    assert!(!impact.is_safe_to_apply());
}

#[test]
fn test_rule_validation_result() {
    let mut result = RuleValidationResult::new(true);
    assert!(result.is_valid);
    assert!(!result.has_issues());

    result.add_error("Test error");
    assert!(!result.is_valid);
    assert!(result.has_issues());

    result.add_warning("Test warning");
    assert_eq!(result.warnings.len(), 1);

    result.add_suggestion("Test suggestion");
    assert_eq!(result.suggestions.len(), 1);
}

#[test]
fn test_rule_proposal_status_transitions() {
    let impact = RuleImpactAssessment::new(
        0.5,
        RuleRiskLevel::Low,
        0.8,
        0.3,
        5,
        10,
        false,
        true,
        0.2,
        7,
    );

    let mut proposal = RuleImprovementProposal::new(
        "test-proposal-2",
        RuleImprovementType::FolderStructure,
        "folder-rule",
        "Enforce consistent folder structure",
        "All projects use same structure",
        0.9,
        impact,
        EnforcementLevel::Error,
        vec!["project-1".to_string()],
        vec!["arch-pattern-1".to_string()],
        "# Folder Structure Rule",
        "Revert changes",
    );

    assert_eq!(proposal.status, RuleProposalStatus::Proposed);

    proposal.approve();
    assert_eq!(proposal.status, RuleProposalStatus::Approved);

    proposal.mark_enforced();
    assert_eq!(proposal.status, RuleProposalStatus::Enforced);

    proposal.mark_deprecated();
    assert_eq!(proposal.status, RuleProposalStatus::Deprecated);
}

#[test]
fn test_rule_improvement_detector() {
    let patterns = vec![
        Pattern::new(
            PatternType::Naming,
            "camelCase-naming",
            "camelCase naming convention",
            0.85,
            vec!["project-1".to_string(), "project-2".to_string()],
            "userId, userName",
        ),
        Pattern::new(
            PatternType::Architectural,
            "src-structure",
            "src folder structure",
            0.9,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            "src/models, src/services",
        ),
    ];

    let existing_rules = vec!["naming-rule".to_string()];

    let improvements =
        RuleImprovementDetector::detect_improvements(&patterns, &existing_rules).unwrap();

    assert!(!improvements.is_empty());
    assert!(improvements
        .iter()
        .any(|(t, _, _)| *t == RuleImprovementType::NamingConvention));
}

#[test]
fn test_rule_proposal_generator() {
    let patterns = vec![Pattern::new(
        PatternType::Naming,
        "camelCase-naming",
        "camelCase naming convention",
        0.85,
        vec!["project-1".to_string(), "project-2".to_string()],
        "userId, userName",
    )];

    let affected_projects = vec!["project-1".to_string(), "project-2".to_string()];

    let proposal = RuleProposalGenerator::generate_proposal(
        RuleImprovementType::NamingConvention,
        "naming-rule",
        &patterns,
        affected_projects,
        10,
    )
    .unwrap();

    assert_eq!(
        proposal.improvement_type,
        RuleImprovementType::NamingConvention
    );
    assert_eq!(proposal.target_rule, "naming-rule");
    assert!(proposal.confidence >= 0.7);
    assert!(!proposal.rule_definition.is_empty());
    assert!(!proposal.rollback_plan.is_empty());
}

#[test]
fn test_rule_proposal_validator() {
    let impact = RuleImpactAssessment::new(
        0.5,
        RuleRiskLevel::Medium,
        0.8,
        0.3,
        5,
        10,
        true,
        true,
        0.4,
        14,
    );

    let proposal = RuleImprovementProposal::new(
        "test-proposal-3",
        RuleImprovementType::ErrorHandling,
        "error-handling-rule",
        "Enforce error handling",
        "All projects have error handling",
        0.85,
        impact,
        EnforcementLevel::Error,
        vec!["project-1".to_string()],
        vec!["code-pattern-1".to_string()],
        "# Error Handling Rule",
        "Revert changes",
    );

    let result = RuleProposalValidator::validate(&proposal).unwrap();
    assert!(result.is_valid);
}

#[test]
fn test_rule_learner_learn_rules() {
    let patterns = vec![
        Pattern::new(
            PatternType::Naming,
            "camelCase-naming",
            "camelCase naming convention",
            0.85,
            vec!["project-1".to_string(), "project-2".to_string()],
            "userId, userName",
        ),
        Pattern::new(
            PatternType::Architectural,
            "src-structure",
            "src folder structure",
            0.9,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            "src/models, src/services",
        ),
    ];

    let existing_rules = vec![];
    let project_count = 10;

    let proposals = RuleLearner::learn_rules(&patterns, &existing_rules, project_count).unwrap();

    assert!(!proposals.is_empty());
    assert!(proposals.iter().all(|p| p.confidence >= 0.7));
}

#[test]
fn test_rule_learner_filter_by_confidence() {
    let impact = RuleImpactAssessment::new(
        0.5,
        RuleRiskLevel::Low,
        0.8,
        0.3,
        5,
        10,
        false,
        true,
        0.2,
        7,
    );

    let proposals = vec![
        RuleImprovementProposal::new(
            "proposal-1",
            RuleImprovementType::NamingConvention,
            "rule-1",
            "Change 1",
            "Reason 1",
            0.9,
            impact.clone(),
            EnforcementLevel::Error,
            vec!["project-1".to_string()],
            vec!["pattern-1".to_string()],
            "Rule 1",
            "Rollback 1",
        ),
        RuleImprovementProposal::new(
            "proposal-2",
            RuleImprovementType::FolderStructure,
            "rule-2",
            "Change 2",
            "Reason 2",
            0.6,
            impact.clone(),
            EnforcementLevel::Warning,
            vec!["project-2".to_string()],
            vec!["pattern-2".to_string()],
            "Rule 2",
            "Rollback 2",
        ),
    ];

    let filtered = RuleLearner::filter_by_confidence(&proposals, 0.8);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "proposal-1");
}

#[test]
fn test_rule_learner_filter_by_risk() {
    let low_risk_impact =
        RuleImpactAssessment::new(0.2, RuleRiskLevel::Low, 0.8, 0.3, 2, 5, false, true, 0.1, 7);

    let high_risk_impact = RuleImpactAssessment::new(
        0.8,
        RuleRiskLevel::High,
        0.8,
        0.3,
        8,
        15,
        true,
        true,
        0.6,
        21,
    );

    let proposals = vec![
        RuleImprovementProposal::new(
            "proposal-1",
            RuleImprovementType::NamingConvention,
            "rule-1",
            "Change 1",
            "Reason 1",
            0.9,
            low_risk_impact,
            EnforcementLevel::Error,
            vec!["project-1".to_string()],
            vec!["pattern-1".to_string()],
            "Rule 1",
            "Rollback 1",
        ),
        RuleImprovementProposal::new(
            "proposal-2",
            RuleImprovementType::FolderStructure,
            "rule-2",
            "Change 2",
            "Reason 2",
            0.9,
            high_risk_impact,
            EnforcementLevel::Error,
            vec!["project-2".to_string()],
            vec!["pattern-2".to_string()],
            "Rule 2",
            "Rollback 2",
        ),
    ];

    let filtered = RuleLearner::filter_by_risk(&proposals, RuleRiskLevel::Medium);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "proposal-1");
}

#[test]
fn test_rule_learner_sort_by_impact() {
    let low_impact =
        RuleImpactAssessment::new(0.2, RuleRiskLevel::Low, 0.5, 0.5, 2, 5, false, true, 0.1, 7);

    let high_impact = RuleImpactAssessment::new(
        0.8,
        RuleRiskLevel::Low,
        0.9,
        0.2,
        8,
        15,
        false,
        true,
        0.2,
        7,
    );

    let mut proposals = vec![
        RuleImprovementProposal::new(
            "proposal-1",
            RuleImprovementType::NamingConvention,
            "rule-1",
            "Change 1",
            "Reason 1",
            0.9,
            low_impact,
            EnforcementLevel::Error,
            vec!["project-1".to_string()],
            vec!["pattern-1".to_string()],
            "Rule 1",
            "Rollback 1",
        ),
        RuleImprovementProposal::new(
            "proposal-2",
            RuleImprovementType::FolderStructure,
            "rule-2",
            "Change 2",
            "Reason 2",
            0.9,
            high_impact,
            EnforcementLevel::Error,
            vec!["project-2".to_string()],
            vec!["pattern-2".to_string()],
            "Rule 2",
            "Rollback 2",
        ),
    ];

    RuleLearner::sort_by_impact(&mut proposals);

    // High impact should come first
    assert_eq!(proposals[0].id, "proposal-2");
    assert_eq!(proposals[1].id, "proposal-1");
}

#[test]
fn test_enforcement_level_display() {
    assert_eq!(format!("{}", EnforcementLevel::Error), "error");
    assert_eq!(format!("{}", EnforcementLevel::Warning), "warning");
    assert_eq!(format!("{}", EnforcementLevel::Info), "info");
}

#[test]
fn test_rule_risk_level_ordering() {
    assert!(RuleRiskLevel::Low < RuleRiskLevel::Medium);
    assert!(RuleRiskLevel::Medium < RuleRiskLevel::High);
    assert!(RuleRiskLevel::High < RuleRiskLevel::Critical);
}

#[test]
fn test_rule_improvement_type_display() {
    assert_eq!(
        format!("{}", RuleImprovementType::NamingConvention),
        "naming_convention"
    );
    assert_eq!(
        format!("{}", RuleImprovementType::FolderStructure),
        "folder_structure"
    );
    assert_eq!(
        format!("{}", RuleImprovementType::ErrorHandling),
        "error_handling"
    );
}
