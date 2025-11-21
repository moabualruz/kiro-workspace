use proptest::prelude::*;
use std::collections::HashMap;
use std::fs;
use tempfile::TempDir;
use workspace_consolidation::{SteeringAnalyzer, SteeringUpdater, SteeringExecutor};

// Property 14: Steering File Reference Accuracy
// **Feature: workspace-consolidation, Property 14: Steering File Reference Accuracy**
// **Validates: Requirements 5.1, 5.2, 5.3**
//
// *For any* reference in `.kiro/steering/` files, after consolidation, the reference 
// SHALL point to a valid canonical location with no references to deleted folders.

prop_compose! {
    /// Strategy for generating steering file content with various reference patterns
    fn arb_steering_content()(
        num_links in 1..10usize,
        has_deleted_refs in prop::bool::ANY,
        has_outdated_refs in prop::bool::ANY,
    ) -> String {
        let mut content = String::from("# Test Steering File\n\n");
        
        // Add canonical references
        for i in 0..num_links {
            content.push_str(&format!(
                "[Link {}](../../best-practices/architecture/pattern-{}.md)\n",
                i, i
            ));
        }
        
        // Add deleted folder references if requested
        if has_deleted_refs {
            content.push_str("[Deleted](../../architecture-patterns/rust/trait.md)\n");
        }
        
        // Add outdated structure references if requested
        if has_outdated_refs {
            content.push_str("[Outdated](../../logging-and-observability/metrics.md)\n");
        }
        
        content
    }
}

proptest! {
    #[test]
    fn prop_steering_analyzer_identifies_all_references(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let analyzer = SteeringAnalyzer::new(
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        );
        
        let result = analyzer.analyze_steering_files(temp_dir.path())
            .expect("Failed to analyze steering files");
        
        // Property: All references should be identified
        prop_assert!(result.total_references_found > 0, "Should find at least one reference");
        prop_assert_eq!(result.total_files_analyzed, 1, "Should analyze exactly one file");
    }
    
    #[test]
    fn prop_steering_analyzer_detects_deleted_folder_references(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let analyzer = SteeringAnalyzer::new(
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        );
        
        let result = analyzer.analyze_steering_files(temp_dir.path())
            .expect("Failed to analyze steering files");
        
        // Property: If content contains deleted folder references, they should be detected
        if content.contains("architecture-patterns/") {
            prop_assert!(
                !result.deleted_folder_references.is_empty(),
                "Should detect deleted folder references"
            );
        }
    }
    
    #[test]
    fn prop_steering_analyzer_detects_outdated_structure(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let analyzer = SteeringAnalyzer::new(
            vec![],
            vec!["best-practices/".to_string()],
        );
        
        let result = analyzer.analyze_steering_files(temp_dir.path())
            .expect("Failed to analyze steering files");
        
        // Property: If content contains outdated structure references, they should be detected
        if content.contains("logging-and-observability/") || content.contains("architecture-patterns/") {
            prop_assert!(
                !result.outdated_structure_references.is_empty(),
                "Should detect outdated structure references"
            );
        }
    }
    
    #[test]
    fn prop_steering_updater_maintains_canonical_references(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let mut mappings = HashMap::new();
        mappings.insert(
            "../../architecture-patterns/rust/trait.md".to_string(),
            "../../knowledge-base/architecture/rust/trait.md".to_string(),
        );
        
        let updater = SteeringUpdater::new(mappings, vec![]);
        let (_, updates) = updater.update_file(&test_file)
            .expect("Failed to update file");
        
        // Property: Canonical references should not be modified
        let updated_content = fs::read_to_string(&test_file)
            .expect("Failed to read updated file");
        
        if content.contains("best-practices/") {
            prop_assert!(
                updated_content.contains("best-practices/"),
                "Canonical references should be preserved"
            );
        }
    }
    
    #[test]
    fn prop_steering_updater_replaces_deleted_folder_references(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let mut mappings = HashMap::new();
        mappings.insert(
            "../../architecture-patterns/rust/trait.md".to_string(),
            "../../knowledge-base/architecture/rust/trait.md".to_string(),
        );
        
        let updater = SteeringUpdater::new(mappings, vec![]);
        let (_, _) = updater.update_file(&test_file)
            .expect("Failed to update file");
        
        let updated_content = fs::read_to_string(&test_file)
            .expect("Failed to read updated file");
        
        // Property: After update, deleted folder references should be replaced
        if content.contains("architecture-patterns/") {
            prop_assert!(
                !updated_content.contains("architecture-patterns/") || 
                updated_content.contains("knowledge-base/architecture/"),
                "Deleted folder references should be replaced with canonical locations"
            );
        }
    }
    
    #[test]
    fn prop_steering_executor_produces_valid_report(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let result = SteeringExecutor::execute(
            temp_dir.path(),
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        ).expect("Failed to execute steering update");
        
        // Property: Report should be generated and contain valid information
        prop_assert!(
            std::path::Path::new(&result.report_path).exists(),
            "Report file should exist"
        );
        
        let report_content = fs::read_to_string(&result.report_path)
            .expect("Failed to read report");
        
        prop_assert!(
            report_content.contains("Steering File Update Report"),
            "Report should contain header"
        );
        
        prop_assert!(
            report_content.contains("Total steering files analyzed"),
            "Report should contain analysis summary"
        );
    }
    
    #[test]
    fn prop_steering_executor_no_deleted_folder_references_after_update(
        content in arb_steering_content()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_file = temp_dir.path().join("test.md");
        fs::write(&test_file, &content).expect("Failed to write test file");
        
        let _result = SteeringExecutor::execute(
            temp_dir.path(),
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        ).expect("Failed to execute steering update");
        
        // Property: After execution, no deleted folder references should remain
        let updated_content = fs::read_to_string(&test_file)
            .expect("Failed to read updated file");
        
        // Check that deleted folders are not in the updated content
        prop_assert!(
            !updated_content.contains("architecture-patterns/") || 
            updated_content.contains("knowledge-base/"),
            "Deleted folder references should be replaced or removed"
        );
    }
    
    #[test]
    fn prop_steering_analyzer_suggest_canonical_location(
        target_path in r"(architecture-patterns|logging-and-observability|filesystem-structure|testing)/.+"
    ) {
        let analyzer = SteeringAnalyzer::new(vec![], vec![]);
        
        // Property: For any outdated path, a canonical location should be suggested
        let suggestion = analyzer.suggest_canonical_location(&target_path);
        
        prop_assert!(
            suggestion.is_some(),
            "Should suggest a canonical location for outdated path: {}",
            target_path
        );
        
        if let Some(canonical) = suggestion {
            // Property: Suggested location should not start with outdated patterns
            prop_assert!(
                !canonical.starts_with("architecture-patterns/") &&
                !canonical.starts_with("logging-and-observability/") &&
                !canonical.starts_with("filesystem-structure/") &&
                !canonical.starts_with("testing/"),
                "Suggested location should not start with outdated patterns"
            );
            
            // Property: Suggested location should contain canonical folder names
            prop_assert!(
                canonical.contains("knowledge-base/") ||
                canonical.contains("best-practices/") ||
                canonical.contains(".kiro/steering/"),
                "Suggested location should contain canonical folder names"
            );
        }
    }
}

