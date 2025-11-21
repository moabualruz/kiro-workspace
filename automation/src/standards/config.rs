use crate::standards::configuration::{
    StandardDefinition, StandardProfile, StandardVersion, VersionChange,
    ImportAuditRecord, ImportSource,
};
use crate::standards::schema_validator::StandardSchemaValidator;
use crate::standards::pattern_validator::PatternValidator;
use anyhow::{anyhow, Result};
use chrono::Utc;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

/// Result type for config manager operations
pub type ConfigManagerResult<T> = Result<T>;

/// Standards Configuration Manager trait
pub trait StandardsConfigManager: Send + Sync {
    /// Define a new standard
    fn define_standard(&self, standard: StandardDefinition) -> ConfigManagerResult<String>;

    /// Get a standard by ID
    fn get_standard(&self, id: &str) -> ConfigManagerResult<StandardDefinition>;

    /// List all standards
    fn list_standards(&self) -> ConfigManagerResult<Vec<StandardDefinition>>;

    /// Update a standard
    fn update_standard(&self, id: &str, updates: StandardDefinition) -> ConfigManagerResult<()>;

    /// Create a new version of a standard
    fn version_standard(&self, id: &str, changes: Vec<VersionChange>) -> ConfigManagerResult<String>;

    /// Get version history for a standard
    fn get_version_history(&self, id: &str) -> ConfigManagerResult<Vec<StandardVersion>>;

    /// Create a standard profile
    fn create_profile(&self, profile: StandardProfile) -> ConfigManagerResult<String>;

    /// Get a profile by ID
    fn get_profile(&self, id: &str) -> ConfigManagerResult<StandardProfile>;

    /// List all profiles
    fn list_profiles(&self) -> ConfigManagerResult<Vec<StandardProfile>>;

    /// Import standards from a source
    fn import_standards(&self, source: &ImportSource) -> ConfigManagerResult<Vec<String>>;

    /// Export standards to a format
    fn export_standards(&self, ids: &[String], format: ExportFormat) -> ConfigManagerResult<String>;

    /// Pin a project to a specific standard version
    fn pin_standard_version(&self, project: &str, standard_id: &str, version: &str) -> ConfigManagerResult<()>;

    /// Get pinned version for a project
    fn get_pinned_version(&self, project: &str, standard_id: &str) -> ConfigManagerResult<Option<String>>;
}

/// Export format for standards
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Yaml,
    Json,
}

/// Default implementation of StandardsConfigManager
pub struct DefaultStandardsConfigManager {
    standards: Arc<RwLock<HashMap<String, StandardDefinition>>>,
    profiles: Arc<RwLock<HashMap<String, StandardProfile>>>,
    versions: Arc<RwLock<HashMap<String, Vec<StandardVersion>>>>,
    pinned_versions: Arc<RwLock<HashMap<String, HashMap<String, String>>>>, // project -> (standard_id -> version)
    import_audit: Arc<RwLock<Vec<ImportAuditRecord>>>,
}

impl DefaultStandardsConfigManager {
    /// Create a new config manager
    pub fn new() -> Self {
        Self {
            standards: Arc::new(RwLock::new(HashMap::new())),
            profiles: Arc::new(RwLock::new(HashMap::new())),
            versions: Arc::new(RwLock::new(HashMap::new())),
            pinned_versions: Arc::new(RwLock::new(HashMap::new())),
            import_audit: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Load standards from a YAML file
    pub fn load_from_yaml_file(&self, path: &Path) -> ConfigManagerResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read YAML file: {}", e))?;
        self.load_from_yaml(&content)
    }

    /// Load standards from a JSON file
    pub fn load_from_json_file(&self, path: &Path) -> ConfigManagerResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read JSON file: {}", e))?;
        self.load_from_json(&content)
    }

    /// Load standards from YAML string
    pub fn load_from_yaml(&self, content: &str) -> ConfigManagerResult<()> {
        let standards: Vec<StandardDefinition> = serde_yaml::from_str(content)
            .map_err(|e| anyhow!("Failed to parse YAML: {}", e))?;

        for standard in standards {
            self.define_standard(standard)?;
        }

        Ok(())
    }

    /// Load standards from JSON string
    pub fn load_from_json(&self, content: &str) -> ConfigManagerResult<()> {
        let standards: Vec<StandardDefinition> = serde_json::from_str(content)
            .map_err(|e| anyhow!("Failed to parse JSON: {}", e))?;

        for standard in standards {
            self.define_standard(standard)?;
        }

        Ok(())
    }

    /// Export standards to YAML string
    pub fn export_to_yaml(&self, ids: &[String]) -> ConfigManagerResult<String> {
        let mut standards = Vec::new();
        for id in ids {
            standards.push(self.get_standard(id)?);
        }

        serde_yaml::to_string(&standards)
            .map_err(|e| anyhow!("Failed to serialize to YAML: {}", e))
    }

