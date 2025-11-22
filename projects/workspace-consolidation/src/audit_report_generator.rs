/// Audit Report Generator
/// Collects all audit findings and generates comprehensive reports
/// 
/// This module provides functionality to:
/// - Collect audit findings from various validators
/// - Organize findings by category
/// - Generate comprehensive audit reports
/// - Document consolidation results

use std::collections::HashMap;
use std::fmt;

/// Represents a single audit finding
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditFinding {
    pub category: FindingCategory,
    pub severity: Severity,
    pub description: String,
    pub location: String,
    pub recommendation: Option<String>,
}

/// Categories of audit findings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FindingCategory {
    StructuralIssue,
    Contradiction,
    CoverageGap,
    BrokenLink,
    OrphanedReference,
    Other,
}

impl fmt::Display for FindingCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FindingCategory::StructuralIssue => write!(f, "Structural Issue"),
            FindingCategory::Contradiction => write!(f, "Contradiction"),
            FindingCategory::CoverageGap => write!(f, "Coverage Gap"),
            FindingCategory::BrokenLink => write!(f, "Broken Link"),
            FindingCategory::OrphanedReference => write!(f, "Orphaned Reference"),
            FindingCategory::Other => write!(f, "Other"),
        }
    }
}

/// Severity levels for findings
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Low => write!(f, "Low"),
            Severity::Medium => write!(f, "Medium"),
            Severity::High => write!(f, "High"),
            Severity::Critical => write!(f, "Critical"),
        }
    }
}

/// Represents a migration record
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationRecord {
    pub source: String,
    pub destination: String,
    pub merge_strategy: String,
    pub status: String,
}

/// Represents a deleted folder record
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletedFolderRecord {
    pub folder: String,
    pub content_merged_to: Vec<String>,
    pub files_count: usize,
}

/// Represents a new standard created
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardRecord {
    pub id: String,
    pub name: String,
    pub canonical_location: String,
    pub source_requirements: Vec<String>,
}

/// Summary statistics for the audit
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditSummary {
    pub total_files_scanned: usize,
    pub files_migrated: usize,
    pub folders_deleted: usize,
    pub standards_created: usize,
    pub conflicts_resolved: usize,
    pub findings_count: usize,
    pub critical_findings: usize,
    pub high_findings: usize,
}

/// Comprehensive audit report
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditReport {
    pub timestamp: String,
    pub summary: AuditSummary,
    pub migrated_files: Vec<MigrationRecord>,
    pub deleted_folders: Vec<DeletedFolderRecord>,
    pub new_standards: Vec<StandardRecord>,
    pub findings: Vec<AuditFinding>,
    pub recommendations: Vec<String>,
}

