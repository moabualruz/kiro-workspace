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
