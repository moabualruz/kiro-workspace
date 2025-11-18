//! Template registry
//!
//! Maintains a registry of available templates with version and compatibility information.

use crate::generation::template::Template;
use crate::generation::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Template registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEntry {
    /// Template name
    pub name: String,

    /// Template version
    pub version: String,

    /// Template type
    pub template_type: String,

    /// Template description
    pub description: Option<String>,

    /// Template tags
    pub tags: Vec<String>,

    /// Compatibility information
    pub compatibility: RegistryCompatibility,

    /// Usage count
    pub usage_count: u64,

    /// Last used timestamp
    pub last_used: Option<std::time::SystemTime>,
}

/// Compatibility information in registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryCompatibility {
    /// Framework compatibility
    pub framework: Option<String>,

    /// Language compatibility
    pub language: Option<String>,

    /// Minimum version requirement
    pub min_version: Option<String>,

    /// Maximum version requirement
    pub max_version: Option<String>,
}

impl From<&Template> for RegistryEntry {
    fn from(template: &Template) -> Self {
        RegistryEntry {
            name: template.name.clone(),
            version: template.version.clone(),
            template_type: template.template_type.clone(),
            description: template.description.clone(),
            tags: template.tags.clone(),
            compatibility: RegistryCompatibility {
                framework: template.compatibility.framework.clone(),
                language: template.compatibility.language.clone(),
                min_version: template.compatibility.min_version.clone(),
                max_version: template.compatibility.max_version.clone(),
            },
            usage_count: 0,
            last_used: None,
        }
    }
}

/// Template registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateRegistry {
    /// Registry entries: key is "name:version"
    entries: HashMap<String, RegistryEntry>,

    /// Index by template name
    by_name: HashMap<String, Vec<String>>,

    /// Index by template type
    by_type: HashMap<String, Vec<String>>,

    /// Index by tags
    by_tag: HashMap<String, Vec<String>>,
}

impl TemplateRegistry {
    /// Create new template registry
    pub fn new() -> Self {
        TemplateRegistry {
            entries: HashMap::new(),
            by_name: HashMap::new(),
            by_type: HashMap::new(),
            by_tag: HashMap::new(),
        }
    }

    /// Register a template
    pub fn register(&mut self, template: &Template) -> GenerationResult<()> {
        let key = format!("{}:{}", template.name, template.version);
        let entry = RegistryEntry::from(template);

        // Add to main entries
        self.entries.insert(key.clone(), entry.clone());

        // Add to name index
        self.by_name
            .entry(template.name.clone())
            .or_insert_with(Vec::new)
            .push(key.clone());

        // Add to type index
        self.by_type
            .entry(template.template_type.clone())
            .or_insert_with(Vec::new)
            .push(key.clone());

        // Add to tag index
        for tag in &template.tags {
            self.by_tag
                .entry(tag.clone())
                .or_insert_with(Vec::new)
                .push(key.clone());
        }

        Ok(())
    }

    /// Unregister a template
    pub fn unregister(&mut self, name: &str, version: &str) -> GenerationResult<()> {
        let key = format!("{}:{}", name, version);

        if let Some(entry) = self.entries.remove(&key) {
            // Remove from name index
            if let Some(versions) = self.by_name.get_mut(name) {
                versions.retain(|k| k != &key);
            }

            // Remove from type index
            if let Some(entries) = self.by_type.get_mut(&entry.template_type) {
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
            Err(GenerationError::template_not_found(format!(
                "Template not found: {}:{}",
                name, version
            )))
        }
    }

    /// Get template entry
    pub fn get(&self, name: &str, version: &str) -> Option<&RegistryEntry> {
        let key = format!("{}:{}", name, version);
        self.entries.get(&key)
    }

    /// Get latest version of template
    pub fn get_latest(&self, name: &str) -> Option<&RegistryEntry> {
        self.by_name.get(name).and_then(|versions| {
            versions
                .iter()
                .filter_map(|key| self.entries.get(key))
                .max_by(|a, b| compare_versions(&a.version, &b.version))
        })
    }

    /// Find templates by type
    pub fn find_by_type(&self, template_type: &str) -> Vec<&RegistryEntry> {
        self.by_type
            .get(template_type)
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| self.entries.get(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Find templates by tag
    pub fn find_by_tag(&self, tag: &str) -> Vec<&RegistryEntry> {
        self.by_tag
            .get(tag)
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| self.entries.get(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Find templates by name
    pub fn find_by_name(&self, name: &str) -> Vec<&RegistryEntry> {
        self.by_name
            .get(name)
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| self.entries.get(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Search templates by multiple criteria
    pub fn search(
        &self,
        template_type: Option<&str>,
        tag: Option<&str>,
        framework: Option<&str>,
    ) -> Vec<&RegistryEntry> {
        self.entries
            .values()
            .filter(|entry| {
                if let Some(t) = template_type {
                    if entry.template_type != t {
                        return false;
                    }
                }

                if let Some(tg) = tag {
                    if !entry.tags.contains(&tg.to_string()) {
                        return false;
                    }
                }

                if let Some(fw) = framework {
                    if let Some(ref compat_fw) = entry.compatibility.framework {
                        if compat_fw != fw {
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

    /// Record template usage
    pub fn record_usage(&mut self, name: &str, version: &str) -> GenerationResult<()> {
        let key = format!("{}:{}", name, version);

        if let Some(entry) = self.entries.get_mut(&key) {
            entry.usage_count += 1;
            entry.last_used = Some(std::time::SystemTime::now());
            Ok(())
        } else {
            Err(GenerationError::template_not_found(format!(
                "Template not found: {}:{}",
                name, version
            )))
        }
    }

    /// Get all templates
    pub fn all(&self) -> Vec<&RegistryEntry> {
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
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Compare two semantic versions
/// Returns: 1 if v1 > v2, -1 if v1 < v2, 0 if equal
fn compare_versions(v1: &str, v2: &str) -> std::cmp::Ordering {
    let parts1: Vec<u32> = v1.split('.').filter_map(|p| p.parse().ok()).collect();
    let parts2: Vec<u32> = v2.split('.').filter_map(|p| p.parse().ok()).collect();

    for i in 0..3 {
        let p1 = parts1.get(i).copied().unwrap_or(0);
        let p2 = parts2.get(i).copied().unwrap_or(0);

        match p1.cmp(&p2) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }

    std::cmp::Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        assert_eq!(registry.size(), 1);
    }

    #[test]
    fn test_get_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        let entry = registry.get("test", "1.0.0");
        assert!(entry.is_some());
        assert_eq!(entry.unwrap().name, "test");
    }

    #[test]
    fn test_get_latest() {
        let mut registry = TemplateRegistry::new();
        registry
            .register(&Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test", "1.5.0", "v1.5", "greeting"))
            .unwrap();

        let latest = registry.get_latest("test");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, "2.0.0");
    }

    #[test]
    fn test_find_by_type() {
        let mut registry = TemplateRegistry::new();
        registry
            .register(&Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();
        registry
            .register(&Template::new("test3", "1.0.0", "v3", "service"))
            .unwrap();

        let greetings = registry.find_by_type("greeting");
        assert_eq!(greetings.len(), 2);
    }

    #[test]
    fn test_unregister_template() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        registry.unregister("test", "1.0.0").unwrap();
        assert_eq!(registry.size(), 0);
    }

    #[test]
    fn test_record_usage() {
        let mut registry = TemplateRegistry::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        registry.register(&template).unwrap();
        registry.record_usage("test", "1.0.0").unwrap();

        let entry = registry.get("test", "1.0.0").unwrap();
        assert_eq!(entry.usage_count, 1);
    }
}