impl AuditReport {
    /// Generate a formatted text representation of the audit report
    pub fn to_text(&self) -> String {
        let mut output = String::new();
        
        output.push_str("=== WORKSPACE CONSOLIDATION AUDIT REPORT ===\n\n");
        output.push_str(&format!("Timestamp: {}\n\n", self.timestamp));
        
        // Summary section
        output.push_str("## SUMMARY\n");
        output.push_str(&format!("Total Files Scanned: {}\n", self.summary.total_files_scanned));
        output.push_str(&format!("Files Migrated: {}\n", self.summary.files_migrated));
        output.push_str(&format!("Folders Deleted: {}\n", self.summary.folders_deleted));
        output.push_str(&format!("Standards Created: {}\n", self.summary.standards_created));
        output.push_str(&format!("Conflicts Resolved: {}\n", self.summary.conflicts_resolved));
        output.push_str(&format!("Total Findings: {}\n", self.summary.findings_count));
        output.push_str(&format!("Critical Findings: {}\n", self.summary.critical_findings));
        output.push_str(&format!("High Findings: {}\n\n", self.summary.high_findings));
        
        // Migrated files section
        if !self.migrated_files.is_empty() {
            output.push_str("## MIGRATED FILES\n");
            for record in &self.migrated_files {
                output.push_str(&format!("  {} -> {}\n", record.source, record.destination));
                output.push_str(&format!("    Strategy: {}\n", record.merge_strategy));
                output.push_str(&format!("    Status: {}\n", record.status));
            }
            output.push_str("\n");
        }
        
        // Deleted folders section
        if !self.deleted_folders.is_empty() {
            output.push_str("## DELETED FOLDERS\n");
            for record in &self.deleted_folders {
                output.push_str(&format!("  {}\n", record.folder));
                output.push_str(&format!("    Files: {}\n", record.files_count));
                output.push_str(&format!("    Content Merged To:\n"));
                for dest in &record.content_merged_to {
                    output.push_str(&format!("      - {}\n", dest));
                }
            }
            output.push_str("\n");
        }
        
        // New standards section
        if !self.new_standards.is_empty() {
            output.push_str("## NEW STANDARDS CREATED\n");
            for standard in &self.new_standards {
                output.push_str(&format!("  {} ({})\n", standard.name, standard.id));
                output.push_str(&format!("    Location: {}\n", standard.canonical_location));
                output.push_str(&format!("    Source Requirements: {}\n", standard.source_requirements.join(", ")));
            }
            output.push_str("\n");
        }
        
        // Findings section
        if !self.findings.is_empty() {
            output.push_str("## AUDIT FINDINGS\n");
            
            // Group findings by severity
            let mut by_severity: HashMap<Severity, Vec<&AuditFinding>> = HashMap::new();
            for finding in &self.findings {
                by_severity.entry(finding.severity).or_insert_with(Vec::new).push(finding);
            }
            
            // Sort severities in descending order
            let mut severities: Vec<_> = by_severity.keys().copied().collect();
            severities.sort_by(|a, b| b.cmp(a));
            
            for severity in severities {
                if let Some(findings) = by_severity.get(&severity) {
                    output.push_str(&format!("\n### {} Severity\n", severity));
                    for finding in findings {
                        output.push_str(&format!("  [{}] {}\n", finding.category, finding.description));
                        output.push_str(&format!("    Location: {}\n", finding.location));
                        if let Some(rec) = &finding.recommendation {
                            output.push_str(&format!("    Recommendation: {}\n", rec));
                        }
                    }
                }
            }
            output.push_str("\n");
        }
        
        // Recommendations section
        if !self.recommendations.is_empty() {
            output.push_str("## RECOMMENDATIONS\n");
            for (i, rec) in self.recommendations.iter().enumerate() {
                output.push_str(&format!("  {}. {}\n", i + 1, rec));
            }
            output.push_str("\n");
        }
        
        output.push_str("=== END OF REPORT ===\n");
        output
    }
}

/// Audit Report Generator
pub struct AuditReportGenerator {
    findings: Vec<AuditFinding>,
    migrated_files: Vec<MigrationRecord>,
    deleted_folders: Vec<DeletedFolderRecord>,
    new_standards: Vec<StandardRecord>,
    recommendations: Vec<String>,
}

impl AuditReportGenerator {
    /// Create a new audit report generator
    pub fn new() -> Self {
        AuditReportGenerator {
            findings: Vec::new(),
            migrated_files: Vec::new(),
            deleted_folders: Vec::new(),
            new_standards: Vec::new(),
            recommendations: Vec::new(),
        }
    }
    
    /// Add a finding to the report
    pub fn add_finding(&mut self, finding: AuditFinding) {
        self.findings.push(finding);
    }
    
    /// Add multiple findings
    pub fn add_findings(&mut self, findings: Vec<AuditFinding>) {
        self.findings.extend(findings);
    }
    
    /// Add a migration record
    pub fn add_migration_record(&mut self, record: MigrationRecord) {
        self.migrated_files.push(record);
    }
    
    /// Add multiple migration records
    pub fn add_migration_records(&mut self, records: Vec<MigrationRecord>) {
        self.migrated_files.extend(records);
    }
    
    /// Add a deleted folder record
    pub fn add_deleted_folder(&mut self, record: DeletedFolderRecord) {
        self.deleted_folders.push(record);
    }
    
    /// Add multiple deleted folder records
    pub fn add_deleted_folders(&mut self, records: Vec<DeletedFolderRecord>) {
        self.deleted_folders.extend(records);
    }
    
    /// Add a new standard
    pub fn add_standard(&mut self, standard: StandardRecord) {
        self.new_standards.push(standard);
    }
    
    /// Add multiple new standards
    pub fn add_standards(&mut self, standards: Vec<StandardRecord>) {
        self.new_standards.extend(standards);
    }
    
