#[cfg(test)]
mod tests {
    use super::*;

    use tempfile::TempDir;

    #[test]
    fn test_loader_with_defaults() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        let conventions = loader.load_naming_conventions("typescript").unwrap();
        assert_eq!(conventions.language, "typescript");
    }

    #[test]
    fn test_cache_hit() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        // First load
        let conventions1 = loader.load_naming_conventions("typescript").unwrap();

        // Second load should come from cache
        let conventions2 = loader.load_naming_conventions("typescript").unwrap();

        assert_eq!(conventions1.language, conventions2.language);
    }

    #[test]
    fn test_reload_clears_cache() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        // Load something into cache
        let _ = loader.load_naming_conventions("typescript").unwrap();
        assert!(!loader.cache().is_empty());

        // Reload should clear cache
        loader.reload_standards().unwrap();
        assert!(loader.cache().is_empty());
    }
}

