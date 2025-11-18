use workspace_tools::learning::prelude::*;
use chrono::Utc;

// ============================================================================
// PATTERN EXTRACTION INTEGRATION TESTS
// ============================================================================

#[test]
fn test_pattern_extraction_from_multiple_projects() {
    // Create multiple patterns from different projects
    let patterns = vec![
        Pattern::new(
            PatternType::Naming,
            "camelCase-naming",
            "camelCase naming convention",
            0.85,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            "userId, userName, userEmail",
        ),
        Pattern::new(
            PatternType::Architectural,
            "src-structure",
            "src folder structure",
            0.9,
            vec!["project-1".to_string(), "project-2".to_string()],
            "src/models, src/services, src/controllers",
        ),
        Pattern::new(
            PatternType::Domain,
            "entity-pattern",
            "Entity naming pattern",
            0.8,
            vec!["project-1".to_string(), "project-3".to_string()],
            "User, Order, Product",
        ),
        Pattern::new(
            PatternType::Code,
            "error-handling",
            "Try-catch error handling",
            0.75,
            vec!["project-2".to_string(), "project-3".to_string()],
            "try { } catch (error) { }",
        ),
    ];

    // Verify patterns are extracted correctly
    assert_eq!(patterns.len(), 4);
    assert!(patterns.iter().all(|p| p.frequency >= 0.7));
    assert!(patterns.iter().all(|p| !p.projects.is_empty()));
}

#[test]
fn test_pattern_frequency_calculation() {
    let pattern = Pattern::new(
        PatternType::Naming,
        "camelCase",
        "camelCase naming",
        0.85,
        vec!["p1".to_string(), "p2".to_string(), "p3".to_string()],
        "example",
    );

    // Frequency should be between 0 and 1
    assert!(pattern.frequency >= 0.0);
    assert!(pattern.frequency <= 1.0);
    assert_eq!(pattern.frequency, 0.85);
}

#[test]
fn test_pattern_type_classification() {
    let naming_pattern = Pattern::new(
        PatternType::Naming,
        "camelCase",
        "camelCase naming",
        0.85,
        vec!["p1".to_string()],
        "example",
    );

    let arch_pattern = Pattern::new(
        PatternType::Architectural,
        "src-structure",
        "src structure",
        0.9,
        vec!["p1".to_string()],
        "example",
    );

    let domain_pattern = Pattern::new(
        PatternType::Domain,
        "entity",
        "entity pattern",
        0.8,
        vec!["p1".to_string()],
        "example",
    );

    let code_pattern = Pattern::new(
        PatternType::Code,
        "error-handling",
        "error handling",
        0.75,
        vec!["p1".to_string()],
        "example",
    );

    assert_eq!(naming_pattern.pattern_type, PatternType::Naming);
    assert_eq!(arch_pattern.pattern_type, PatternType::Architectural);
    assert_eq!(domain_pattern.pattern_type, PatternType::Domain);
    assert_eq!(code_pattern.pattern_type, PatternType::Code);
}

// ============================================================================
// IMPROVEMENT PROPOSAL INTEGRATION TESTS
// ============================================================================

#[test]
fn test_improvement_proposal_generation_from_patterns() {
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
}

#[test]
fn test_multiple_improvement_proposals_from_patterns() {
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
    assert!(proposals.len() >= 1);
    assert!(proposals.iter().all(|p| p.confidence >= 0.7));
}

#[test]
fn test_improvement_proposal_validation() {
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
        "test-proposal",
        RuleImprovementType::NamingConvention,
        "naming-rule",
        "Enforce camelCase",
        "80% of projects use camelCase",
        0.85,
        impact,
        EnforcementLevel::Warning,
        vec!["project-1".to_string(), "project-2".to_string()],
        vec!["naming-pattern-1".to_string()],
        "# Naming Convention Rule",
        "Revert to previous version",
    );

    let result = RuleProposalValidator::validate(&proposal).unwrap();
    assert!(result.is_valid);
}