    /// Add a recommendation
    pub fn add_recommendation(&mut self, recommendation: String) {
        self.recommendations.push(recommendation);
    }
    
    /// Add multiple recommendations
    pub fn add_recommendations(&mut self, recommendations: Vec<String>) {
        self.recommendations.extend(recommendations);
    }
    
    /// Generate the audit report
    pub fn generate(&self) -> AuditReport {
        let critical_findings = self.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high_findings = self.findings.iter().filter(|f| f.severity == Severity::High).count();
        
        let summary = AuditSummary {
            total_files_scanned: 0, // Would be populated from actual scan
            files_migrated: self.migrated_files.len(),
            folders_deleted: self.deleted_folders.len(),
            standards_created: self.new_standards.len(),
            conflicts_resolved: 0, // Would be populated from conflict resolution
            findings_count: self.findings.len(),
            critical_findings,
            high_findings,
        };
        
        AuditReport {
            timestamp: chrono::Local::now().to_rfc3339(),
            summary,
            migrated_files: self.migrated_files.clone(),
            deleted_folders: self.deleted_folders.clone(),
            new_standards: self.new_standards.clone(),
            findings: self.findings.clone(),
            recommendations: self.recommendations.clone(),
        }
    }
}

impl Default for AuditReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_audit_report_generator_creation() {
        let generator = AuditReportGenerator::new();
        assert_eq!(generator.findings.len(), 0);
        assert_eq!(generator.migrated_files.len(), 0);
        assert_eq!(generator.deleted_folders.len(), 0);
        assert_eq!(generator.new_standards.len(), 0);
        assert_eq!(generator.recommendations.len(), 0);
    }
    
    #[test]
    fn test_add_finding() {
        let mut generator = AuditReportGenerator::new();
        let finding = AuditFinding {
            category: FindingCategory::BrokenLink,
            severity: Severity::High,
            description: "Broken link found".to_string(),
            location: "docs/readme.md".to_string(),
            recommendation: Some("Update link".to_string()),
        };
        
        generator.add_finding(finding.clone());
        assert_eq!(generator.findings.len(), 1);
        assert_eq!(generator.findings[0], finding);
    }
    
    #[test]
    fn test_add_migration_record() {
        let mut generator = AuditReportGenerator::new();
        let record = MigrationRecord {
            source: "architecture-patterns/rust/trait.md".to_string(),
            destination: "knowledge-base/architecture/rust/trait.md".to_string(),
            merge_strategy: "keep-primary".to_string(),
            status: "completed".to_string(),
        };
        
        generator.add_migration_record(record.clone());
        assert_eq!(generator.migrated_files.len(), 1);
        assert_eq!(generator.migrated_files[0], record);
    }
    
    #[test]
    fn test_generate_report() {
        let mut generator = AuditReportGenerator::new();
        
        generator.add_finding(AuditFinding {
            category: FindingCategory::BrokenLink,
            severity: Severity::High,
            description: "Broken link".to_string(),
            location: "docs/readme.md".to_string(),
            recommendation: None,
        });
        
        generator.add_migration_record(MigrationRecord {
            source: "arch/file.md".to_string(),
            destination: "kb/file.md".to_string(),
            merge_strategy: "keep".to_string(),
            status: "done".to_string(),
        });
        
        let report = generator.generate();
        assert_eq!(report.summary.files_migrated, 1);
        assert_eq!(report.summary.findings_count, 1);
        assert_eq!(report.summary.high_findings, 1);
    }
    
    #[test]
    fn test_report_to_text() {
        let mut generator = AuditReportGenerator::new();
        
        generator.add_finding(AuditFinding {
            category: FindingCategory::BrokenLink,
            severity: Severity::Critical,
            description: "Critical broken link".to_string(),
            location: "docs/readme.md".to_string(),
            recommendation: Some("Fix immediately".to_string()),
        });
        
        generator.add_recommendation("Review all links".to_string());
        
        let report = generator.generate();
        let text = report.to_text();
        
        assert!(text.contains("WORKSPACE CONSOLIDATION AUDIT REPORT"));
        assert!(text.contains("Critical Findings: 1"));
        assert!(text.contains("AUDIT FINDINGS"));
        assert!(text.contains("RECOMMENDATIONS"));
    }
}
