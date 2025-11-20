//! Generation Reporting
//!
//! Tracks document usage in generation reports and provides context summaries
//! in generated code comments.

use crate::document_management::{DocumentMetadata, GenerationContextSummary};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Document usage in generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentUsage {
    /// Document ID
    pub document_id: String,

    /// Document name
    pub document_name: String,

    /// Document type
    pub document_type: String,

    /// Whether document was successfully included
    pub included: bool,

    /// Number of times referenced in generated code
    pub reference_count: usize,

    /// Sections of generated code that used this document
    pub referenced_sections: Vec<String>,

    /// Error if document could not be included
    pub error: Option<String>,
}

impl DocumentUsage {
    /// Create new document usage
    pub fn new(metadata: &DocumentMetadata) -> Self {
        DocumentUsage {
            document_id: metadata.id.clone(),
            document_name: metadata.name.clone(),
            document_type: metadata.document_type.clone(),
            included: true,
            reference_count: 0,
            referenced_sections: Vec::new(),
            error: None,
        }
    }

    /// Create error usage
    pub fn error(metadata: &DocumentMetadata, error: String) -> Self {
        DocumentUsage {
            document_id: metadata.id.clone(),
            document_name: metadata.name.clone(),
            document_type: metadata.document_type.clone(),
            included: false,
            reference_count: 0,
            referenced_sections: Vec::new(),
            error: Some(error),
        }
    }

    /// Add reference to document
    pub fn add_reference(&mut self, section: String) {
        self.reference_count += 1;
        self.referenced_sections.push(section);
    }
}

/// Generation report with document context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationReport {
    /// Generation ID
    pub generation_id: String,

    /// Project ID
    pub project_id: String,

    /// Generation timestamp
    pub generated_at: String,

    /// Context summary
    pub context_summary: GenerationContextSummary,

    /// Document usage details
    pub document_usage: Vec<DocumentUsage>,

    /// Total files generated
    pub total_files_generated: usize,

    /// Files that included document context
    pub files_with_context: usize,

    /// Generation status
    pub status: GenerationStatus,

    /// Generation duration in milliseconds
    pub duration_ms: u64,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Generation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GenerationStatus {
    /// Generation succeeded
    Success,
    /// Generation succeeded with warnings
    SuccessWithWarnings,
    /// Generation failed
    Failed,
    /// Generation used fallback context
    FallbackUsed,
}

impl GenerationStatus {
    /// Get status description
    pub fn description(&self) -> &'static str {
        match self {
            GenerationStatus::Success => "Generation completed successfully",
            GenerationStatus::SuccessWithWarnings => "Generation completed with warnings",
            GenerationStatus::Failed => "Generation failed",
            GenerationStatus::FallbackUsed => "Generation used fallback context",
        }
    }
}

impl GenerationReport {
    /// Create new generation report
    pub fn new(project_id: String) -> Self {
        GenerationReport {
            generation_id: format!("gen-{}", uuid::Uuid::new_v4()),
            project_id,
            generated_at: chrono::Utc::now().to_rfc3339(),
            context_summary: GenerationContextSummary::new(),
            document_usage: Vec::new(),
            total_files_generated: 0,
            files_with_context: 0,
            status: GenerationStatus::Success,
            duration_ms: 0,
            metadata: HashMap::new(),
        }
    }

    /// Add document usage
    pub fn add_document_usage(&mut self, usage: DocumentUsage) {
        self.document_usage.push(usage);
    }

    /// Set context summary
    pub fn set_context_summary(&mut self, summary: GenerationContextSummary) {
        self.context_summary = summary;
    }

    /// Set generation status
    pub fn set_status(&mut self, status: GenerationStatus) {
        self.status = status;
    }

    /// Set generation duration
    pub fn set_duration(&mut self, duration_ms: u64) {
        self.duration_ms = duration_ms;
    }

    /// Add metadata
    pub fn add_metadata(&mut self, key: String, value: String) {
        self.metadata.insert(key, value);
    }

