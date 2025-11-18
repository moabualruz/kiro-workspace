pub mod cache;
pub mod fallback;
pub mod loader;
pub mod parser;
pub mod types;
pub mod versioning;
pub mod watcher;

pub use cache::StandardsCache;
pub use fallback::FallbackProvider;
pub use loader::WorkspaceStandardsLoader;
pub use types::{CodingStandards, FolderStructures, NamingConventions, TemplateConventions};
pub use versioning::{
    ConflictDetector, ConflictResolver, ConflictSeverity, SemanticVersion, StandardsConflict,
    StandardsFileMetadata,
};
