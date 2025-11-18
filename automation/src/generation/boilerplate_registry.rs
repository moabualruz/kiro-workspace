//! Boilerplate registry
//!
//! Maintains a registry of available boilerplates with version and compatibility information.

use crate::core::versioning::SemanticVersion;
use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Boilerplate registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateRegistryEntry {
    /// Boilerplate name
    pub name: String,

    /// Boilerplate version
    pub version: SemanticVersion,

    /// Boilerplate type (e.g., "nestjs", "react", "python-fastapi")
    pub boilerplate_type: String,

    /// Boilerplate description
    pub description: Option<String>,

    /// Boilerplate tags
    pub tags: Vec<String>,

    /// Compatibility information
    pub compatibility: RegistryBoilerplateCompatibility,

    /// Usage count
    pub usage_count: u64,

    /// Last used timestamp
    pub last_used: Option<std::time::SystemTime>,

    /// Changelog entries
    pub changelog: Vec<ChangelogEntry>,
}

/// Changelog entry for boilerplate versions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangelogEntry {
    /// Version this entry describes
    pub version: SemanticVersion,

    /// Date of release
    pub date: String,

    /// List of changes
    pub changes: Vec<String>,
}

/// Compatibility information for boilerplate registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryBoilerplateCompatibility {
    /// Framework compatibility
    pub framework: Option<String>,

    /// Language compatibility
    pub language: Option<String>,

    /// Minimum version requirement
    pub min_version: Option<SemanticVersion>,

    /// Maximum version requirement
    pub max_version: Option<SemanticVersion>,

    /// Supported platforms
    pub platforms: Vec<String>,
}

impl RegistryBoilerplateCompatibility {
    /// Check if a version is compatible
    pub fn is_version_compatible(&self, version: &SemanticVersion) -> bool {
        if let Some(min) = &self.min_version {
            if version < min {
                return false;
            }
        }
        if let Some(max) = &self.max_version {
            if version > max {
                return false;
            }
        }
        true
    }
}

/// Boilerplate registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateRegistry {
    /// Registry entries: key is "name:version"
    entries: HashMap<String, BoilerplateRegistryEntry>,

    /// Index by boilerplate name
    by_name: HashMap<String, Vec<SemanticVersion>>,

    /// Index by boilerplate type
    by_type: HashMap<String, Vec<String>>,

    /// Index by tags
    by_tag: HashMap<String, Vec<String>>,
}

impl BoilerplateRegistry {
    /// Create new boilerplate registry
    pub fn new() -> Self {
        BoilerplateRegistry {
            entries: HashMap::new(),
            by_name: HashMap::new(),
            by_type: HashMap::new(),
            by_tag: HashMap::new(),
        }
    }

    /// Register a boilerplate
    pub fn register(&mut self, entry: BoilerplateRegistryEntry) -> GenerationResult<()> {
        let key = format!("{}:{}", entry.name, entry.version);

        // Add to main entries
        self.entries.insert(key.clone(), entry.clone());

        // Add to name index
        self.by_name
            .entry(entry.name.clone())
            .or_insert_with(Vec::new)
            .push(entry.version);

        // Sort versions in descending order for easy access to latest
        if let Some(versions) = self.by_name.get_mut(&entry.name) {
            versions.sort_by(|a, b| b.cmp(a));
        }

        // Add to type index
        self.by_type
            .entry(entry.boilerplate_type.clone())
            .or_insert_with(Vec::new)
            .push(key.clone());

        // Add to tag index
        for tag in &entry.tags {
            self.by_tag
                .entry(tag.clone())
                .or_insert_with(Vec::new)
                .push(key.clone());
        }

        Ok(())
    }

    /// Unregister a boilerplate
    pub fn unregister(&mut self, name: &str, version: &SemanticVersion) -> GenerationResult<()> {
        let key = format!("{}:{}", name, version);

        if let Some(entry) = self.entries.remove(&key) {
            // Remove from name index
            if let Some(versions) = self.by_name.get_mut(name) {
                versions.retain(|v| v != version);
            }

            // Remove from type index
            if let Some(entries) = self.by_type.get_mut(&entry.boilerplate_type) {
                entries.retain(|k| k != &key);
            }

            // Remove from tag index
            for tag in &entry.tags {
                if let Some(entries) = self.by_tag.get_mut(tag) {
                    entries.retain(|k| k != &key);
                }
            }

            Ok(())
        } else {
            Err(GenerationError::boilerplate_not_found(format!(
                "Boilerplate not found: {}:{}",
                name, version
            )))
        }
    }

    /// Get boilerplate entry
    pub fn get(&self, name: &str, version: &SemanticVersion) -> Option<&BoilerplateRegistryEntry> {
        let key = format!("{}:{}", name, version);
        self.entries.get(&key)
    }