#[test]
fn test_improvement_proposal_filtering_by_confidence() {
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
fn test_improvement_proposal_filtering_by_risk() {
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
fn test_improvement_proposal_sorting_by_impact() {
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

// ============================================================================
// APPROVAL WORKFLOW INTEGRATION TESTS
// ============================================================================

#[test]
fn test_approval_workflow_creation() {
    let mut manager = LearningApprovalManager::new();

    let request = LearningApprovalRequest::new(
        "approval-1".to_string(),
        ProposalType::Rule,
        "rule-proposal-1".to_string(),
        "Enforce naming convention".to_string(),
        "80% of projects use camelCase".to_string(),
        vec!["project-1".to_string(), "project-2".to_string()],
    );

    let result = manager.create_approval_request(request);
    assert!(result.is_ok());
}

#[test]
fn test_approval_workflow_decision() {
    let mut manager = LearningApprovalManager::new();

    let request = LearningApprovalRequest::new(
        "approval-1".to_string(),
        ProposalType::Rule,
        "rule-proposal-1".to_string(),
        "Enforce naming convention".to_string(),
        "80% of projects use camelCase".to_string(),
        vec!["project-1".to_string(), "project-2".to_string()],
    );

    manager.create_approval_request(request).unwrap();

    let decision = ApprovalDecisionRecord::new(
        "approval-1".to_string(),
        ApprovalRole::Architect,
        "alice".to_string(),
        ApprovalDecision::Approve,
        "Aligns with project standards".to_string(),
        Some("Additional comment".to_string()),
        chrono::Utc::now().to_rfc3339(),
    );

    let result = manager.process_decision(
        "approval-1",
        ApprovalRole::Architect,
        "alice".to_string(),
        ApprovalDecision::Approve,
        "Aligns with project standards".to_string(),
        None,
        Utc::now().to_rfc3339(),
    );
    assert!(result.is_ok());
}

#[test]
fn test_approval_workflow_multiple_approvers() {
    let mut manager = LearningApprovalManager::new();

    let request = LearningApprovalRequest::new(
        "approval-1".to_string(),
        ProposalType::Rule,
        "rule-proposal-1".to_string(),
        "Enforce naming convention".to_string(),
        "80% of projects use camelCase".to_string(),
        vec!["project-1".to_string(), "project-2".to_string()],
    );

    manager.create_approval_request(request).unwrap();

    // First approval from Architect
    manager.process_decision(
        "approval-1",
        ApprovalRole::Architect,
        "alice".to_string(),
        ApprovalDecision::Approve,
        "Good improvement".to_string(),
        None,
        Utc::now().to_rfc3339(),
    ).unwrap();

    // Second approval from Developer
    manager.process_decision(
        "approval-1",
        ApprovalRole::Developer,
        "bob".to_string(),
        ApprovalDecision::Approve,
        "Looks good".to_string(),
        None,
        Utc::now().to_rfc3339(),
    ).unwrap();

    let stats = manager.get_statistics();
    assert_eq!(stats.total, 1);
    assert_eq!(stats.approved, 2);
}

#[test]
fn test_approval_workflow_rejection() {
    let mut manager = LearningApprovalManager::new();

    let request = LearningApprovalRequest::new(
        "approval-1".to_string(),
        ProposalType::Rule,
        "rule-proposal-1".to_string(),
        "Enforce naming convention".to_string(),
        "80% of projects use camelCase".to_string(),
        vec!["project-1".to_string(), "project-2".to_string()],
    );

    manager.create_approval_request(request).unwrap();

    manager.process_decision(
        "approval-1",
        ApprovalRole::Architect,
        "alice".to_string(),
        ApprovalDecision::Reject,
        "Needs more analysis".to_string(),
        None,
        Utc::now().to_rfc3339(),
    ).unwrap();

    let stats = manager.get_statistics();
    assert_eq!(stats.rejected, 1);
}

#[test]
fn test_approval_workflow_status_tracking() {
    let mut manager = LearningApprovalManager::new();

    let request = LearningApprovalRequest::new(
        "approval-1".to_string(),
        ProposalType::Rule,
        "rule-proposal-1".to_string(),
        "Enforce naming convention".to_string(),
        "80% of projects use camelCase".to_string(),
        vec!["project-1".to_string(), "project-2".to_string()],
    );

    manager.create_approval_request(request).unwrap();

    let status = manager.get_approval_status("approval-1").unwrap();
    assert_eq!(status, LearningApprovalStatus::Pending);

    manager.process_decision(
        "approval-1",
        ApprovalRole::Architect,
        "alice".to_string(),
        ApprovalDecision::Approve,
        "Approved".to_string(),
        None,
        Utc::now().to_rfc3339(),
    ).unwrap();

    let status = manager.get_approval_status("approval-1").unwrap();
    assert_eq!(status, LearningApprovalStatus::Approved);
}

#[test]
fn test_approval_workflow_statistics() {
    let mut manager = LearningApprovalManager::new();

    for i in 0..5 {
        let request = LearningApprovalRequest::new(
            format!("approval-{}", i),
            ProposalType::Rule,
            format!("rule-proposal-{}", i),
            "Test proposal".to_string(),
            "Test reason".to_string(),
            vec!["project-1".to_string()],
        );
        manager.create_approval_request(request).unwrap();
    }

    let stats = manager.get_statistics();
    assert_eq!(stats.total, 5); // 5 requests created
    assert_eq!(stats.pending, 5); // All pending
}

// ============================================================================
// LEARNING APPLICATION INTEGRATION TESTS
// ============================================================================

#[test]
fn test_learning_application_rule_creation() {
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
        "proposal-1",
        RuleImprovementType::NamingConvention,
        "naming-rule",
        "Enforce camelCase",
        "80% of projects use camelCase",
        0.85,
        impact,
        EnforcementLevel::Warning,
        vec!["project-1".to_string(), "project-2".to_string()],
        vec!["naming-pattern-1".to_string()],
        "# Naming Convention Rule\n\nEnforce camelCase for all identifiers",
        "Revert to previous version",
    );

    // Simulate approval
    proposal.approve();
    assert_eq!(proposal.status, RuleProposalStatus::Approved);

    // Simulate enforcement
    proposal.mark_enforced();
    assert_eq!(proposal.status, RuleProposalStatus::Enforced);
}

#[test]
fn test_learning_application_template_improvement() {
    let impact = ImpactAssessment::new(
        0.6,
        RiskLevel::Medium,
        0.85,
        0.25,
        6,
        12,
        true,
        true,
        0.5,
        18,
    );

    let mut proposal = ImprovementProposal::new(
        "template-improvement-1",
        ImprovementType::Template,
        "react-component-template",
        "Add TypeScript strict mode",
        "Improves type safety",
        0.88,
        impact,
        vec![
            "project-1".to_string(),
            "project-2".to_string(),
            "project-3".to_string(),
        ],
        vec!["ts-pattern-1".to_string()],
        "Add strict mode to tsconfig",
        "Remove strict mode",
    );

    assert_eq!(proposal.status, ProposalStatus::Proposed);

    proposal.approve();
    assert_eq!(proposal.status, ProposalStatus::Approved);
}

#[test]
fn test_learning_application_boilerplate_improvement() {
    let impact = BoilerplateImpactAssessment::new(
        0.7,
        BoilerplateRiskLevel::Low,
        0.9,
        0.2,
        7,
        14,
        false,
        true,
        0.3,
        14,
    );

    let mut proposal = BoilerplateImprovementProposal::new(
        "boilerplate-improvement-1",
        BoilerplateImprovementType::Boilerplate,
        "nestjs-service-boilerplate",
        "Add error handling middleware",
        "Improves error handling",
        0.9,
        impact,
        vec!["project-1".to_string(), "project-2".to_string()],
        vec!["error-pattern-1".to_string()],
        "Add middleware to main.ts",
        "Remove middleware",
    );

    assert_eq!(proposal.status, BoilerplateProposalStatus::Proposed);

    proposal.approve();
    assert_eq!(proposal.status, BoilerplateProposalStatus::Approved);
}

#[test]
fn test_learning_application_boundary_enforcement() {
    let config = LearningBoundaryConfig::new(
        WorkspaceType::Commercial,
        ProjectType::Proprietary,
        DataClassification::Proprietary,
    );

    let enforcer = LearningBoundaryEnforcer::new(config);

    // Verify boundary configuration
    assert_eq!(enforcer.workspace_type(), WorkspaceType::Commercial);
    assert_eq!(enforcer.project_type(), ProjectType::Proprietary);
}

#[test]
fn test_learning_application_data_filtering() {
    let filter = DataFilter::new();

    // Create sample data
    let allowed_data = "public code structure";
    let forbidden_data = "private API key";

    // Filter should allow public data
    let result = filter.filter_data(allowed_data).unwrap();
    assert!(!result.filtered_data.is_empty());

    // Filter should handle forbidden data
    let result = filter.filter_data(forbidden_data).unwrap();
    // Result should indicate filtering occurred
    assert!(result.filtering_applied || result.filtered_data.is_empty());
}

#[test]
fn test_learning_application_ip_boundary_enforcement() {
    let rules = IPBoundaryRules::new(
        vec!["project-1".to_string(), "project-2".to_string()],
        vec!["project-3".to_string()],
    );

    let enforcer = IPBoundaryEnforcer::new(rules);

    // Verify boundary rules
    assert!(enforcer.is_private_project("project-1"));
    assert!(!enforcer.is_private_project("project-3"));
}

// ============================================================================
// END-TO-END LEARNING WORKFLOW INTEGRATION TESTS
// ============================================================================

#[test]
fn test_complete_learning_workflow() {
    // Step 1: Extract patterns from projects
    let patterns = vec![
        Pattern::new(
            PatternType::Naming,
            "camelCase-naming",
            "camelCase naming convention",
            0.85,
            vec![
                "project-1".to_string(),
                "project-2".to_string(),
                "project-3".to_string(),
            ],
            "userId, userName, userEmail",
        ),
        Pattern::new(
            PatternType::Architectural,
            "src-structure",
            "src folder structure",
            0.9,
            vec!["project-1".to_string(), "project-2".to_string()],
            "src/models, src/services, src/controllers",
        ),
    ];

    // Step 2: Generate improvement proposals
    let existing_rules = vec![];
    let project_count = 10;

    let proposals = RuleLearner::learn_rules(&patterns, &existing_rules, project_count).unwrap();
    assert!(!proposals.is_empty());

    // Step 3: Filter proposals by confidence
    let high_confidence_proposals = RuleLearner::filter_by_confidence(&proposals, 0.8);
    assert!(!high_confidence_proposals.is_empty());

    // Step 4: Create approval requests
    let mut manager = LearningApprovalManager::new();

    for proposal in &high_confidence_proposals {
        let request = LearningApprovalRequest::new(
            format!("approval-{}", proposal.id),
            ProposalType::Rule,
            proposal.id.clone(),
            proposal.description.clone(),
            proposal.rationale.clone(),
            proposal.affected_projects.clone(),
        );

        let result = manager.create_approval_request(request);
        assert!(result.is_ok());
    }

    // Step 5: Record approvals
    for proposal in &high_confidence_proposals {
        let result = manager.process_decision(
            &format!("approval-{}", proposal.id),
            ApprovalRole::Architect,
            "alice".to_string(),
            ApprovalDecision::Approve,
            "Approved for application".to_string(),
            None,
            Utc::now().to_rfc3339(),
        );
        assert!(result.is_ok());
    }

    // Step 6: Verify approval statistics
    let stats = manager.get_statistics();
    assert!(stats.approved > 0);
}

#[test]
fn test_learning_workflow_with_rejection() {
    // Extract patterns
    let patterns = vec![Pattern::new(
        PatternType::Naming,
        "camelCase-naming",
        "camelCase naming convention",
        0.85,
        vec!["project-1".to_string(), "project-2".to_string()],
        "userId, userName",
    )];

    // Generate proposals
    let existing_rules = vec![];
    let project_count = 10;

    let proposals = RuleLearner::learn_rules(&patterns, &existing_rules, project_count).unwrap();
    assert!(!proposals.is_empty());

    // Create approval manager
    let mut manager = LearningApprovalManager::new();

    for proposal in &proposals {
        let request = LearningApprovalRequest::new(
            format!("approval-{}", proposal.id),
            ProposalType::Rule,
            proposal.id.clone(),
            proposal.description.clone(),
            proposal.rationale.clone(),
            proposal.affected_projects.clone(),
        );

        manager.create_approval_request(request).unwrap();
    }

    // Record rejection
    for proposal in &proposals {
        manager.process_decision(
            &format!("approval-{}", proposal.id),
            ApprovalRole::Architect,
            "alice".to_string(),
            ApprovalDecision::Reject,
            "Needs more analysis".to_string(),
            None,
            Utc::now().to_rfc3339(),
        ).unwrap();
    }

    // Verify rejections
    let stats = manager.get_statistics();
    assert!(stats.rejected > 0);
}

#[test]
fn test_learning_workflow_with_mixed_decisions() {
    // Extract patterns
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

    // Generate proposals
    let existing_rules = vec![];
    let project_count = 10;

    let proposals = RuleLearner::learn_rules(&patterns, &existing_rules, project_count).unwrap();
    assert!(proposals.len() >= 2);

    // Create approval manager
    let mut manager = LearningApprovalManager::new();

    for proposal in &proposals {
        let request = LearningApprovalRequest::new(
            format!("approval-{}", proposal.id),
            ProposalType::Rule,
            proposal.id.clone(),
            proposal.description.clone(),
            proposal.rationale.clone(),
            proposal.affected_projects.clone(),
        );

        manager.create_approval_request(request).unwrap();
    }

    // Record mixed decisions
    for (i, proposal) in proposals.iter().enumerate() {
        if i % 2 == 0 {
            manager.process_decision(
                &format!("approval-{}", proposal.id),
                ApprovalRole::Architect,
                "alice".to_string(),
                ApprovalDecision::Approve,
                "Good improvement".to_string(),
                None,
                Utc::now().to_rfc3339(),
            ).unwrap();
        } else {
            manager.process_decision(
                &format!("approval-{}", proposal.id),
                ApprovalRole::Architect,
                "alice".to_string(),
                ApprovalDecision::Reject,
                "Needs revision".to_string(),
                None,
                Utc::now().to_rfc3339(),
            ).unwrap();
        }
    }

    // Verify mixed decisions
    let stats = manager.get_statistics();
    assert!(stats.approved > 0);
    assert!(stats.rejected > 0);
}
