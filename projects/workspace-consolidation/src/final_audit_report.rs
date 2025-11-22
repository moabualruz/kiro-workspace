/// Final Audit Report Creator
/// Consolidates all audit data and creates the final comprehensive report
/// 
/// This module provides functionality to:
/// - Collect data from all validators and analyzers
/// - Document migrated files with sources and destinations
/// - List deleted folders and merged content
/// - Record new standards created
/// - Report consistency findings
/// - Generate final audit report

use crate::audit_report_generator::{
    AuditReportGenerator, AuditFinding, FindingCategory, Severity,
    MigrationRecord, DeletedFolderRecord, StandardRecord, AuditReport,
};

/// Result of final audit report creation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalAuditReportResult {
    pub success: bool,
    pub report: Option<AuditReport>,
    pub error_message: Option<String>,
}

/// Data collected from structure validation
#[derive(Debug, Clone, Default)]
pub struct StructureValidationData {
    pub issues: Vec<String>,
    pub properly_organized_count: usize,
    pub improperly_organized_count: usize,
}

/// Data collected from contradiction detection
#[derive(Debug, Clone, Default)]
pub struct ContradictionData {
    pub contradictions: Vec<String>,
    pub contradiction_count: usize,
}

/// Data collected from coverage analysis
#[derive(Debug, Clone, Default)]
pub struct CoverageData {
    pub gaps: Vec<String>,
    pub gap_count: usize,
    pub fully_represented_standards: usize,
}

/// Data collected from link validation
#[derive(Debug, Clone, Default)]
pub struct LinkValidationData {
    pub broken_links: Vec<String>,
    pub broken_link_count: usize,
    pub valid_links_count: usize,
}

/// Consolidation summary data
#[derive(Debug, Clone, Default)]
pub struct ConsolidationSummary {
    pub total_files_scanned: usize,
    pub files_migrated: usize,
    pub folders_deleted: usize,
    pub standards_created: usize,
    pub conflicts_resolved: usize,
}

/// Final Audit Report Creator
pub struct FinalAuditReportCreator {
    consolidation_summary: ConsolidationSummary,
    migrated_files: Vec<MigrationRecord>,
    deleted_folders: Vec<DeletedFolderRecord>,
    new_standards: Vec<StandardRecord>,
    structure_validation_data: StructureValidationData,
    contradiction_data: ContradictionData,
    coverage_data: CoverageData,
    link_validation_data: LinkValidationData,
}

impl FinalAuditReportCreator {
    /// Create a new final audit report creator
    pub fn new() -> Self {
        FinalAuditReportCreator {
            consolidation_summary: ConsolidationSummary::default(),
            migrated_files: Vec::new(),
            deleted_folders: Vec::new(),
            new_standards: Vec::new(),
            structure_validation_data: StructureValidationData::default(),
            contradiction_data: ContradictionData::default(),
            coverage_data: CoverageData::default(),
            link_validation_data: LinkValidationData::default(),
        }
    }
    
    /// Set consolidation summary
    pub fn set_consolidation_summary(&mut self, summary: ConsolidationSummary) {
        self.consolidation_summary = summary;
    }
    
    /// Add migrated file record
    pub fn add_migrated_file(&mut self, record: MigrationRecord) {
        self.migrated_files.push(record);
    }
    
    /// Add multiple migrated files
    pub fn add_migrated_files(&mut self, records: Vec<MigrationRecord>) {
        self.migrated_files.extend(records);
    }
    
    /// Add deleted folder record
    pub fn add_deleted_folder(&mut self, record: DeletedFolderRecord) {
        self.deleted_folders.push(record);
    }
    
    /// Add multiple deleted folders
    pub fn add_deleted_folders(&mut self, records: Vec<DeletedFolderRecord>) {
        self.deleted_folders.extend(records);
    }
    
    /// Add new standard
    pub fn add_standard(&mut self, standard: StandardRecord) {
        self.new_standards.push(standard);
    }
    
    /// Add multiple standards
    pub fn add_standards(&mut self, standards: Vec<StandardRecord>) {
        self.new_standards.extend(standards);
    }
    