    /// Get latest version of boilerplate
    pub fn get_latest(&self, name: &str) -> Option<&BoilerplateRegistryEntry> {
        self.by_name
            .get(name)
            .and_then(|versions| versions.first())
            .and_then(|version| {
                let key = format!("{}:{}", name, version);
                self.entries.get(&key)
            })
    }

    /// Find boilerplates by type
    pub fn find_by_type(&self, boilerplate_type: &str) -> Vec<&BoilerplateRegistryEntry> {
        self.by_type
            .get(boilerplate_type)
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| self.entries.get(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Find boilerplates by tag
    pub fn find_by_tag(&self, tag: &str) -> Vec<&BoilerplateRegistryEntry> {
        self.by_tag
            .get(tag)
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| self.entries.get(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Find boilerplates by name
    pub fn find_by_name(&self, name: &str) -> Vec<&BoilerplateRegistryEntry> {
        self.by_name
            .get(name)
            .map(|versions| {
                versions
                    .iter()
                    .filter_map(|version| {
                        let key = format!("{}:{}", name, version);
                        self.entries.get(&key)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Search boilerplates by multiple criteria
    pub fn search(
        &self,
        boilerplate_type: Option<&str>,
        tag: Option<&str>,
        language: Option<&str>,
    ) -> Vec<&BoilerplateRegistryEntry> {
        self.entries
            .values()
            .filter(|entry| {
                if let Some(t) = boilerplate_type {
                    if entry.boilerplate_type != t {
                        return false;
                    }
                }

                if let Some(tg) = tag {
                    if !entry.tags.contains(&tg.to_string()) {
                        return false;
                    }
                }

                if let Some(lang) = language {
                    if let Some(ref compat_lang) = entry.compatibility.language {
                        if compat_lang != lang {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }

                true
            })
            .collect()
    }

    /// Record boilerplate usage
    pub fn record_usage(&mut self, name: &str, version: &SemanticVersion) -> GenerationResult<()> {
        let key = format!("{}:{}", name, version);

        if let Some(entry) = self.entries.get_mut(&key) {
            entry.usage_count += 1;
            entry.last_used = Some(std::time::SystemTime::now());
            Ok(())
        } else {
            Err(GenerationError::boilerplate_not_found(format!(
                "Boilerplate not found: {}:{}",
                name, version
            )))
        }
    }

    /// Get all boilerplates
    pub fn all(&self) -> Vec<&BoilerplateRegistryEntry> {
        self.entries.values().collect()
    }

    /// Get registry size
    pub fn size(&self) -> usize {
        self.entries.len()
    }

    /// Clear registry
    pub fn clear(&mut self) {
        self.entries.clear();
        self.by_name.clear();
        self.by_type.clear();
        self.by_tag.clear();
    }

    /// Get all versions of a boilerplate
    pub fn get_versions(&self, name: &str) -> Vec<SemanticVersion> {
        self.by_name.get(name).cloned().unwrap_or_default()
    }
}

impl Default for BoilerplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_entry(name: &str, version: SemanticVersion) -> BoilerplateRegistryEntry {
        BoilerplateRegistryEntry {
            name: name.to_string(),
            version,
            boilerplate_type: "nestjs".to_string(),
            description: Some("Test boilerplate".to_string()),
            tags: vec!["backend".to_string()],
            compatibility: RegistryBoilerplateCompatibility {
                framework: Some("nestjs".to_string()),
                language: Some("typescript".to_string()),
                min_version: Some(SemanticVersion::new(1, 0, 0)),
                max_version: None,
                platforms: vec!["linux".to_string(), "macos".to_string()],
            },
            usage_count: 0,
            last_used: None,
            changelog: vec![],
        }
    }

    #[test]
    fn test_register_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        assert_eq!(registry.size(), 1);
    }

    #[test]
    fn test_get_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        let retrieved = registry.get("nestjs-api", &SemanticVersion::new(1, 0, 0));
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "nestjs-api");
    }

    #[test]
    fn test_get_latest() {
        let mut registry = BoilerplateRegistry::new();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(2, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 5, 0),
            ))
            .unwrap();

        let latest = registry.get_latest("nestjs-api");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, SemanticVersion::new(2, 0, 0));
    }

    #[test]
    fn test_find_by_type() {
        let mut registry = BoilerplateRegistry::new();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-web",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();

        let nestjs_boilerplates = registry.find_by_type("nestjs");
        assert_eq!(nestjs_boilerplates.len(), 2);
    }

    #[test]
    fn test_record_usage() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        registry
            .record_usage("nestjs-api", &SemanticVersion::new(1, 0, 0))
            .unwrap();

        let retrieved = registry
            .get("nestjs-api", &SemanticVersion::new(1, 0, 0))
            .unwrap();
        assert_eq!(retrieved.usage_count, 1);
    }
}
