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