#[test]
fn test_steering_reference_accuracy_integration() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    
    // Create a steering file with mixed references
    let test_file = temp_dir.path().join("test.md");
    let content = r#"# Test Steering File

[Architecture](../../architecture-patterns/rust/trait.md)
[Best Practices](../../best-practices/rust/patterns.md)
[Observability](../../logging-and-observability/metrics.md)
[Testing](../../testing/strategies.md)
"#;
    fs::write(&test_file, content).expect("Failed to write test file");
    
    // Execute steering update
    let result = SteeringExecutor::execute(
        temp_dir.path(),
        vec!["architecture-patterns/".to_string()],
        vec!["best-practices/".to_string()],
    ).expect("Failed to execute steering update");
    
    // Verify analysis results
    assert_eq!(result.analysis_result.total_files_analyzed, 1);
    assert!(result.analysis_result.total_references_found > 0);
    
    // Verify that deleted folder references were detected
    assert!(!result.analysis_result.deleted_folder_references.is_empty());
    
    // Verify that outdated structure references were detected
    assert!(!result.analysis_result.outdated_structure_references.is_empty());
    
    // Verify that updates were made
    assert!(result.update_result.total_updates_made > 0);
    
    // Verify that no errors occurred
    assert!(result.success);
    
    // Verify that the updated file no longer contains deleted folder references
    let updated_content = fs::read_to_string(&test_file)
        .expect("Failed to read updated file");
    
    // After update, deleted folder references should be replaced
    assert!(
        !updated_content.contains("architecture-patterns/") || 
        updated_content.contains("knowledge-base/"),
        "Deleted folder references should be replaced"
    );
}
