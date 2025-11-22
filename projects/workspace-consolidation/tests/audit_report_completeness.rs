/// Property-Based Test: Audit Report Completeness
/// 
/// **Feature: workspace-consolidation, Property 20: Audit Report Completeness**
/// 
/// Property: *For any* consolidation execution, the audit report SHALL document:
/// migrated files, deleted folders, new standards created, consistency findings,
/// and remaining issues.
/// 
/// **Validates: Requirements 6.5**

use proptest::prelude::*;
use workspace_consolidation::{
    AuditReportGenerator, AuditFinding, FindingCategory, Severity,
    FinalAuditReportCreator,
    audit_report_generator::{MigrationRecord, DeletedFolderRecord, StandardRecord},
};

/// Strategy to generate migration records
fn migration_record_strategy() -> impl Strategy<Value = MigrationRecord> {
    (
        "architecture-patterns/.*\\.md",
        "knowledge-base/.*\\.md",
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
        prop::collection::vec("knowledge-base/.*", 1..3),
        1usize..10,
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
        "knowledge-base/.*\\.md",
        prop::collection::vec("[0-9]\\.[0-9]", 1..3),
    )
        .prop_map(|(id, name, location, reqs)| StandardRecord {
            id: id.to_string(),
            name: name.to_string(),
            canonical_location: location.to_string(),
            source_requirements: reqs.iter().map(|s| s.to_string()).collect(),
        })
}

/// Strategy to generate audit findings
fn audit_finding_strategy() -> impl Strategy<Value = AuditFinding> {
    (
        prop_oneof![
            Just(FindingCategory::StructuralIssue),
            Just(FindingCategory::Contradiction),
            Just(FindingCategory::CoverageGap),
            Just(FindingCategory::BrokenLink),
        ],
        prop_oneof![
            Just(Severity::Low),
            Just(Severity::Medium),
            Just(Severity::High),
            Just(Severity::Critical),
        ],
        "[a-z]{5,20}",
        "[a-z]{3,10}\\.md",
        prop_oneof![Just(Some("recommendation".to_string())), Just(None)],
    )
        .prop_map(|(category, severity, desc, loc, rec)| AuditFinding {
            category,
            severity,
            description: desc.to_string(),
            location: loc.to_string(),
            recommendation: rec,
        })
}

