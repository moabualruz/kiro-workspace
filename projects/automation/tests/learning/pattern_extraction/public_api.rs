#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_api_creation() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        // Verify API is created successfully
        assert_eq!(api.get_cache_stats().await.0, 0);
    }

    #[tokio::test]
    async fn test_api_extract_from_file() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        let code = "class User { name: string; }";
        let result = api.extract_from_file(code, "typescript", "user.ts").await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_api_extract_from_files() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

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

        let result = api.extract_from_files(files).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_api_cache_operations() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        let (entries_before, _) = api.get_cache_stats().await;
        api.clear_cache().await;
        let (entries_after, _) = api.get_cache_stats().await;

        assert_eq!(entries_before, 0);
        assert_eq!(entries_after, 0);
    }
}

