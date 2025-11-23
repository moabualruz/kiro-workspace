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

pub use public_api::PatternExtractionAPI;
pub use models::{ArchitecturalPattern, ArchitecturalPatternType};
pub use extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;
