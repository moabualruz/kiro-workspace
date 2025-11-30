use crate::infrastructure::standards::configuration::{
    ImportAuditRecord, ImportSource, StandardDefinition, StandardProfile, StandardVersion,
    VersionChange,
};
use crate::infrastructure::standards::pattern_validator::PatternValidator;
use crate::infrastructure::standards::schema_validator::StandardSchemaValidator;
use anyhow::{anyhow, Result};
use chrono::Utc;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

/// Result type for config manager operations
pub type ConfigManagerResult<T> = Result<T>;

/// Type alias for standards storage
type StandardsMap = Arc<RwLock<HashMap<String, StandardDefinition>>>;

/// Type alias for profiles storage
type ProfilesMap = Arc<RwLock<HashMap<String, StandardProfile>>>;

/// Type alias for versions storage
type VersionsMap = Arc<RwLock<HashMap<String, Vec<StandardVersion>>>>;

/// Type alias for pinned versions storage
type PinnedVersionsMap = Arc<RwLock<HashMap<String, HashMap<String, String>>>>;

/// Type alias for audit records storage
type AuditRecordsVec = Arc<RwLock<Vec<ImportAuditRecord>>>;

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
    fn version_standard(
        &self,
        id: &str,
        changes: Vec<VersionChange>,
    ) -> ConfigManagerResult<String>;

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
    fn export_standards(&self, ids: &[String], format: ExportFormat)
        -> ConfigManagerResult<String>;

    /// Pin a project to a specific standard version
    fn pin_standard_version(
        &self,
        project: &str,
        standard_id: &str,
        version: &str,
    ) -> ConfigManagerResult<()>;

    /// Get pinned version for a project
    fn get_pinned_version(
        &self,
        project: &str,
        standard_id: &str,
    ) -> ConfigManagerResult<Option<String>>;
}

/// Export format for standards
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Yaml,
    Json,
}

/// Default implementation of StandardsConfigManager
pub struct DefaultStandardsConfigManager {
    standards: StandardsMap,
    profiles: ProfilesMap,
    versions: VersionsMap,
    pinned_versions: PinnedVersionsMap, // project -> (standard_id -> version)
    import_audit: AuditRecordsVec,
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
        let standards: Vec<StandardDefinition> =
            serde_yaml::from_str(content).map_err(|e| anyhow!("Failed to parse YAML: {}", e))?;

        for standard in standards {
            self.define_standard(standard)?;
        }

        Ok(())
    }

    /// Load standards from JSON string
    pub fn load_from_json(&self, content: &str) -> ConfigManagerResult<()> {
        let standards: Vec<StandardDefinition> =
            serde_json::from_str(content).map_err(|e| anyhow!("Failed to parse JSON: {}", e))?;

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

        serde_yaml::to_string(&standards).map_err(|e| anyhow!("Failed to serialize to YAML: {}", e))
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
            let mut standards = self
                .standards
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on standards: {}", e))?;
            standards.insert(id.clone(), standard.clone());
        }

        // Create initial version
        {
            let mut versions = self
                .versions
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on versions: {}", e))?;
            let version_entry = self.create_initial_version(&standard);
            versions.insert(id.clone(), vec![version_entry]);
        }

        Ok(id)
    }

    fn get_standard(&self, id: &str) -> ConfigManagerResult<StandardDefinition> {
        let standards = self
            .standards
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on standards: {}", e))?;
        standards
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("Standard not found: {}", id))
    }

    fn list_standards(&self) -> ConfigManagerResult<Vec<StandardDefinition>> {
        let standards = self
            .standards
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on standards: {}", e))?;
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
            let mut standards = self
                .standards
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on standards: {}", e))?;
            standards.insert(id.to_string(), updates);
        }

        Ok(())
    }

    fn version_standard(
        &self,
        id: &str,
        changes: Vec<VersionChange>,
    ) -> ConfigManagerResult<String> {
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
            let mut versions = self
                .versions
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on versions: {}", e))?;
            let version_list = versions.entry(id.to_string()).or_default();
            version_list.push(new_version);
        }

        Ok(standard.version)
    }

    fn get_version_history(&self, id: &str) -> ConfigManagerResult<Vec<StandardVersion>> {
        let versions = self
            .versions
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on versions: {}", e))?;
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
            let mut profiles = self
                .profiles
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on profiles: {}", e))?;
            profiles.insert(id.clone(), profile);
        }

        Ok(id)
    }

    fn get_profile(&self, id: &str) -> ConfigManagerResult<StandardProfile> {
        let profiles = self
            .profiles
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on profiles: {}", e))?;
        profiles
            .get(id)
            .cloned()
            .ok_or_else(|| anyhow!("Profile not found: {}", id))
    }

    fn list_profiles(&self) -> ConfigManagerResult<Vec<StandardProfile>> {
        let profiles = self
            .profiles
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on profiles: {}", e))?;
        Ok(profiles.values().cloned().collect())
    }

    fn import_standards(&self, source: &ImportSource) -> ConfigManagerResult<Vec<String>> {
        // For now, we'll just return an error for all import sources
        // In a real implementation, this would handle different source types
        Err(anyhow!("Import from {:?} not yet implemented", source))
    }

    fn export_standards(
        &self,
        ids: &[String],
        format: ExportFormat,
    ) -> ConfigManagerResult<String> {
        match format {
            ExportFormat::Yaml => self.export_to_yaml(ids),
            ExportFormat::Json => self.export_to_json(ids),
        }
    }

    fn pin_standard_version(
        &self,
        project: &str,
        standard_id: &str,
        version: &str,
    ) -> ConfigManagerResult<()> {
        // Verify the standard exists
        self.get_standard(standard_id)?;

        // Store the pinned version
        {
            let mut pinned = self
                .pinned_versions
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on pinned_versions: {}", e))?;
            let project_pins = pinned.entry(project.to_string()).or_default();
            project_pins.insert(standard_id.to_string(), version.to_string());
        }

        Ok(())
    }

    fn get_pinned_version(
        &self,
        project: &str,
        standard_id: &str,
    ) -> ConfigManagerResult<Option<String>> {
        let pinned = self
            .pinned_versions
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on pinned_versions: {}", e))?;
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
            },
            VersionChange::RuleRemoved(rule_id) => {
                removed.push(format!("- Removed rule: {}", rule_id));
            },
            VersionChange::RuleModified { rule_id, change } => {
                modified.push(format!("- Modified rule {}: {}", rule_id, change));
            },
            VersionChange::SeverityChanged {
                rule_id,
                old_severity,
                new_severity,
            } => {
                modified.push(format!(
                    "- Changed severity of {}: {} → {}",
                    rule_id, old_severity, new_severity
                ));
            },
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
