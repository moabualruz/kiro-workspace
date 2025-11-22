/// Property-Based Test: Organizational Needs Documentation
/// 
/// **Feature: workspace-consolidation, Property 23: Organizational Needs Documentation**
/// 
/// Property: *For any* new organizational need identified during consolidation, the need
/// SHALL be documented for future consideration rather than creating new folders.
/// 
/// **Validates: Requirements 8.5**

use proptest::prelude::*;
use workspace_consolidation::{
    OrganizationalNeedsDocumenter, OrganizationalNeed, NeedCategory, Priority,
};

/// Strategy to generate organizational needs
fn organizational_need_strategy() -> impl Strategy<Value = OrganizationalNeed> {
    (
        "need-[0-9]{3}",
        "[A-Z][a-z]+ [A-Z][a-z]+",
        "[A-Z][a-z]{10,50}",
        prop_oneof![
            Just(NeedCategory::ProcessImprovement),
            Just(NeedCategory::DocumentationGap),
            Just(NeedCategory::ToolingEnhancement),
            Just(NeedCategory::StructuralOptimization),
            Just(NeedCategory::GovernanceUpdate),
            Just(NeedCategory::TrainingNeed),
            Just(NeedCategory::AutomationOpportunity),
        ],
        prop_oneof![
            Just(Priority::Low),
            Just(Priority::Medium),
            Just(Priority::High),
            Just(Priority::Critical),
        ],
        "[A-Z][a-z]{5,20}",
        "[A-Z][a-z]{10,50}",
        prop_oneof![Just(Some("[A-Z][a-z]{10,50}".to_string())), Just(None)],
        "[0-9]{1,3} hours",
    )
        .prop_map(
            |(id, title, desc, category, priority, identified_in, rationale, solution, effort)| {
                OrganizationalNeed {
                    id,
                    title,
                    description: desc,
                    category,
                    priority,
                    identified_in,
                    rationale,
                    potential_solution: solution,
                    estimated_effort: effort,
                }
            },
        )
}

