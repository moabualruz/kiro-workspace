use super::registry::{InMemoryStandardsRegistry, StandardsRegistry};
use super::standards_loader::StandardsConfigLoader;
use super::errors::{StandardsEnforcementError, StandardsEnforcementResult};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

/// Manages hot-reloading of standards configuration
pub struct StandardsHotReloader {
    config_path: PathBuf,
    registry: Arc<RwLock<InMemoryStandardsRegistry>>,
    watching: Arc<RwLock<bool>>,
}

impl StandardsHotReloader {
    /// Create a new hot-reloader with a configuration path and registry
    pub fn new(
        config_path: PathBuf,
        registry: InMemoryStandardsRegistry,
    ) -> Self {
        Self {
            config_path,
            registry: Arc::new(RwLock::new(registry)),
            watching: Arc::new(RwLock::new(false)),
        }
    }

    /// Start watching for configuration changes
    pub fn start_watching(&self) -> StandardsEnforcementResult<()> {
        let mut watching = self
            .watching
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to acquire lock: {}", e)))?;

        if *watching {
            return Err(StandardsEnforcementError::ValidationError(
                "Already watching for changes".to_string(),
            ));
        }

        *watching = true;
        drop(watching);

        let config_path = self.config_path.clone();
        let registry = Arc::clone(&self.registry);
        let watching = Arc::clone(&self.watching);

        thread::spawn(move || {
            Self::watch_loop(config_path, registry, watching);
        });

        Ok(())
    }

    /// Stop watching for configuration changes
    pub fn stop_watching(&self) -> StandardsEnforcementResult<()> {
        let mut watching = self
            .watching
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to acquire lock: {}", e)))?;

        *watching = false;
        Ok(())
    }

    /// Check if currently watching
    pub fn is_watching(&self) -> StandardsEnforcementResult<bool> {
        let watching = self
            .watching
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to acquire lock: {}", e)))?;

        Ok(*watching)
    }

    /// Manually reload standards from configuration
    pub fn reload(&self) -> StandardsEnforcementResult<()> {
        let loader = StandardsConfigLoader::new(self.config_path.clone());
        let standards = loader.load_from_file()?;

        let mut registry = self
            .registry
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to acquire lock: {}", e)))?;

        registry.clear()?;
        registry.load_standards(standards)?;

        Ok(())
    }

    /// Get a reference to the registry
    pub fn registry(&self) -> Arc<RwLock<InMemoryStandardsRegistry>> {
        Arc::clone(&self.registry)
    }

    /// Watch loop that monitors file changes
    fn watch_loop(
        config_path: PathBuf,
        registry: Arc<RwLock<InMemoryStandardsRegistry>>,
        watching: Arc<RwLock<bool>>,
    ) {
        let mut last_modified = Self::get_last_modified(&config_path);

        loop {
            // Check if we should stop watching
            let should_watch = watching
                .read()
                .map(|w| *w)
                .unwrap_or(false);

            if !should_watch {
                break;
            }

            // Check if configuration has changed
            let current_modified = Self::get_last_modified(&config_path);

            if let (Some(last), Some(current)) = (last_modified, current_modified) {
                if current > last {
                    // Configuration has changed, reload
                    if let Err(e) = Self::reload_standards(&config_path, &registry) {
                        eprintln!("Failed to reload standards: {}", e);
                    } else {
                        println!("✓ Standards reloaded from configuration");
                    }
                    last_modified = Some(current);
                }
            }

            thread::sleep(Duration::from_secs(1));
        }
    }

    /// Get the last modified time of a file or directory
    fn get_last_modified(path: &Path) -> Option<std::time::SystemTime> {
        if path.is_dir() {
            // For directories, check the most recent modification time of any file
            std::fs::read_dir(path)
                .ok()?
                .filter_map(|entry| {
                    let entry = entry.ok()?;
                    let metadata = entry.metadata().ok()?;
                    metadata.modified().ok()
                })
                .max()
        } else {
            // For files, get the modification time
            std::fs::metadata(path)
                .ok()?
                .modified()
                .ok()
        }
    }

    /// Reload standards from configuration
    fn reload_standards(
        config_path: &Path,
        registry: &Arc<RwLock<InMemoryStandardsRegistry>>,
    ) -> StandardsEnforcementResult<()> {
        let loader = StandardsConfigLoader::new(config_path.to_path_buf());
        let standards = loader.load_from_file()?;

        let mut reg = registry
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to acquire lock: {}", e)))?;

        reg.clear()?;
        reg.load_standards(standards)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition, Severity};
    use tempfile::TempDir;
    use std::thread::sleep;

    fn create_test_standard_yaml() -> String {
        r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#
        .to_string()
    }

    #[test]
    fn test_create_hot_reloader() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        assert!(!reloader.is_watching().unwrap());
    }

    #[test]
    fn test_manual_reload() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Reload standards
        reloader.reload().unwrap();

        // Check that standards were loaded
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
    }

    #[test]
    fn test_start_stop_watching() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Start watching
        reloader.start_watching().unwrap();
        assert!(reloader.is_watching().unwrap());

        // Stop watching
        reloader.stop_watching().unwrap();
        assert!(!reloader.is_watching().unwrap());
    }

    #[test]
    fn test_cannot_start_watching_twice() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Start watching
        reloader.start_watching().unwrap();

        // Try to start watching again
        let result = reloader.start_watching();
        assert!(result.is_err());

        // Clean up
        reloader.stop_watching().unwrap();
    }

    #[test]
    fn test_reload_with_updated_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file.clone(), registry);

        // Initial reload
        reloader.reload().unwrap();
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
        drop(reg_lock);

        // Update configuration with additional standard
        let yaml2 = r#"
id: formatting
name: Formatting Rules
description: Test formatting standard
category: formatting
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Line Length
    description: Max line length
    pattern: "^.{1,120}$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
        std::fs::write(&config_file, yaml2).unwrap();

        // Reload again
        reloader.reload().unwrap();
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
        let standard = reg_lock.get_standard("formatting").unwrap();
        assert_eq!(standard.name, "Formatting Rules");
    }

    #[test]
    fn test_backward_compatibility() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Load initial standards
        reloader.reload().unwrap();

        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        let standard = reg_lock.get_standard("naming").unwrap();
        assert_eq!(standard.id, "naming");
        assert_eq!(standard.name, "Naming Conventions");
    }
}