    /// Export standards to JSON string
    pub fn export_to_json(&self, ids: &[String]) -> ConfigManagerResult<String> {
        let mut standards = Vec::new();
        for id in ids {
            standards.push(self.get_standard(id)?);
        }

        serde_json::to_string_pretty(&standards)
            .map_err(|e| anyhow!("Failed to serialize to JSON: {}", e))
    }

    /// Validate a standard definition
    fn validate_standard(&self, standard: &StandardDefinition) -> ConfigManagerResult<()> {
        // Use schema validator
        StandardSchemaValidator::validate_standard(standard)?;

        // Validate all patterns
        for rule in &standard.rules {
            PatternValidator::validate_pattern(&rule.pattern)?;
        }

        Ok(())
    }

    /// Create initial version for a standard
    fn create_initial_version(&self, standard: &StandardDefinition) -> StandardVersion {
        StandardVersion {
            version: standard.version.clone(),
            created_at: Utc::now(),
            created_by: standard.author.clone(),
            changes: vec![],
            changelog: format!("Initial version of {}", standard.name),
        }
    }
}

impl Default for DefaultStandardsConfigManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardsConfigManager for DefaultStandardsConfigManager {
    fn define_standard(&self, standard: StandardDefinition) -> ConfigManagerResult<String> {
        // Validate the standard
        self.validate_standard(&standard)?;

        let id = standard.id.clone();

        // Store the standard
        {
            let mut standards = self.standards.write().unwrap();
            standards.insert(id.clone(), standard.clone());
        }

        // Create initial version
        {
            let mut versions = self.versions.write().unwrap();
            let version_entry = self.create_initial_version(&standard);
            versions.insert(id.clone(), vec![version_entry]);
        }

        Ok(id)
    }

    fn get_standard(&self, id: &str) -> ConfigManagerResult<StandardDefinition> {
        let standards = self.standards.read().unwrap();
        standards
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("Standard not found: {}", id))
    }

    fn list_standards(&self) -> ConfigManagerResult<Vec<StandardDefinition>> {
        let standards = self.standards.read().unwrap();
        Ok(standards.values().cloned().collect())
    }

    fn update_standard(&self, id: &str, updates: StandardDefinition) -> ConfigManagerResult<()> {
        // Validate the updated standard
        self.validate_standard(&updates)?;

        // Ensure ID matches
        if updates.id != id {
            return Err(anyhow!("Standard ID mismatch"));
        }

        // Update the standard
        {
            let mut standards = self.standards.write().unwrap();
            standards.insert(id.to_string(), updates);
        }

        Ok(())
    }

    fn version_standard(&self, id: &str, changes: Vec<VersionChange>) -> ConfigManagerResult<String> {
        // Get the current standard
        let standard = self.get_standard(id)?;

        // Create new version entry
        let new_version = StandardVersion {
            version: standard.version.clone(),
            created_at: Utc::now(),
            created_by: standard.author.clone(),
            changes: changes.clone(),
            changelog: generate_changelog(&changes),
        };

        // Store the version
        {
            let mut versions = self.versions.write().unwrap();
            let version_list = versions.entry(id.to_string()).or_insert_with(Vec::new);
            version_list.push(new_version);
        }

        Ok(standard.version)
    }

    fn get_version_history(&self, id: &str) -> ConfigManagerResult<Vec<StandardVersion>> {
        let versions = self.versions.read().unwrap();
        versions
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("No version history found for standard: {}", id))
    }

    fn create_profile(&self, profile: StandardProfile) -> ConfigManagerResult<String> {
        // Validate that all referenced standards exist
        for reference in &profile.standards {
            self.get_standard(&reference.standard_id)?;
        }

        let id = profile.id.clone();

        // Store the profile
        {
            let mut profiles = self.profiles.write().unwrap();
            profiles.insert(id.clone(), profile);
        }

        Ok(id)
    }

    fn get_profile(&self, id: &str) -> ConfigManagerResult<StandardProfile> {
        let profiles = self.profiles.read().unwrap();
        profiles
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("Profile not found: {}", id))
    }

    fn list_profiles(&self) -> ConfigManagerResult<Vec<StandardProfile>> {
        let profiles = self.profiles.read().unwrap();
        Ok(profiles.values().cloned().collect())
    }

    fn import_standards(&self, source: &ImportSource) -> ConfigManagerResult<Vec<String>> {
        // For now, we'll just return an error for all import sources
        // In a real implementation, this would handle different source types
        Err(anyhow!(
            "Import from {:?} not yet implemented",
            source
        ))
    }

    fn export_standards(&self, ids: &[String], format: ExportFormat) -> ConfigManagerResult<String> {
        match format {
            ExportFormat::Yaml => self.export_to_yaml(ids),
            ExportFormat::Json => self.export_to_json(ids),
        }
    }

    fn pin_standard_version(&self, project: &str, standard_id: &str, version: &str) -> ConfigManagerResult<()> {
        // Verify the standard exists
        self.get_standard(standard_id)?;

        // Store the pinned version
        {
            let mut pinned = self.pinned_versions.write().unwrap();
            let project_pins = pinned.entry(project.to_string()).or_insert_with(HashMap::new);
            project_pins.insert(standard_id.to_string(), version.to_string());
        }

        Ok(())
    }

    fn get_pinned_version(&self, project: &str, standard_id: &str) -> ConfigManagerResult<Option<String>> {
        let pinned = self.pinned_versions.read().unwrap();
        Ok(pinned
            .get(project)
            .and_then(|pins| pins.get(standard_id).cloned()))
    }
}

