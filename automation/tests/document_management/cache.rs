#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn test_cache_metadata() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata.clone()).await.unwrap();
        let cached = cache.get_cached_metadata("doc-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "doc-1");
    }

    #[tokio::test]
    async fn test_cache_content() {
        let cache = DocumentCache::new(CacheConfig::default());
        let content = b"test content".to_vec();

        cache.cache_content("doc-1", content.clone()).await.unwrap();
        let cached = cache.get_cached_content("doc-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), content);
    }

    #[tokio::test]
    #[ignore]
    async fn test_invalidate_metadata() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        assert!(cache.get_cached_metadata("doc-1").await.is_some());

        cache.invalidate_metadata("doc-1").await;
        assert!(cache.get_cached_metadata("doc-1").await.is_none());
    }

    #[tokio::test]
    async fn test_cache_disabled() {
        let config = CacheConfig {
            cache_metadata: false,
            cache_content: false,
            ..Default::default()
        };
        let cache = DocumentCache::new(config);
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        assert!(cache.get_cached_metadata("doc-1").await.is_none());
    }

    #[tokio::test]
    async fn test_cache_stats() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        cache.cache_content("doc-1", b"test".to_vec()).await.unwrap();

        let stats = cache.get_stats().await;
        assert_eq!(stats.metadata_entries, 1);
        assert_eq!(stats.content_entries, 1);
        assert!(stats.total_cached_size > 0);
    }
}

