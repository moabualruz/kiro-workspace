//! Configuration Manager with Caching and Optimization
//!
//! Provides configuration loading with caching and lazy loading to optimize
//! startup performance. Detects configuration changes and invalidates cache
//! when needed.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Cached configuration entry
#[derive(Debug, Clone)]
struct CachedConfigEntry {
    /// Configuration data
    data: Vec<u8>,
    /// Time when configuration was loaded
    loaded_at: SystemTime,
    /// Hash of the configuration file
    file_hash: u64,
}

/// Configuration Manager with caching and optimization
pub struct ConfigurationManager {
    /// Cache of loaded configurations
    cache: HashMap<String, CachedConfigEntry>,
    /// Configuration file paths
    config_paths: HashMap<String, PathBuf>,
}

impl ConfigurationManager {
    /// Creates a new configuration manager
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            config_paths: HashMap::new(),
        }
    }

    /// Registers a configuration file path
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the configuration
    /// * `path` - Path to the configuration file
    pub fn register_config<P: AsRef<Path>>(&mut self, name: String, path: P) {
        self.config_paths
            .insert(name, path.as_ref().to_path_buf());
    }

    /// Loads a configuration file with caching
    ///
    /// If the configuration is already cached and the file hasn't changed,
    /// returns the cached version. Otherwise, loads from disk and updates cache.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the configuration to load
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file doesn't exist or can't be read.
    pub fn load_config(&mut self, name: &str) -> io::Result<Vec<u8>> {
        let path = self
            .config_paths
            .get(name)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Configuration '{}' not registered", name),
                )
            })?
            .clone();

        // Check if we have a cached version
        if let Some(cached) = self.cache.get(name) {
            // Calculate file hash to detect changes
            let current_hash = self.calculate_file_hash(&path)?;
            if current_hash == cached.file_hash {
                // File hasn't changed, return cached version
                return Ok(cached.data.clone());
            }
        }

        // Load from disk
        let data = fs::read(&path)?;
        let file_hash = self.calculate_file_hash(&path)?;

        // Update cache
        self.cache.insert(
            name.to_string(),
            CachedConfigEntry {
                data: data.clone(),
                loaded_at: SystemTime::now(),
                file_hash,
            },
        );

        Ok(data)
    }

    /// Gets a cached configuration without reloading
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the configuration
    ///
    /// # Returns
    ///
    /// Returns the cached configuration if available, None otherwise.
    pub fn get_cached(&self, name: &str) -> Option<Vec<u8>> {
        self.cache.get(name).map(|entry| entry.data.clone())
    }

    /// Invalidates the cache for a specific configuration
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the configuration to invalidate
    pub fn invalidate_cache(&mut self, name: &str) {
        self.cache.remove(name);
    }

    /// Invalidates all cached configurations
    pub fn invalidate_all(&mut self) {
        self.cache.clear();
    }

    /// Gets the number of cached configurations
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }

    /// Checks if a configuration is cached
    pub fn is_cached(&self, name: &str) -> bool {
        self.cache.contains_key(name)
    }

    /// Gets the time when a configuration was loaded
    pub fn get_load_time(&self, name: &str) -> Option<SystemTime> {
        self.cache.get(name).map(|entry| entry.loaded_at)
    }

    /// Calculates a simple hash of a file for change detection
    fn calculate_file_hash(&self, path: &Path) -> io::Result<u64> {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let metadata = fs::metadata(path)?;
        let modified = metadata.modified()?;

        let mut hasher = DefaultHasher::new();
        modified.hash(&mut hasher);
        metadata.len().hash(&mut hasher);

        Ok(hasher.finish())
    }
}

impl Default for ConfigurationManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_register_and_load_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        fs::write(&config_path, b"test config").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test".to_string(), &config_path);

        let config = manager.load_config("test").unwrap();
        assert_eq!(config, b"test config");
    }

    #[test]
    fn test_caching() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        fs::write(&config_path, b"test config").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test".to_string(), &config_path);

        // First load
        let config1 = manager.load_config("test").unwrap();
        assert!(manager.is_cached("test"));

        // Second load should return cached version
        let config2 = manager.load_config("test").unwrap();
        assert_eq!(config1, config2);
    }

    #[test]
    fn test_cache_invalidation() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        fs::write(&config_path, b"test config").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test".to_string(), &config_path);

        manager.load_config("test").unwrap();
        assert!(manager.is_cached("test"));

        manager.invalidate_cache("test");
        assert!(!manager.is_cached("test"));
    }

    #[test]
    fn test_get_cached() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        fs::write(&config_path, b"test config").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test".to_string(), &config_path);

        // Before loading, should return None
        assert!(manager.get_cached("test").is_none());

        // After loading, should return cached version
        manager.load_config("test").unwrap();
        let cached = manager.get_cached("test");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), b"test config");
    }

    #[test]
    fn test_unregistered_config() {
        let mut manager = ConfigurationManager::new();
        let result = manager.load_config("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_cache_size() {
        let temp_dir = TempDir::new().unwrap();
        let config_path1 = temp_dir.path().join("config1.txt");
        let config_path2 = temp_dir.path().join("config2.txt");

        fs::write(&config_path1, b"config1").unwrap();
        fs::write(&config_path2, b"config2").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test1".to_string(), &config_path1);
        manager.register_config("test2".to_string(), &config_path2);

        assert_eq!(manager.cache_size(), 0);

        manager.load_config("test1").unwrap();
        assert_eq!(manager.cache_size(), 1);

        manager.load_config("test2").unwrap();
        assert_eq!(manager.cache_size(), 2);

        manager.invalidate_all();
        assert_eq!(manager.cache_size(), 0);
    }

    #[test]
    fn test_file_change_detection() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        fs::write(&config_path, b"original").unwrap();

        let mut manager = ConfigurationManager::new();
        manager.register_config("test".to_string(), &config_path);

        let config1 = manager.load_config("test").unwrap();
        assert_eq!(config1, b"original");

        // Modify the file
        std::thread::sleep(std::time::Duration::from_millis(100));
        fs::write(&config_path, b"modified").unwrap();

        // Load again - should detect change and reload
        let config2 = manager.load_config("test").unwrap();
        assert_eq!(config2, b"modified");
    }
}