/// Helper function to generate changelog from version changes
fn generate_changelog(changes: &[VersionChange]) -> String {
    let mut changelog = String::from("## Changes\n\n");

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut modified = Vec::new();

    for change in changes {
        match change {
            VersionChange::RuleAdded(rule_id) => {
                added.push(format!("- Added rule: {}", rule_id));
            }
            VersionChange::RuleRemoved(rule_id) => {
                removed.push(format!("- Removed rule: {}", rule_id));
            }
            VersionChange::RuleModified { rule_id, change } => {
                modified.push(format!("- Modified rule {}: {}", rule_id, change));
            }
            VersionChange::SeverityChanged {
                rule_id,
                old_severity,
                new_severity,
            } => {
                modified.push(format!(
                    "- Changed severity of {}: {} → {}",
                    rule_id, old_severity, new_severity
                ));
            }
        }
    }

    if !added.is_empty() {
        changelog.push_str("### Added\n");
        for item in added {
            changelog.push_str(&format!("{}\n", item));
        }
        changelog.push('\n');
    }

    if !modified.is_empty() {
        changelog.push_str("### Changed\n");
        for item in modified {
            changelog.push_str(&format!("{}\n", item));
        }
        changelog.push('\n');
    }

    if !removed.is_empty() {
        changelog.push_str("### Removed\n");
        for item in removed {
            changelog.push_str(&format!("{}\n", item));
        }
    }

    changelog
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{RuleExample, StandardCategory, StandardRuleDefinition, Severity, StandardReference};

    fn create_test_standard() -> StandardDefinition {
        StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "test-rule".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_define_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        let id = manager.define_standard(standard.clone()).unwrap();
        assert_eq!(id, "test-standard");

        let retrieved = manager.get_standard(&id).unwrap();
        assert_eq!(retrieved.id, standard.id);
        assert_eq!(retrieved.name, standard.name);
    }

    #[test]
    fn test_list_standards() {
        let manager = DefaultStandardsConfigManager::new();
        let standard1 = create_test_standard();
        let mut standard2 = create_test_standard();
        standard2.id = "test-standard-2".to_string();

        manager.define_standard(standard1).unwrap();
        manager.define_standard(standard2).unwrap();

        let standards = manager.list_standards().unwrap();
        assert_eq!(standards.len(), 2);
    }

    #[test]
    fn test_update_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let mut standard = create_test_standard();
        manager.define_standard(standard.clone()).unwrap();

        standard.name = "Updated Name".to_string();
        manager.update_standard("test-standard", standard.clone()).unwrap();

        let retrieved = manager.get_standard("test-standard").unwrap();
        assert_eq!(retrieved.name, "Updated Name");
    }

    #[test]
    fn test_version_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let changes = vec![VersionChange::RuleAdded("new-rule".to_string())];
        let version = manager.version_standard("test-standard", changes).unwrap();
        assert_eq!(version, "1.0.0");

        let history = manager.get_version_history("test-standard").unwrap();
        // History should have at least 1 entry (the version we just created)
        assert!(history.len() >= 1);
    }

    #[test]
    fn test_create_profile() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![StandardReference {
                standard_id: "test-standard".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            }],
            created_at: None,
            updated_at: None,
        };

        let id = manager.create_profile(profile).unwrap();
        assert_eq!(id, "test-profile");

        let retrieved = manager.get_profile(&id).unwrap();
        assert_eq!(retrieved.id, "test-profile");
    }

    #[test]
    fn test_pin_standard_version() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        manager
            .pin_standard_version("my-project", "test-standard", "1.0.0")
            .unwrap();

        let pinned = manager
            .get_pinned_version("my-project", "test-standard")
            .unwrap();
        assert_eq!(pinned, Some("1.0.0".to_string()));
    }

    #[test]
    fn test_export_to_yaml() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let yaml = manager.export_to_yaml(&["test-standard".to_string()]).unwrap();
        assert!(yaml.contains("test-standard"));
        assert!(yaml.contains("Test Standard"));
    }

    #[test]
    fn test_export_to_json() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let json = manager.export_to_json(&["test-standard".to_string()]).unwrap();
        assert!(json.contains("test-standard"));
        assert!(json.contains("Test Standard"));
    }
}
