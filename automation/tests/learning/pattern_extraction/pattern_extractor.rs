#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_pattern_extractor_creation() {
        let extractor = create_test_pattern_extractor().await;
        assert_eq!(extractor.config.parallel_extraction, true);
        assert_eq!(extractor.config.max_concurrent_extractions, 4);
    }

    #[tokio::test]
    async fn test_extract_from_file_basic() {
        let extractor = create_test_pattern_extractor().await;
        let code = r#"
            class User {
                name: string;
                email: string;
            }
        "#;

        let result = extractor
            .extract_from_file(code, "typescript", "test.ts")
            .await;

        assert!(result.is_ok());
        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
    }

    #[tokio::test]
    async fn test_extract_from_files_parallel() {
        let extractor = create_test_pattern_extractor().await;
        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
            ),
            (
                "class Product { title: string; }".to_string(),
                "typescript".to_string(),
                "product.ts".to_string(),
            ),
        ];

        let result = extractor.extract_from_files(files).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cache_operations() {
        let extractor = create_test_pattern_extractor().await;

        let (entries_before, _) = extractor.get_cache_stats().await;
        assert_eq!(entries_before, 0);

        extractor.clear_cache().await;

        let (entries_after, _) = extractor.get_cache_stats().await;
        assert_eq!(entries_after, 0);
    }

    #[tokio::test]
    async fn test_compute_code_hash() {
        let code1 = "class User { name: string; }";
        let code2 = "class User { name: string; }";
        let code3 = "class Product { title: string; }";

        let hash1 = PatternExtractor::compute_code_hash(code1);
        let hash2 = PatternExtractor::compute_code_hash(code2);
        let hash3 = PatternExtractor::compute_code_hash(code3);

        assert_eq!(hash1, hash2); // Same code should have same hash
        assert_ne!(hash1, hash3); // Different code should have different hash
    }

    #[tokio::test]
    async fn test_incremental_extraction_no_changes() {
        let extractor = create_test_pattern_extractor().await;
        let last_extraction_time = Some(1000u64);

        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
                Some(500u64), // Modified before last extraction
            ),
        ];

        let result = extractor
            .extract_incremental(files, last_extraction_time)
            .await;

        assert!(result.is_ok());
        // Should return empty since file wasn't modified
        assert_eq!(result.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_incremental_extraction_with_changes() {
        let extractor = create_test_pattern_extractor().await;
        let last_extraction_time = Some(1000u64);

        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
                Some(2000u64), // Modified after last extraction
            ),
        ];

        let result = extractor
            .extract_incremental(files, last_extraction_time)
            .await;

        assert!(result.is_ok());
        // Should process the file since it was modified
    }

    #[tokio::test]
    async fn test_config_management() {
        let mut extractor = create_test_pattern_extractor().await;

        let new_config = ExtractionConfig {
            parallel_extraction: false,
            cache_parsing_results: false,
            incremental_extraction: false,
            max_concurrent_extractions: 1,
        };

        extractor.set_config(new_config.clone());
        let updated_config = extractor.get_config();

        assert_eq!(updated_config.parallel_extraction, false);
        assert_eq!(updated_config.max_concurrent_extractions, 1);
    }
}

