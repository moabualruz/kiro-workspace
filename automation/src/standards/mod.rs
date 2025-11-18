pub mod loader;
pub mod cache;
pub mod watcher;
pub mod parser;
pub mod types;
pub mod fallback;
pub mod versioning;

pub use loader::WorkspaceStandardsLoader;
pub use cache::StandardsCache;
pub use types::{NamingConventions, FolderStructures, CodingStandards, TemplateConventions};
pub use fallback::FallbackProvider;
pub use versioning::{SemanticVersion, StandardsFileMetadata, StandardsConflict, ConflictDetector, ConflictResolver, ConflictSeverity};
