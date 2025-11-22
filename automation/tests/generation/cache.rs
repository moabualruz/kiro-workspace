#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_put_and_get() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template.clone()).unwrap();
        let retrieved = cache.get("test", "1.0.0").unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "test");
    }

    #[test]
    fn test_cache_miss() {
        let cache = TemplateCache::new();
        let retrieved = cache.get("nonexistent", "1.0.0").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_cache_get_latest() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "1.5.0", "v1.5", "greeting"))
            .unwrap();

        let latest = cache.get_latest("test").unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, "2.0.0");
    }

    #[test]
    fn test_cache_invalidate() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template).unwrap();
        cache.invalidate("test", "1.0.0").unwrap();

        let retrieved = cache.get("test", "1.0.0").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_cache_invalidate_all() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();

        cache.invalidate_all("test").unwrap();

        assert!(cache.get("test", "1.0.0").unwrap().is_none());
        assert!(cache.get("test", "2.0.0").unwrap().is_none());
    }

    #[test]
    fn test_cache_clear() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();

        cache.clear().unwrap();

        assert_eq!(cache.size().unwrap(), 0);
    }

    #[test]
    fn test_cache_stats() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template).unwrap();
        cache.get("test", "1.0.0").unwrap();
        cache.get("test", "1.0.0").unwrap();
        cache.get("missing", "1.0.0").unwrap();

        let stats = cache.stats().unwrap();
        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 1);
    }

    #[test]
    fn test_cache_size_limit() {
        let cache = TemplateCache::with_max_size(2);
        cache
            .put(Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test3", "1.0.0", "v3", "greeting"))
            .unwrap();

        assert_eq!(cache.size().unwrap(), 2);
        let stats = cache.stats().unwrap();
        assert_eq!(stats.evictions, 1);
    }
}