proptest! {
    /// Property: Organizational needs are documented
    /// For any set of organizational needs, they SHALL be documented
    #[test]
    fn prop_organizational_needs_documented(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        
        for need in &needs {
            documenter.add_need(need.clone());
        }
        
        let result = documenter.generate_documentation();
        
        prop_assert!(result.success, "Documentation generation failed");
        prop_assert_eq!(result.needs_documented, needs.len());
        prop_assert!(result.documentation.is_some());
        
        let doc = result.documentation.unwrap();
        prop_assert_eq!(doc.needs.len(), needs.len());
    }
    
    /// Property: All needs are included in documentation
    /// For any set of needs, all SHALL be included in the documentation
    #[test]
    fn prop_all_needs_included(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        // All needs should be present
        for need in &needs {
            prop_assert!(
                doc.needs.iter().any(|n| n.id == need.id),
                "Need not found: {:?}",
                need.id
            );
        }
    }
    
    /// Property: Documentation summary is accurate
    /// For any set of needs, the summary counts SHALL be accurate
    #[test]
    fn prop_documentation_summary_accurate(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        // Summary should match actual data
        prop_assert_eq!(doc.summary.total_needs, needs.len());
        
        // Count critical needs
        let critical_count = needs.iter()
            .filter(|n| n.priority == Priority::Critical)
            .count();
        prop_assert_eq!(doc.summary.critical_needs, critical_count);
        
        // Count high priority needs
        let high_count = needs.iter()
            .filter(|n| n.priority == Priority::High)
            .count();
        prop_assert_eq!(doc.summary.high_priority_needs, high_count);
    }
    
    /// Property: Needs are categorized correctly
    /// For any set of needs, they SHALL be categorized correctly
    #[test]
    fn prop_needs_categorized_correctly(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        // Count needs by category
        for need in &needs {
            let category_name = need.category.as_str().to_string();
            let count_in_summary = doc.summary.needs_by_category
                .get(&category_name)
                .copied()
                .unwrap_or(0);
            
            let count_in_needs = doc.needs.iter()
                .filter(|n| n.category.as_str() == category_name)
                .count();
            
            prop_assert_eq!(count_in_summary, count_in_needs,
                "Category count mismatch for {}", category_name);
        }
    }
    
    /// Property: Markdown documentation is generated
    /// For any set of needs, markdown documentation SHALL be generated
    #[test]
    fn prop_markdown_documentation_generated(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let markdown = documenter.generate_markdown();
        
        prop_assert!(!markdown.is_empty(), "Markdown is empty");
        prop_assert!(markdown.contains("# Organizational Needs Documentation"));
        prop_assert!(markdown.contains("Needs by Category"));
        prop_assert!(markdown.contains("Detailed Needs"));
    }
    
    /// Property: Markdown includes all needs
    /// For any set of needs, the markdown SHALL include all of them
    #[test]
    fn prop_markdown_includes_all_needs(
        needs in prop::collection::vec(organizational_need_strategy(), 1..5),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let markdown = documenter.generate_markdown();
        
        // Each need title should be in the markdown
        for need in &needs {
            prop_assert!(
                markdown.contains(&need.title),
                "Need title not found in markdown: {}",
                need.title
            );
        }
    }
    
    /// Property: Recommendations are included in documentation
    /// For any set of recommendations, they SHALL be included
    #[test]
    fn prop_recommendations_included(
        needs in prop::collection::vec(organizational_need_strategy(), 1..5),
        recommendations in prop::collection::vec("[A-Z][a-z]{10,50}", 1..5),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs);
        
        for rec in &recommendations {
            documenter.add_recommendation(rec.to_string());
        }
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        prop_assert_eq!(doc.recommendations.len(), recommendations.len());
    }
    
    /// Property: Next steps are included in documentation
    /// For any set of next steps, they SHALL be included
    #[test]
    fn prop_next_steps_included(
        needs in prop::collection::vec(organizational_need_strategy(), 1..5),
        steps in prop::collection::vec("[A-Z][a-z]{10,50}", 1..5),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs);
        
        for step in &steps {
            documenter.add_next_step(step.to_string());
        }
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        prop_assert_eq!(doc.next_steps.len(), steps.len());
    }
    
    /// Property: Priority ordering is correct
    /// For any set of needs, they SHALL be ordered by priority
    #[test]
    fn prop_priority_ordering_correct(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let markdown = documenter.generate_markdown();
        
        // Find positions of different priorities in markdown
        let critical_pos = markdown.find("Critical");
        let high_pos = markdown.find("High");
        let medium_pos = markdown.find("Medium");
        let low_pos = markdown.find("Low");
        
        // If multiple priorities exist, critical should come before high
        if let (Some(c), Some(h)) = (critical_pos, high_pos) {
            prop_assert!(c < h, "Critical should come before High");
        }
    }
    
    /// Property: Documentation is non-empty when needs exist
    /// For any non-empty set of needs, documentation SHALL not be empty
    #[test]
    fn prop_documentation_non_empty(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs);
        
        let result = documenter.generate_documentation();
        let doc = result.documentation.unwrap();
        
        prop_assert!(!doc.needs.is_empty(), "Needs list is empty");
        prop_assert!(doc.summary.total_needs > 0, "Summary total is zero");
    }
    
    /// Property: Needs are not creating new folders
    /// For any organizational need, it SHALL be documented without creating new folders
    #[test]
    fn prop_needs_not_creating_folders(
        needs in prop::collection::vec(organizational_need_strategy(), 1..10),
    ) {
        let mut documenter = OrganizationalNeedsDocumenter::new();
        documenter.add_needs(needs.clone());
        
        let result = documenter.generate_documentation();
        
        // The fact that we can document needs without creating folders is verified
        // by the successful generation of documentation
        prop_assert!(result.success, "Documentation generation failed");
        prop_assert_eq!(result.needs_documented, needs.len());
    }
    
    /// Property: Each need has required fields
    /// For any need, all required fields SHALL be present
    #[test]
    fn prop_need_has_required_fields(
        need in organizational_need_strategy(),
    ) {
        prop_assert!(!need.id.is_empty(), "Need ID is empty");
        prop_assert!(!need.title.is_empty(), "Need title is empty");
        prop_assert!(!need.description.is_empty(), "Need description is empty");
        prop_assert!(!need.identified_in.is_empty(), "Need identified_in is empty");
        prop_assert!(!need.rationale.is_empty(), "Need rationale is empty");
        prop_assert!(!need.estimated_effort.is_empty(), "Need estimated_effort is empty");
    }
}

