//! Pattern Extraction Module
//!
//! This module provides functionality to extract patterns from generated code across four dimensions:
//! - Naming patterns (conventions for identifiers)
//! - Architectural patterns (code structure and organization)
//! - Domain patterns (entity relationships and modeling)
//! - Code style patterns (formatting and conventions)

pub mod error_handling;
pub mod extractors;
pub mod fixtures;
pub mod m2_integration;
pub mod metadata_calculator;
pub mod models;
pub mod parsers;
pub mod pattern_extractor;
pub mod public_api;
pub mod query_interface;
pub mod storage;
pub mod test_utils;
pub mod traits;

pub use error_handling::{ErrorHandler, ErrorRecovery, LogEntry, LogLevel, PatternExtractionError, RecoveryStrategy};
pub use extractors::{DefaultArchitecturalPatternExtractor, DefaultDomainPatternExtractor, DefaultNamingPatternExtractor, DefaultCodeStylePatternExtractor};
pub use m2_integration::{M2PatternExtractionIntegration, M2IntegrationConfig, GeneratedFileInfo, GenerationWithPatternsResult};
pub use metadata_calculator::DefaultMetadataCalculator;
pub use models::{
    ArchitecturalPattern, ArchitecturalPatternType, Cardinality, CodeLocation, CodeStylePattern,
    DomainPattern, DomainPatternType, EntityRelationship, ExtractedPattern, IdentifierType,
    NamingConvention, NamingPattern, PatternType, RelationshipType, StylePatternType,
};
pub use pattern_extractor::{PatternExtractor, ExtractionConfig};
pub use public_api::PatternExtractionAPI;
pub use query_interface::{PatternQueryInterface, PatternStatistics};
pub use storage::InMemoryPatternStorage;
pub use traits::{
    ArchitecturalPatternExtractor, CodeParser, CodeStylePatternExtractor, DomainPatternExtractor,
    FormattingMetrics, MetadataCalculator, NamingPatternExtractor, PatternStorage,
};

#[cfg(test)]
pub use fixtures::*;
#[cfg(test)]
pub use test_utils::*;
