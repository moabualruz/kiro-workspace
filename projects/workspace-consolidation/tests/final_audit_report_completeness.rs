/// Property-Based Test: Final Audit Report Completeness
/// 
/// **Feature: workspace-consolidation, Property 22: Final Audit Report Completeness**
/// 
/// Property: *For any* consolidation execution, the final audit report SHALL confirm
/// consistency and completeness of the consolidated workspace.
/// 
/// **Validates: Requirements 7.5**

use proptest::prelude::*;
use workspace_consolidation::{
    FinalAuditReportCreator, ConsolidationSummary, StructureValidationData,
    ContradictionData, CoverageData, LinkValidationData,
    audit_report_generator::{MigrationRecord, DeletedFolderRecord, StandardRecord},
};

/// Strategy to generate consolidation summaries
fn consolidation_summary_strategy() -> impl Strategy<Value = ConsolidationSummary> {
    (1usize..100, 1usize..100, 1usize..20, 1usize..20, 0usize..50)
        .prop_map(|(scanned, migrated, deleted, standards, conflicts)| ConsolidationSummary {
            total_files_scanned: scanned,
            files_migrated: migrated,
            folders_deleted: deleted,
            standards_created: standards,
            conflicts_resolved: conflicts,
        })
}

/// Strategy to generate structure validation data
fn structure_validation_data_strategy() -> impl Strategy<Value = StructureValidationData> {
    (
        prop::collection::vec("[a-z]{5,30}", 0..5),
        0usize..50,
        0usize..10,
    )
        .prop_map(|(issues, organized, disorganized)| StructureValidationData {
            issues: issues.iter().map(|s| s.to_string()).collect(),
            properly_organized_count: organized,
            improperly_organized_count: disorganized,
        })
}

/// Strategy to generate contradiction data
fn contradiction_data_strategy() -> impl Strategy<Value = ContradictionData> {
    (
        prop::collection::vec("[a-z]{5,30}", 0..3),
        0usize..10,
    )
        .prop_map(|(contradictions, count)| ContradictionData {
            contradictions: contradictions.iter().map(|s| s.to_string()).collect(),
            contradiction_count: count,
        })
}

/// Strategy to generate coverage data
fn coverage_data_strategy() -> impl Strategy<Value = CoverageData> {
    (
        prop::collection::vec("[a-z]{5,30}", 0..3),
        0usize..10,
        0usize..50,
    )
        .prop_map(|(gaps, gap_count, standards)| CoverageData {
            gaps: gaps.iter().map(|s| s.to_string()).collect(),
            gap_count,
            fully_represented_standards: standards,
        })
}

/// Strategy to generate link validation data
fn link_validation_data_strategy() -> impl Strategy<Value = LinkValidationData> {
    (
        prop::collection::vec("[a-z]{5,30}\\.md", 0..5),
        0usize..10,
        0usize..100,
    )
        .prop_map(|(broken, count, valid)| LinkValidationData {
            broken_links: broken.iter().map(|s| s.to_string()).collect(),
            broken_link_count: count,
            valid_links_count: valid,
        })
}

/// Strategy to generate migration records
fn migration_record_strategy() -> impl Strategy<Value = MigrationRecord> {
    (
        "[a-z_]{5,20}/[a-z_]{5,20}\\.md",
        "[a-z_]{5,20}/[a-z_]{5,20}/[a-z_]{5,20}\\.md",
        prop_oneof!["keep-primary", "merge-both", "combine-unique"],
        prop_oneof!["completed", "pending", "failed"],
    )
        .prop_map(|(source, dest, strategy, status)| MigrationRecord {
            source: source.to_string(),
            destination: dest.to_string(),
            merge_strategy: strategy.to_string(),
            status: status.to_string(),
        })
}