    /// Get summary statistics
    pub fn get_statistics(&self) -> GenerationStatistics {
        let included_count = self.document_usage.iter().filter(|u| u.included).count();
        let total_references: usize = self.document_usage.iter().map(|u| u.reference_count).sum();

        GenerationStatistics {
            total_documents: self.document_usage.len(),
            included_documents: included_count,
            failed_documents: self.document_usage.len() - included_count,
            total_references,
            files_generated: self.total_files_generated,
            files_with_context: self.files_with_context,
            context_coverage: if self.total_files_generated > 0 {
                (self.files_with_context as f64 / self.total_files_generated as f64) * 100.0
            } else {
                0.0
            },
        }
    }

    /// Generate report summary
    pub fn generate_summary(&self) -> String {
        let stats = self.get_statistics();

        format!(
            r#"# Generation Report

**Generation ID**: {}
**Project ID**: {}
**Generated At**: {}
**Status**: {}
**Duration**: {} ms

## Context Summary

- Total Documents: {}
- Available Documents: {}
- Failed Documents: {}
- Total Size: {} bytes
- Document Types: {}
- Used Fallback: {}

## Document Usage

- Total Documents: {}
- Included Documents: {}
- Failed Documents: {}
- Total References: {}

## Generation Statistics

- Files Generated: {}
- Files with Context: {}
- Context Coverage: {:.1}%

## Document Details

{}

## Recommendations

{}
"#,
            self.generation_id,
            self.project_id,
            self.generated_at,
            self.status.description(),
            self.duration_ms,
            self.context_summary.total_documents,
            self.context_summary.available_documents,
            self.context_summary.failed_documents,
            self.context_summary.total_size,
            self.context_summary.document_types.join(", "),
            self.context_summary.used_fallback,
            stats.total_documents,
            stats.included_documents,
            stats.failed_documents,
            stats.total_references,
            stats.files_generated,
            stats.files_with_context,
            stats.context_coverage,
            self.format_document_details(),
            self.generate_recommendations()
        )
    }

    /// Format document details
    fn format_document_details(&self) -> String {
        if self.document_usage.is_empty() {
            return "No documents used in generation.".to_string();
        }

        let mut details = String::new();
        for (idx, usage) in self.document_usage.iter().enumerate() {
            details.push_str(&format!("### Document {}: {}\n", idx + 1, usage.document_name));
            details.push_str(&format!("- Type: {}\n", usage.document_type));
            details.push_str(&format!("- Included: {}\n", usage.included));
            details.push_str(&format!("- References: {}\n", usage.reference_count));

            if !usage.referenced_sections.is_empty() {
                details.push_str("- Referenced Sections:\n");
                for section in &usage.referenced_sections {
                    details.push_str(&format!("  - {}\n", section));
                }
            }

            if let Some(error) = &usage.error {
                details.push_str(&format!("- Error: {}\n", error));
            }

            details.push('\n');
        }

        details
    }

    /// Generate recommendations
    fn generate_recommendations(&self) -> String {
        let stats = self.get_statistics();

        let mut recommendations = Vec::new();

        if stats.failed_documents > 0 {
            recommendations.push(format!(
                "- {} document(s) failed to include. Check document format and content.",
                stats.failed_documents
            ));
        }

        if stats.context_coverage < 50.0 && stats.total_documents > 0 {
            recommendations.push(
                "- Low context coverage. Consider adding more relevant documents.".to_string(),
            );
        }

        if self.context_summary.used_fallback {
            recommendations.push(
                "- Fallback context was used. Upload business documents for better results."
                    .to_string(),
            );
        }

        if recommendations.is_empty() {
            "- Generation completed successfully with good context coverage.".to_string()
        } else {
            recommendations.join("\n")
        }
    }
}

/// Generation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationStatistics {
    /// Total documents available
    pub total_documents: usize,

    /// Documents included in generation
    pub included_documents: usize,

    /// Documents that failed
    pub failed_documents: usize,

    /// Total document references in generated code
    pub total_references: usize,

    /// Total files generated
    pub files_generated: usize,

    /// Files that included document context
    pub files_with_context: usize,

    /// Context coverage percentage
    pub context_coverage: f64,
}

/// Code comment generator for document context
pub struct DocumentContextCommentGenerator;

