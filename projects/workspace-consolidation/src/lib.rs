// Workspace Consolidation Library
// Provides file mapping, conflict resolution, content rewriting, link updating, migration execution, and migration planning

pub mod file_mapper;
pub mod conflict_resolver;
pub mod content_rewriter;
pub mod link_updater;
pub mod migration_executor;
pub mod migration_plan;
pub mod folder_deleter;
pub mod orphan_detector;
pub mod cleanup_executor;
pub mod steering_analyzer;
pub mod steering_updater;
pub mod steering_executor;
pub mod structure_validator;
pub mod contradiction_detector;
pub mod coverage_analyzer;
pub mod link_validator;
pub mod audit_report_generator;
pub mod final_audit_report;
pub mod extracted_topics_documenter;
pub mod research_findings_documenter;
pub mod file_mapping_documenter;
pub mod deleted_folders_documenter;
pub mod organizational_needs_documenter;

pub use file_mapper::{FileMapper, FileMappingResult};
pub use conflict_resolver::{ConflictResolver, ConflictResolution};
pub use content_rewriter::{ContentRewriter, RewriteResult};
pub use link_updater::{LinkUpdater, LinkUpdateResult};
pub use migration_executor::{MigrationExecutor, MigrationExecutionResult};
pub use migration_plan::{MigrationPlan, MigrationRecord};
pub use folder_deleter::{FolderDeleter, FolderDeletionResult};
pub use orphan_detector::{OrphanDetector, OrphanDetectionResult, OrphanedReference};
pub use cleanup_executor::{CleanupExecutor, CleanupExecutionResult};
pub use steering_analyzer::{SteeringAnalyzer, SteeringAnalysisResult, SteeringReference};
pub use steering_updater::{SteeringUpdater, SteeringUpdateResult, SteeringUpdate, UpdateType};
pub use steering_executor::{SteeringExecutor, SteeringExecutionResult};
pub use structure_validator::{StructureValidator, StructureValidationResult, StructuralIssue};
pub use contradiction_detector::{ContradictionDetector, ContradictionDetectionResult, Contradiction};
pub use coverage_analyzer::{CoverageAnalyzer, CoverageAnalysisResult, CoverageGap};
pub use link_validator::{LinkValidator, LinkValidationResult, BrokenLink};
pub use audit_report_generator::{
    AuditReportGenerator, AuditReport, AuditFinding, AuditSummary, FindingCategory, Severity,
    MigrationRecord as AuditMigrationRecord, DeletedFolderRecord, StandardRecord,
};
pub use final_audit_report::{
    FinalAuditReportCreator, FinalAuditReportResult, ConsolidationSummary,
    StructureValidationData, ContradictionData, CoverageData, LinkValidationData,
};
pub use extracted_topics_documenter::{
    ExtractedTopicsDocumenter, ExtractedTopic, ExtractedTopicsDocumentation,
    ExtractedTopicsDocumentationResult, SearchableIndex,
};
pub use research_findings_documenter::{
    ResearchFindingsDocumenter, ResearchFinding, ResearchFindingsDocumentation,
    ResearchFindingsDocumentationResult, ReferenceGuide,
};
pub use file_mapping_documenter::{
    FileMappingDocumenter, FileMigrationRecord, FileMappingDocumentation,
    FileMappingDocumentationResult, MigrationSummary, ConsolidationDecisions,
    ConsolidationDecision,
};
pub use deleted_folders_documenter::{
    DeletedFoldersDocumenter, DeletedFolderRecord as DeletedFolderRecordDoc, DeletedFoldersDocumentation,
    DeletedFoldersDocumentationResult, ConsolidationSummary as DeletedFoldersConsolidationSummary,
};
pub use organizational_needs_documenter::{
    OrganizationalNeedsDocumenter, OrganizationalNeed, NeedCategory, Priority,
    OrganizationalNeedsDocumentation, OrganizationalNeedsDocumentationResult, NeedsSummary,
};