proptest! {
    /// Property: Audit report documents all migrated files
    /// For any set of migrated files, the audit report SHALL include all of them
    #[test]
    fn prop_audit_report_includes_all_migrated_files(
        records in prop::collection::vec(migration_record_strategy(), 1..10)
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_migration_records(records.clone());
        
        let report = generator.generate();
        
        // All migrated files should be in the report
        prop_assert_eq!(report.migrated_files.len(), records.len());
        
        // Each record should be present
        for record in &records {
            prop_assert!(
                report.migrated_files.iter().any(|r| r == record),
                "Migration record not found in report: {:?}",
                record
            );
        }
    }
    
    /// Property: Audit report documents all deleted folders
    /// For any set of deleted folders, the audit report SHALL include all of them
    #[test]
    fn prop_audit_report_includes_all_deleted_folders(
        records in prop::collection::vec(deleted_folder_strategy(), 1..5)
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_deleted_folders(records.clone());
        
        let report = generator.generate();
        
        // All deleted folders should be in the report
        prop_assert_eq!(report.deleted_folders.len(), records.len());
        
        // Each record should be present
        for record in &records {
            prop_assert!(
                report.deleted_folders.iter().any(|r| r == record),
                "Deleted folder record not found in report: {:?}",
                record
            );
        }
    }
    
    /// Property: Audit report documents all new standards
    /// For any set of new standards, the audit report SHALL include all of them
    #[test]
    fn prop_audit_report_includes_all_new_standards(
        standards in prop::collection::vec(standard_record_strategy(), 1..5)
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_standards(standards.clone());
        
        let report = generator.generate();
        
        // All standards should be in the report
        prop_assert_eq!(report.new_standards.len(), standards.len());
        
        // Each standard should be present
        for standard in &standards {
            prop_assert!(
                report.new_standards.iter().any(|s| s == standard),
                "Standard not found in report: {:?}",
                standard
            );
        }
    }
    
    /// Property: Audit report documents all findings
    /// For any set of findings, the audit report SHALL include all of them
    #[test]
    fn prop_audit_report_includes_all_findings(
        findings in prop::collection::vec(audit_finding_strategy(), 1..10)
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_findings(findings.clone());
        
        let report = generator.generate();
        
        // All findings should be in the report
        prop_assert_eq!(report.findings.len(), findings.len());
        
        // Each finding should be present
        for finding in &findings {
            prop_assert!(
                report.findings.iter().any(|f| f == finding),
                "Finding not found in report: {:?}",
                finding
            );
        }
    }
    
    /// Property: Audit report summary counts are accurate
    /// For any set of audit data, the summary counts SHALL match the actual data
    #[test]
    fn prop_audit_report_summary_counts_accurate(
        migrated in prop::collection::vec(migration_record_strategy(), 0..5),
        deleted in prop::collection::vec(deleted_folder_strategy(), 0..3),
        standards in prop::collection::vec(standard_record_strategy(), 0..3),
        findings in prop::collection::vec(audit_finding_strategy(), 0..5),
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_migration_records(migrated.clone());
        generator.add_deleted_folders(deleted.clone());
        generator.add_standards(standards.clone());
        generator.add_findings(findings.clone());
        
        let report = generator.generate();
        
        // Summary counts should match actual data
        prop_assert_eq!(report.summary.files_migrated, migrated.len());
        prop_assert_eq!(report.summary.folders_deleted, deleted.len());
        prop_assert_eq!(report.summary.standards_created, standards.len());
        prop_assert_eq!(report.summary.findings_count, findings.len());
    }
    
    /// Property: Audit report severity counts are accurate
    /// For any set of findings with different severities, the counts SHALL be correct
    #[test]
    fn prop_audit_report_severity_counts_accurate(
        findings in prop::collection::vec(audit_finding_strategy(), 1..10)
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_findings(findings.clone());
        
        let report = generator.generate();
        
        // Count critical and high findings
        let critical_count = findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high_count = findings.iter().filter(|f| f.severity == Severity::High).count();
        
        // Summary should match
        prop_assert_eq!(report.summary.critical_findings, critical_count);
        prop_assert_eq!(report.summary.high_findings, high_count);
    }
    
    /// Property: Final audit report includes all data from creator
    /// For any consolidation data, the final report SHALL include all of it
    #[test]
    fn prop_final_audit_report_includes_all_data(
        migrated in prop::collection::vec(migration_record_strategy(), 1..5),
        deleted in prop::collection::vec(deleted_folder_strategy(), 1..3),
        standards in prop::collection::vec(standard_record_strategy(), 1..3),
    ) {
        let mut creator = FinalAuditReportCreator::new();
        
        creator.add_migrated_files(migrated.clone());
        creator.add_deleted_folders(deleted.clone());
        creator.add_standards(standards.clone());
        
        let result = creator.create_report();
        
        prop_assert!(result.success);
        prop_assert!(result.report.is_some());
        
        let report = result.report.unwrap();
        
        // All data should be in the report
        prop_assert_eq!(report.migrated_files.len(), migrated.len());
        prop_assert_eq!(report.deleted_folders.len(), deleted.len());
        prop_assert_eq!(report.new_standards.len(), standards.len());
    }
    
    /// Property: Audit report text representation is complete
    /// For any audit report, the text representation SHALL contain all key sections
    #[test]
    fn prop_audit_report_text_contains_all_sections(
        migrated in prop::collection::vec(migration_record_strategy(), 1..3),
        deleted in prop::collection::vec(deleted_folder_strategy(), 1..2),
        standards in prop::collection::vec(standard_record_strategy(), 1..2),
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_migration_records(migrated);
        generator.add_deleted_folders(deleted);
        generator.add_standards(standards);
        generator.add_recommendation("Test recommendation".to_string());
        
        let report = generator.generate();
        let text = report.to_text();
        
        // Text should contain all key sections
        prop_assert!(text.contains("WORKSPACE CONSOLIDATION AUDIT REPORT"));
        prop_assert!(text.contains("SUMMARY"));
        prop_assert!(text.contains("MIGRATED FILES"));
        prop_assert!(text.contains("DELETED FOLDERS"));
        prop_assert!(text.contains("NEW STANDARDS CREATED"));
        prop_assert!(text.contains("RECOMMENDATIONS"));
    }
    
    /// Property: Audit report is non-empty when data is provided
    /// For any non-empty audit data, the report SHALL not be empty
    #[test]
    fn prop_audit_report_non_empty_with_data(
        migrated in prop::collection::vec(migration_record_strategy(), 1..5),
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_migration_records(migrated);
        
        let report = generator.generate();
        let text = report.to_text();
        
        // Report should not be empty
        prop_assert!(!text.is_empty());
        prop_assert!(text.len() > 100);
    }
    
    /// Property: Audit report timestamp is present
    /// For any generated report, the timestamp SHALL be present and non-empty
    #[test]
    fn prop_audit_report_has_timestamp(
        migrated in prop::collection::vec(migration_record_strategy(), 1..3),
    ) {
        let mut generator = AuditReportGenerator::new();
        generator.add_migration_records(migrated);
        
        let report = generator.generate();
        
        // Timestamp should be present and non-empty
        prop_assert!(!report.timestamp.is_empty());
        prop_assert!(report.timestamp.len() > 10);
    }
}

#[test]
fn test_audit_report_completeness_basic() {
    let mut generator = AuditReportGenerator::new();
    
    // Add various data
    generator.add_migration_record(MigrationRecord {
        source: "arch/file.md".to_string(),
        destination: "kb/file.md".to_string(),
        merge_strategy: "keep".to_string(),
        status: "done".to_string(),
    });
    
    generator.add_deleted_folder(DeletedFolderRecord {
        folder: "architecture-patterns".to_string(),
        content_merged_to: vec!["knowledge-base/architecture".to_string()],
        files_count: 5,
    });
    
    generator.add_standard(StandardRecord {
        id: "std-001".to_string(),
        name: "Rust Patterns".to_string(),
        canonical_location: "kb/arch/rust.md".to_string(),
        source_requirements: vec!["3.1".to_string()],
    });
    
    generator.add_finding(AuditFinding {
        category: FindingCategory::BrokenLink,
        severity: Severity::High,
        description: "Broken link found".to_string(),
        location: "docs/readme.md".to_string(),
        recommendation: Some("Fix link".to_string()),
    });
    
    generator.add_recommendation("Review all links".to_string());
    
    let report = generator.generate();
    
    // Verify completeness
    assert_eq!(report.migrated_files.len(), 1);
    assert_eq!(report.deleted_folders.len(), 1);
    assert_eq!(report.new_standards.len(), 1);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.recommendations.len(), 1);
    
    // Verify text representation
    let text = report.to_text();
    assert!(text.contains("WORKSPACE CONSOLIDATION AUDIT REPORT"));
    assert!(text.contains("MIGRATED FILES"));
    assert!(text.contains("DELETED FOLDERS"));
    assert!(text.contains("NEW STANDARDS CREATED"));
    assert!(text.contains("AUDIT FINDINGS"));
    assert!(text.contains("RECOMMENDATIONS"));
}