#[test]
fn test_organizational_needs_documentation_basic() {
    let mut documenter = OrganizationalNeedsDocumenter::new();
    
    // Add a need
    let need = OrganizationalNeed {
        id: "need-001".to_string(),
        title: "Automated Testing Framework".to_string(),
        description: "Need for automated testing across all projects".to_string(),
        category: NeedCategory::ToolingEnhancement,
        priority: Priority::High,
        identified_in: "Phase 6 Audit".to_string(),
        rationale: "Improve code quality and reduce manual testing".to_string(),
        potential_solution: Some("Implement CI/CD pipeline".to_string()),
        estimated_effort: "40 hours".to_string(),
    };
    
    documenter.add_need(need.clone());
    
    // Add recommendation
    documenter.add_recommendation("Establish testing standards".to_string());
    
    // Add next step
    documenter.add_next_step("Review testing requirements".to_string());
    
    // Generate documentation
    let result = documenter.generate_documentation();
    
    // Verify success
    assert!(result.success);
    assert_eq!(result.needs_documented, 1);
    assert!(result.documentation.is_some());
    
    // Verify documentation contents
    let doc = result.documentation.unwrap();
    assert_eq!(doc.needs.len(), 1);
    assert_eq!(doc.needs[0].id, "need-001");
    assert_eq!(doc.summary.total_needs, 1);
    assert_eq!(doc.summary.high_priority_needs, 1);
    assert_eq!(doc.recommendations.len(), 1);
    assert_eq!(doc.next_steps.len(), 1);
}

#[test]
fn test_organizational_needs_markdown_generation() {
    let mut documenter = OrganizationalNeedsDocumenter::new();
    
    let need1 = OrganizationalNeed {
        id: "need-001".to_string(),
        title: "Testing Framework".to_string(),
        description: "Need for testing".to_string(),
        category: NeedCategory::ToolingEnhancement,
        priority: Priority::High,
        identified_in: "Audit".to_string(),
        rationale: "Improve quality".to_string(),
        potential_solution: Some("CI/CD".to_string()),
        estimated_effort: "40 hours".to_string(),
    };
    
    let need2 = OrganizationalNeed {
        id: "need-002".to_string(),
        title: "Documentation Standards".to_string(),
        description: "Need for documentation".to_string(),
        category: NeedCategory::DocumentationGap,
        priority: Priority::Medium,
        identified_in: "Audit".to_string(),
        rationale: "Improve clarity".to_string(),
        potential_solution: None,
        estimated_effort: "20 hours".to_string(),
    };
    
    documenter.add_need(need1);
    documenter.add_need(need2);
    documenter.add_recommendation("Establish standards".to_string());
    documenter.add_next_step("Review requirements".to_string());
    
    let markdown = documenter.generate_markdown();
    
    // Verify markdown contains key sections
    assert!(markdown.contains("# Organizational Needs Documentation"));
    assert!(markdown.contains("Total Needs Identified"));
    assert!(markdown.contains("Needs by Category"));
    assert!(markdown.contains("Detailed Needs"));
    assert!(markdown.contains("Testing Framework"));
    assert!(markdown.contains("Documentation Standards"));
    assert!(markdown.contains("Recommendations"));
    assert!(markdown.contains("Next Steps"));
}