    /// Set structure validation data
    pub fn set_structure_validation_data(&mut self, data: StructureValidationData) {
        self.structure_validation_data = data;
    }
    
    /// Set contradiction data
    pub fn set_contradiction_data(&mut self, data: ContradictionData) {
        self.contradiction_data = data;
    }
    
    /// Set coverage data
    pub fn set_coverage_data(&mut self, data: CoverageData) {
        self.coverage_data = data;
    }
    
    /// Set link validation data
    pub fn set_link_validation_data(&mut self, data: LinkValidationData) {
        self.link_validation_data = data;
    }
    
    /// Create the final audit report
    pub fn create_report(&self) -> FinalAuditReportResult {
        let mut generator = AuditReportGenerator::new();
        
        // Add findings from structure validation
        for issue in &self.structure_validation_data.issues {
            generator.add_finding(AuditFinding {
                category: FindingCategory::StructuralIssue,
                severity: Severity::High,
                description: issue.clone(),
                location: "canonical-folders".to_string(),
                recommendation: Some("Review folder organization".to_string()),
            });
        }
        
        // Add findings from contradiction detection
        for contradiction in &self.contradiction_data.contradictions {
            generator.add_finding(AuditFinding {
                category: FindingCategory::Contradiction,
                severity: Severity::High,
                description: contradiction.clone(),
                location: "standards".to_string(),
                recommendation: Some("Resolve contradictory standards".to_string()),
            });
        }
        
        // Add findings from coverage analysis
        for gap in &self.coverage_data.gaps {
            generator.add_finding(AuditFinding {
                category: FindingCategory::CoverageGap,
                severity: Severity::Medium,
                description: gap.clone(),
                location: "standards-coverage".to_string(),
                recommendation: Some("Add missing standard documentation".to_string()),
            });
        }
        
        // Add findings from link validation
        for broken_link in &self.link_validation_data.broken_links {
            generator.add_finding(AuditFinding {
                category: FindingCategory::BrokenLink,
                severity: Severity::High,
                description: format!("Broken link: {}", broken_link),
                location: broken_link.clone(),
                recommendation: Some("Update or remove broken link".to_string()),
            });
        }
        
        // Add migration records
        generator.add_migration_records(self.migrated_files.clone());
        
        // Add deleted folders
        generator.add_deleted_folders(self.deleted_folders.clone());
        
        // Add new standards
        generator.add_standards(self.new_standards.clone());
        
        // Add recommendations based on findings
        let mut recommendations = Vec::new();
        
        if !self.structure_validation_data.issues.is_empty() {
            recommendations.push(
                format!("Review and fix {} structural issues in canonical folders",
                    self.structure_validation_data.issues.len())
            );
        }
        
        if !self.contradiction_data.contradictions.is_empty() {
            recommendations.push(
                format!("Resolve {} contradictory standards",
                    self.contradiction_data.contradiction_count)
            );
        }
        
        if !self.coverage_data.gaps.is_empty() {
            recommendations.push(
                format!("Address {} coverage gaps in standards documentation",
                    self.coverage_data.gap_count)
            );
        }
        
        if !self.link_validation_data.broken_links.is_empty() {
            recommendations.push(
                format!("Fix {} broken links in consolidated workspace",
                    self.link_validation_data.broken_link_count)
            );
        }
        
        if self.link_validation_data.broken_link_count == 0 && 
           self.contradiction_data.contradiction_count == 0 &&
           self.structure_validation_data.issues.is_empty() {
            recommendations.push("Consolidation completed successfully with no critical issues".to_string());
        }
        
        generator.add_recommendations(recommendations);
        
        let report = generator.generate();
        
        FinalAuditReportResult {
            success: true,
            report: Some(report),
            error_message: None,
        }
    }
    
