//! Pattern storage and persistence
//!
//! This module contains concrete implementations of pattern storage.
//! The PatternStorage trait is defined in the traits module.

pub mod database_schema;
pub mod pattern_storage;
pub mod persistence;
pub mod query_operations;

pub use database_schema::{
    get_all_schemas, CONFIDENCE_INDEX_SCHEMA, DATE_RANGE_INDEX_SCHEMA, LANGUAGE_INDEX_SCHEMA,
    PATTERNS_TABLE_SCHEMA, PATTERN_HISTORY_INDEX_SCHEMA, PATTERN_HISTORY_TABLE_SCHEMA,
    PATTERN_TYPE_INDEX_SCHEMA, SOURCE_FILE_INDEX_SCHEMA,
};
pub use pattern_storage::InMemoryPatternStorage;
pub use persistence::PatternPersistenceManager;
pub use query_operations::{PatternQuery, QueryExecutor};