impl DocumentContextCommentGenerator {
    /// Generate header comment for generated file
    pub fn generate_header_comment(report: &GenerationReport) -> String {
        let stats = report.get_statistics();

        format!(
            r#"/*
 * Generated Code with Document Context
 * 
 * Generation ID: {}
 * Generated At: {}
 * 
 * Context Information:
 * - Documents Used: {}/{}
 * - Context Coverage: {:.1}%
 * - Document Types: {}
 * 
 * This code was generated using the following business documents:
{}
 * 
 * For more details, see the generation report.
 */
"#,
            report.generation_id,
            report.generated_at,
            stats.included_documents,
            stats.total_documents,
            stats.context_coverage,
            report.context_summary.document_types.join(", "),
            Self::format_document_list(&report.document_usage)
        )
    }

    /// Format document list for comment
    fn format_document_list(usage_list: &[DocumentUsage]) -> String {
        let mut list = String::new();
        for usage in usage_list {
            if usage.included {
                list.push_str(&format!(
                    " * - {} ({}): {} references\n",
                    usage.document_name, usage.document_type, usage.reference_count
                ));
            }
        }
        list
    }

    /// Generate inline comment for document reference
    pub fn generate_inline_comment(document_name: &str, section: &str) -> String {
        format!(
            "// Based on: {} - {}",
            document_name, section
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_usage_creation() {
        let metadata = DocumentMetadata {
            id: "doc-1".to_string(),
            project_id: "proj-1".to_string(),
            name: "requirements.md".to_string(),
            document_type: "requirement".to_string(),
            mime_type: "text/markdown".to_string(),
            size: 1024,
            uploaded_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            uploaded_by: "user-1".to_string(),
            storage_reference: "ref-1".to_string(),
            checksum: "abc123".to_string(),
            description: None,
        };

        let usage = DocumentUsage::new(&metadata);

        assert_eq!(usage.document_id, "doc-1");
        assert_eq!(usage.document_name, "requirements.md");
        assert!(usage.included);
        assert_eq!(usage.reference_count, 0);
    }

    #[test]
    fn test_generation_report_creation() {
        let report = GenerationReport::new("proj-1".to_string());

        assert_eq!(report.project_id, "proj-1");
        assert_eq!(report.status, GenerationStatus::Success);
        assert_eq!(report.total_files_generated, 0);
    }

    #[test]
    fn test_generation_status_description() {
        assert_eq!(
            GenerationStatus::Success.description(),
            "Generation completed successfully"
        );
        assert_eq!(
            GenerationStatus::FallbackUsed.description(),
            "Generation used fallback context"
        );
    }

    #[test]
    fn test_generation_report_statistics() {
        let mut report = GenerationReport::new("proj-1".to_string());

        let metadata = DocumentMetadata {
            id: "doc-1".to_string(),
            project_id: "proj-1".to_string(),
            name: "requirements.md".to_string(),
            document_type: "requirement".to_string(),
            mime_type: "text/markdown".to_string(),
            size: 1024,
            uploaded_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            uploaded_by: "user-1".to_string(),
            storage_reference: "ref-1".to_string(),
            checksum: "abc123".to_string(),
            description: None,
        };

        let mut usage = DocumentUsage::new(&metadata);
        usage.add_reference("Section 1".to_string());
        usage.add_reference("Section 2".to_string());

        report.add_document_usage(usage);
        report.total_files_generated = 5;
        report.files_with_context = 3;

        let stats = report.get_statistics();

        assert_eq!(stats.total_documents, 1);
        assert_eq!(stats.included_documents, 1);
        assert_eq!(stats.total_references, 2);
        assert_eq!(stats.files_generated, 5);
        assert_eq!(stats.files_with_context, 3);
    }

    #[test]
    fn test_document_context_comment_generator() {
        let report = GenerationReport::new("proj-1".to_string());

        let header = DocumentContextCommentGenerator::generate_header_comment(&report);

        assert!(header.contains("Generated Code with Document Context"));
        assert!(header.contains(&report.generation_id));

        let inline = DocumentContextCommentGenerator::generate_inline_comment(
            "requirements.md",
            "Section 1",
        );

        assert!(inline.contains("requirements.md"));
        assert!(inline.contains("Section 1"));
    }
}
