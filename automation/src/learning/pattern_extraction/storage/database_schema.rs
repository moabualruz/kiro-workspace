//! Database schema for pattern storage
//!
//! This module defines the SQL schema for persisting patterns to a database.
//! It includes table definitions, indexes, and migration support.

/// SQL schema for patterns table
pub const PATTERNS_TABLE_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS patterns (
    id TEXT PRIMARY KEY,
    pattern_type TEXT NOT NULL,
    description TEXT NOT NULL,
    source_file TEXT NOT NULL,
    source_location_line INTEGER NOT NULL,
    source_location_column INTEGER NOT NULL,
    source_location_end_line INTEGER NOT NULL,
    source_location_end_column INTEGER NOT NULL,
    frequency INTEGER NOT NULL,
    confidence REAL NOT NULL,
    metadata TEXT NOT NULL,
    extracted_at TEXT NOT NULL,
    language TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
"#;

/// SQL schema for pattern history table
pub const PATTERN_HISTORY_TABLE_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS pattern_history (
    id TEXT PRIMARY KEY,
    pattern_id TEXT NOT NULL,
    pattern_type TEXT NOT NULL,
    description TEXT NOT NULL,
    source_file TEXT NOT NULL,
    source_location_line INTEGER NOT NULL,
    source_location_column INTEGER NOT NULL,
    source_location_end_line INTEGER NOT NULL,
    source_location_end_column INTEGER NOT NULL,
    frequency INTEGER NOT NULL,
    confidence REAL NOT NULL,
    metadata TEXT NOT NULL,
    extracted_at TEXT NOT NULL,
    language TEXT NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (pattern_id) REFERENCES patterns(id)
);
"#;

/// SQL schema for pattern type index
pub const PATTERN_TYPE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_patterns_type ON patterns(pattern_type);
"#;

/// SQL schema for confidence index
pub const CONFIDENCE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_patterns_confidence ON patterns(confidence);
"#;

/// SQL schema for date range index
pub const DATE_RANGE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_patterns_extracted_at ON patterns(extracted_at);
"#;

/// SQL schema for language index
pub const LANGUAGE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_patterns_language ON patterns(language);
"#;

/// SQL schema for source file index
pub const SOURCE_FILE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_patterns_source_file ON patterns(source_file);
"#;

/// SQL schema for pattern history index
pub const PATTERN_HISTORY_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_pattern_history_pattern_id ON pattern_history(pattern_id);
"#;

/// SQL schema for pattern history date index
pub const PATTERN_HISTORY_DATE_INDEX_SCHEMA: &str = r#"
CREATE INDEX IF NOT EXISTS idx_pattern_history_recorded_at ON pattern_history(recorded_at);
"#;

/// Get all schema creation statements
pub fn get_all_schemas() -> Vec<&'static str> {
    vec![
        PATTERNS_TABLE_SCHEMA,
        PATTERN_HISTORY_TABLE_SCHEMA,
        PATTERN_TYPE_INDEX_SCHEMA,
        CONFIDENCE_INDEX_SCHEMA,
        DATE_RANGE_INDEX_SCHEMA,
        LANGUAGE_INDEX_SCHEMA,
        SOURCE_FILE_INDEX_SCHEMA,
        PATTERN_HISTORY_INDEX_SCHEMA,
        PATTERN_HISTORY_DATE_INDEX_SCHEMA,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_constants_not_empty() {
        assert!(!PATTERNS_TABLE_SCHEMA.is_empty());
        assert!(!PATTERN_HISTORY_TABLE_SCHEMA.is_empty());
        assert!(!PATTERN_TYPE_INDEX_SCHEMA.is_empty());
        assert!(!CONFIDENCE_INDEX_SCHEMA.is_empty());
        assert!(!DATE_RANGE_INDEX_SCHEMA.is_empty());
    }

    #[test]
    fn test_get_all_schemas() {
        let schemas = get_all_schemas();
        assert_eq!(schemas.len(), 9);
        assert!(schemas.iter().all(|s| !s.is_empty()));
    }

    #[test]
    fn test_schema_contains_create_table() {
        assert!(PATTERNS_TABLE_SCHEMA.contains("CREATE TABLE"));
        assert!(PATTERN_HISTORY_TABLE_SCHEMA.contains("CREATE TABLE"));
    }

    #[test]
    fn test_schema_contains_indexes() {
        assert!(PATTERN_TYPE_INDEX_SCHEMA.contains("CREATE INDEX"));
        assert!(CONFIDENCE_INDEX_SCHEMA.contains("CREATE INDEX"));
        assert!(DATE_RANGE_INDEX_SCHEMA.contains("CREATE INDEX"));
    }

    #[test]
    fn test_schema_contains_foreign_key() {
        assert!(PATTERN_HISTORY_TABLE_SCHEMA.contains("FOREIGN KEY"));
    }
}