    /// Get a summary of the audit data
    pub fn get_summary(&self) -> String {
        let mut summary = String::new();
        
        summary.push_str("=== CONSOLIDATION SUMMARY ===\n");
        summary.push_str(&format!("Total Files Scanned: {}\n", self.consolidation_summary.total_files_scanned));
        summary.push_str(&format!("Files Migrated: {}\n", self.consolidation_summary.files_migrated));
        summary.push_str(&format!("Folders Deleted: {}\n", self.consolidation_summary.folders_deleted));
        summary.push_str(&format!("Standards Created: {}\n", self.consolidation_summary.standards_created));
        summary.push_str(&format!("Conflicts Resolved: {}\n\n", self.consolidation_summary.conflicts_resolved));
        
        summary.push_str("=== VALIDATION RESULTS ===\n");
        summary.push_str(&format!("Structural Issues: {}\n", self.structure_validation_data.issues.len()));
        summary.push_str(&format!("Contradictions Found: {}\n", self.contradiction_data.contradiction_count));
        summary.push_str(&format!("Coverage Gaps: {}\n", self.coverage_data.gap_count));
        summary.push_str(&format!("Broken Links: {}\n", self.link_validation_data.broken_link_count));
        
        summary
    }
}

impl Default for FinalAuditReportCreator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_final_audit_report_creator_creation() {
        let creator = FinalAuditReportCreator::new();
        assert_eq!(creator.migrated_files.len(), 0);
        assert_eq!(creator.deleted_folders.len(), 0);
        assert_eq!(creator.new_standards.len(), 0);
    }
    
    #[test]
    fn test_add_migrated_file() {
        let mut creator = FinalAuditReportCreator::new();
        let record = MigrationRecord {
            source: "arch/file.md".to_string(),
            destination: "kb/file.md".to_string(),
            merge_strategy: "keep".to_string(),
            status: "done".to_string(),
        };
        
        creator.add_migrated_file(record.clone());
        assert_eq!(creator.migrated_files.len(), 1);
        assert_eq!(creator.migrated_files[0], record);
    }
    
    #[test]
    fn test_add_deleted_folder() {
        let mut creator = FinalAuditReportCreator::new();
        let record = DeletedFolderRecord {
            folder: "architecture-patterns".to_string(),
            content_merged_to: vec!["knowledge-base/architecture".to_string()],
            files_count: 5,
        };
        
        creator.add_deleted_folder(record.clone());
        assert_eq!(creator.deleted_folders.len(), 1);
        assert_eq!(creator.deleted_folders[0], record);
    }
    
    #[test]
    fn test_add_standard() {
        let mut creator = FinalAuditReportCreator::new();
        let standard = StandardRecord {
            id: "std-001".to_string(),
            name: "Rust Trait Patterns".to_string(),
            canonical_location: "knowledge-base/architecture/rust/traits.md".to_string(),
            source_requirements: vec!["3.1".to_string(), "3.2".to_string()],
        };
        
        creator.add_standard(standard.clone());
        assert_eq!(creator.new_standards.len(), 1);
        assert_eq!(creator.new_standards[0], standard);
    }
    
    #[test]
    fn test_create_report_with_no_issues() {
        let creator = FinalAuditReportCreator::new();
        let result = creator.create_report();
        
        assert!(result.success);
        assert!(result.report.is_some());
        assert!(result.error_message.is_none());
        
        let report = result.report.unwrap();
        assert_eq!(report.summary.files_migrated, 0);
        assert_eq!(report.summary.findings_count, 0);
    }
    
    #[test]
    fn test_create_report_with_findings() {
        let mut creator = FinalAuditReportCreator::new();
        
        let mut structure_data = StructureValidationData::default();
        structure_data.issues.push("File not in canonical folder".to_string());
        creator.set_structure_validation_data(structure_data);
        
        let mut link_data = LinkValidationData::default();
        link_data.broken_links.push("docs/readme.md".to_string());
        link_data.broken_link_count = 1;
        creator.set_link_validation_data(link_data);
        
        let result = creator.create_report();
        
        assert!(result.success);
        let report = result.report.unwrap();
        assert!(report.summary.findings_count > 0);
    }
    
    #[test]
    fn test_get_summary() {
        let mut creator = FinalAuditReportCreator::new();
        
        let mut summary = ConsolidationSummary::default();
        summary.files_migrated = 10;
        summary.folders_deleted = 3;
        creator.set_consolidation_summary(summary);
        
        let summary_text = creator.get_summary();
        assert!(summary_text.contains("Files Migrated: 10"));
        assert!(summary_text.contains("Folders Deleted: 3"));
    }
}