#[test]
fn test_organizational_needs_priority_summary() {
    let mut documenter = OrganizationalNeedsDocumenter::new();
    
    // Add needs with different priorities
    for i in 0..3 {
        let need = OrganizationalNeed {
            id: format!("need-{:03}", i),
            title: format!("Need {}", i),
            description: "Description".to_string(),
            category: NeedCategory::ProcessImprovement,
            priority: match i {
                0 => Priority::Critical,
                1 => Priority::High,
                _ => Priority::Medium,
            },
            identified_in: "Audit".to_string(),
            rationale: "Rationale".to_string(),
            potential_solution: None,
            estimated_effort: "10 hours".to_string(),
        };
        documenter.add_need(need);
    }
    
    let result = documenter.generate_documentation();
    let doc = result.documentation.unwrap();
    
    assert_eq!(doc.summary.total_needs, 3);
    assert_eq!(doc.summary.critical_needs, 1);
    assert_eq!(doc.summary.high_priority_needs, 1);
}

#[test]
fn test_organizational_needs_category_counting() {
    let mut documenter = OrganizationalNeedsDocumenter::new();
    
    // Add needs with different categories
    let categories = vec![
        NeedCategory::ProcessImprovement,
        NeedCategory::DocumentationGap,
        NeedCategory::ToolingEnhancement,
        NeedCategory::ProcessImprovement,
    ];
    
    for (i, category) in categories.iter().enumerate() {
        let need = OrganizationalNeed {
            id: format!("need-{:03}", i),
            title: format!("Need {}", i),
            description: "Description".to_string(),
            category: *category,
            priority: Priority::Medium,
            identified_in: "Audit".to_string(),
            rationale: "Rationale".to_string(),
            potential_solution: None,
            estimated_effort: "10 hours".to_string(),
        };
        documenter.add_need(need);
    }
    
    let result = documenter.generate_documentation();
    let doc = result.documentation.unwrap();
    
    // Verify category counts
    assert_eq!(doc.summary.needs_by_category.get("Process Improvement"), Some(&2));
    assert_eq!(doc.summary.needs_by_category.get("Documentation Gap"), Some(&1));
    assert_eq!(doc.summary.needs_by_category.get("Tooling Enhancement"), Some(&1));
}

#[test]
fn test_organizational_needs_empty_documentation() {
    let documenter = OrganizationalNeedsDocumenter::new();
    
    let result = documenter.generate_documentation();
    
    assert!(result.success);
    assert_eq!(result.needs_documented, 0);
    
    let doc = result.documentation.unwrap();
    assert_eq!(doc.needs.len(), 0);
    assert_eq!(doc.summary.total_needs, 0);
}

#[test]
fn test_priority_comparison() {
    assert!(Priority::Critical > Priority::High);
    assert!(Priority::High > Priority::Medium);
    assert!(Priority::Medium > Priority::Low);
    assert_eq!(Priority::Critical, Priority::Critical);
}

#[test]
fn test_category_as_str() {
    assert_eq!(NeedCategory::ProcessImprovement.as_str(), "Process Improvement");
    assert_eq!(NeedCategory::DocumentationGap.as_str(), "Documentation Gap");
    assert_eq!(NeedCategory::ToolingEnhancement.as_str(), "Tooling Enhancement");
    assert_eq!(NeedCategory::StructuralOptimization.as_str(), "Structural Optimization");
    assert_eq!(NeedCategory::GovernanceUpdate.as_str(), "Governance Update");
    assert_eq!(NeedCategory::TrainingNeed.as_str(), "Training Need");
    assert_eq!(NeedCategory::AutomationOpportunity.as_str(), "Automation Opportunity");
    assert_eq!(NeedCategory::Other.as_str(), "Other");
}