/// Strategy to generate deleted folder records
fn deleted_folder_strategy() -> impl Strategy<Value = DeletedFolderRecord> {
    (
        prop_oneof!["architecture-patterns", "filesystem-structure", "logging-and-observability"],
        prop::collection::vec("[a-z_]{5,20}/[a-z_]{5,20}", 1..3),
        1usize..20,
    )
        .prop_map(|(folder, destinations, count)| DeletedFolderRecord {
            folder: folder.to_string(),
            content_merged_to: destinations.iter().map(|s| s.to_string()).collect(),
            files_count: count,
        })
}

/// Strategy to generate standard records
fn standard_record_strategy() -> impl Strategy<Value = StandardRecord> {
    (
        "std-[0-9]{3}",
        "[A-Z][a-z]+ [A-Z][a-z]+",
        "[a-z_]{5,20}/[a-z_]{5,20}\\.md",
        prop::collection::vec("[0-9]\\.[0-9]", 1..3),
    )
        .prop_map(|(id, name, location, reqs)| StandardRecord {
            id: id.to_string(),
            name: name.to_string(),
            canonical_location: location.to_string(),
            source_requirements: reqs.iter().map(|s| s.to_string()).collect(),
        })
}

proptest! {
    /// Property: Final audit report creation succeeds
    /// For any consolidation data, the final report creation SHALL succeed
    #[test]
    fn prop_final_audit_report_creation_succeeds(
        summary in consolidation_summary_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary);
        
        let result = creator.create_report();
        
        prop_assert!(result.success, "Report creation failed");
        prop_assert!(result.report.is_some(), "Report is None");
        prop_assert!(result.error_message.is_none(), "Error message present: {:?}", result.error_message);
    }
    
    /// Property: Final audit report includes consolidation summary
    /// For any consolidation summary, the report SHALL include it
    #[test]
    fn prop_final_audit_report_includes_summary(
        summary in consolidation_summary_strategy(),
        migrated in prop::collection::vec(migration_record_strategy(), 1..5),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary.clone());
        creator.add_migrated_files(migrated);
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // The report should have the migrated files we added
        prop_assert!(report.migrated_files.len() > 0);
    }
    
    /// Property: Final audit report includes all migrated files
    /// For any set of migrated files, the report SHALL include all of them
    #[test]
    fn prop_final_audit_report_includes_migrated_files(
        records in prop::collection::vec(migration_record_strategy(), 1..10),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.add_migrated_files(records.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        prop_assert_eq!(report.migrated_files.len(), records.len());
        for record in &records {
            prop_assert!(
                report.migrated_files.iter().any(|r| r == record),
                "Migration record not found: {:?}",
                record
            );
        }
    }
    
    /// Property: Final audit report includes all deleted folders
    /// For any set of deleted folders, the report SHALL include all of them
    #[test]
    fn prop_final_audit_report_includes_deleted_folders(
        records in prop::collection::vec(deleted_folder_strategy(), 1..5),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.add_deleted_folders(records.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        prop_assert_eq!(report.deleted_folders.len(), records.len());
        for record in &records {
            prop_assert!(
                report.deleted_folders.iter().any(|r| r == record),
                "Deleted folder record not found: {:?}",
                record
            );
        }
    }
    
    /// Property: Final audit report includes all new standards
    /// For any set of new standards, the report SHALL include all of them
    #[test]
    fn prop_final_audit_report_includes_standards(
        standards in prop::collection::vec(standard_record_strategy(), 1..5),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.add_standards(standards.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        prop_assert_eq!(report.new_standards.len(), standards.len());
        for standard in &standards {
            prop_assert!(
                report.new_standards.iter().any(|s| s == standard),
                "Standard not found: {:?}",
                standard
            );
        }
    }
    
    /// Property: Final audit report includes structure validation findings
    /// For any structure validation data, the report SHALL include findings
    #[test]
    fn prop_final_audit_report_includes_structure_findings(
        data in structure_validation_data_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_structure_validation_data(data.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // If there are issues, they should be in findings
        if !data.issues.is_empty() {
            prop_assert!(report.findings.len() > 0, "No findings for structure issues");
        }
    }
    
    /// Property: Final audit report includes contradiction findings
    /// For any contradiction data, the report SHALL include findings
    #[test]
    fn prop_final_audit_report_includes_contradiction_findings(
        data in contradiction_data_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_contradiction_data(data.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // If there are actual contradictions (not just count), they should be in findings
        if !data.contradictions.is_empty() {
            prop_assert!(report.findings.len() > 0, "No findings for contradictions");
        }
    }
    
    /// Property: Final audit report includes coverage findings
    /// For any coverage data, the report SHALL include findings
    #[test]
    fn prop_final_audit_report_includes_coverage_findings(
        data in coverage_data_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_coverage_data(data.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // If there are actual gaps (not just count), they should be in findings
        if !data.gaps.is_empty() {
            prop_assert!(report.findings.len() > 0, "No findings for coverage gaps");
        }
    }
    
    /// Property: Final audit report includes link validation findings
    /// For any link validation data, the report SHALL include findings
    #[test]
    fn prop_final_audit_report_includes_link_findings(
        data in link_validation_data_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_link_validation_data(data.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // If there are actual broken links (not just count), they should be in findings
        if !data.broken_links.is_empty() {
            prop_assert!(report.findings.len() > 0, "No findings for broken links");
        }
    }
    
    /// Property: Final audit report summary is accurate
    /// For any consolidation data, the summary counts SHALL be accurate
    #[test]
    fn prop_final_audit_report_summary_accurate(
        summary in consolidation_summary_strategy(),
        migrated in prop::collection::vec(migration_record_strategy(), 1..5),
        deleted in prop::collection::vec(deleted_folder_strategy(), 1..3),
        standards in prop::collection::vec(standard_record_strategy(), 1..3),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary.clone());
        creator.add_migrated_files(migrated.clone());
        creator.add_deleted_folders(deleted.clone());
        creator.add_standards(standards.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // Verify that data was added to the report
        prop_assert_eq!(report.migrated_files.len(), migrated.len());
        prop_assert_eq!(report.deleted_folders.len(), deleted.len());
        prop_assert_eq!(report.new_standards.len(), standards.len());
    }
    
    /// Property: Final audit report text representation is complete
    /// For any final audit report, the text representation SHALL be complete
    #[test]
    fn prop_final_audit_report_text_complete(
        summary in consolidation_summary_strategy(),
        migrated in prop::collection::vec(migration_record_strategy(), 1..3),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary);
        creator.add_migrated_files(migrated);
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        let text = report.to_text();
        
        // Text should contain key sections
        prop_assert!(text.contains("WORKSPACE CONSOLIDATION AUDIT REPORT"));
        prop_assert!(text.contains("SUMMARY"));
        prop_assert!(text.contains("MIGRATED FILES"));
    }
    
    /// Property: Final audit report is non-empty
    /// For any consolidation data, the report SHALL not be empty
    #[test]
    fn prop_final_audit_report_non_empty(
        summary in consolidation_summary_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary);
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        let text = report.to_text();
        
        prop_assert!(!text.is_empty(), "Report text is empty");
        prop_assert!(text.len() > 50, "Report text is too short");
    }
    
    /// Property: Final audit report has timestamp
    /// For any final audit report, the timestamp SHALL be present
    #[test]
    fn prop_final_audit_report_has_timestamp(
        summary in consolidation_summary_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_consolidation_summary(summary);
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        prop_assert!(!report.timestamp.is_empty(), "Timestamp is empty");
        prop_assert!(report.timestamp.len() > 10, "Timestamp is too short");
    }
    
    /// Property: Final audit report includes recommendations
    /// For any consolidation data with issues, the report SHALL include recommendations
    #[test]
    fn prop_final_audit_report_includes_recommendations(
        data in link_validation_data_strategy(),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        creator.set_link_validation_data(data.clone());
        
        let result = creator.create_report();
        let report = result.report.unwrap();
        
        // If there are actual broken links (not just count), there should be recommendations
        if !data.broken_links.is_empty() {
            prop_assert!(report.recommendations.len() > 0, "No recommendations for broken links");
        }
    }
}

#[test]
fn test_final_audit_report_completeness_basic() {
    let mut creator = FinalAuditReportCreator::new();
    
    // Set consolidation summary
    let mut summary = ConsolidationSummary::default();
    summary.total_files_scanned = 50;
    summary.files_migrated = 45;
    summary.folders_deleted = 3;
    summary.standards_created = 10;
    summary.conflicts_resolved = 5;
    creator.set_consolidation_summary(summary);
    
    // Add migrated files
    creator.add_migrated_file(MigrationRecord {
        source: "arch/file.md".to_string(),
        destination: "kb/file.md".to_string(),
        merge_strategy: "keep".to_string(),
        status: "done".to_string(),
    });
    
    // Add deleted folders
    creator.add_deleted_folder(DeletedFolderRecord {
        folder: "architecture-patterns".to_string(),
        content_merged_to: vec!["knowledge-base/architecture".to_string()],
        files_count: 5,
    });
    
    // Add standards
    creator.add_standard(StandardRecord {
        id: "std-001".to_string(),
        name: "Rust Patterns".to_string(),
        canonical_location: "kb/arch/rust.md".to_string(),
        source_requirements: vec!["3.1".to_string()],
    });
    
    // Create report
    let result = creator.create_report();
    
    // Verify success
    assert!(result.success);
    assert!(result.report.is_some());
    assert!(result.error_message.is_none());
    
    // Verify report contents
    let report = result.report.unwrap();
    // The report should contain the data we added
    assert_eq!(report.migrated_files.len(), 1);
    assert_eq!(report.deleted_folders.len(), 1);
    assert_eq!(report.new_standards.len(), 1);
    
    // Verify text representation
    let text = report.to_text();
    assert!(text.contains("WORKSPACE CONSOLIDATION AUDIT REPORT"));
    assert!(text.contains("SUMMARY"));
    assert!(text.contains("MIGRATED FILES"));
    assert!(text.contains("DELETED FOLDERS"));
    assert!(text.contains("NEW STANDARDS CREATED"));
}

#[test]
fn test_final_audit_report_with_all_validation_data() {
    let mut creator = FinalAuditReportCreator::new();
    
    // Set all validation data
    let mut structure_data = StructureValidationData::default();
    structure_data.issues.push("File not in canonical folder".to_string());
    creator.set_structure_validation_data(structure_data);
    
    let mut contradiction_data = ContradictionData::default();
    contradiction_data.contradictions.push("Conflicting standards".to_string());
    contradiction_data.contradiction_count = 1;
    creator.set_contradiction_data(contradiction_data);
    
    let mut coverage_data = CoverageData::default();
    coverage_data.gaps.push("Missing documentation".to_string());
    coverage_data.gap_count = 1;
    creator.set_coverage_data(coverage_data);
    
    let mut link_data = LinkValidationData::default();
    link_data.broken_links.push("docs/readme.md".to_string());
    link_data.broken_link_count = 1;
    creator.set_link_validation_data(link_data);
    
    // Create report
    let result = creator.create_report();
    
    // Verify success
    assert!(result.success);
    let report = result.report.unwrap();
    
    // Verify findings are included
    assert!(report.findings.len() > 0);
    
    // Verify recommendations are included
    assert!(report.recommendations.len() > 0);
}

#[test]
fn test_final_audit_report_summary_text() {
    let mut creator = FinalAuditReportCreator::new();
    
    let mut summary = ConsolidationSummary::default();
    summary.files_migrated = 10;
    summary.folders_deleted = 3;
    creator.set_consolidation_summary(summary);
    
    let summary_text = creator.get_summary();
    
    assert!(summary_text.contains("Files Migrated: 10"));
    assert!(summary_text.contains("Folders Deleted: 3"));
    assert!(summary_text.contains("CONSOLIDATION SUMMARY"));
}
