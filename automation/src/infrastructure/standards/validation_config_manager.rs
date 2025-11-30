use crate::infrastructure::standards::configuration::Severity;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, RwLock,
};

/// Represents a standards configuration with version, standards map, severity levels, and critical rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsConfig {
    pub version: String,
    pub standards: HashMap<String, LanguageStandards>,
    pub severity_levels: HashMap<String, SeverityLevel>,
    pub critical_rules: Vec<String>,
}

/// Language-specific standards configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageStandards {
    pub language: String,
    pub rules: Vec<StandardRule>,
    pub enabled: bool,
}

/// Standard rule with all necessary information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub pattern: String,
    pub severity: SeverityLevel,
    pub enabled: bool,
    pub parameters: HashMap<String, String>,
}

/// Severity level for violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeverityLevel {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "critical")]
    Critical,
}

impl std::fmt::Display for SeverityLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeverityLevel::Info => write!(f, "info"),
            SeverityLevel::Warning => write!(f, "warning"),
            SeverityLevel::Error => write!(f, "error"),
            SeverityLevel::Critical => write!(f, "critical"),
        }
    }
}

impl SeverityLevel {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "info" => Ok(SeverityLevel::Info),
            "warning" => Ok(SeverityLevel::Warning),
            "error" => Ok(SeverityLevel::Error),
            "critical" => Ok(SeverityLevel::Critical),
            _ => Err(anyhow!("Invalid severity level: {}", s)),
        }
    }
}

impl From<Severity> for SeverityLevel {
    fn from(severity: Severity) -> Self {
        match severity {
            Severity::Info => SeverityLevel::Info,
            Severity::Warning => SeverityLevel::Warning,
            Severity::Error => SeverityLevel::Error,
            Severity::Critical => SeverityLevel::Critical,
        }
    }
}

impl Default for StandardsConfig {
    fn default() -> Self {
        let mut severity_levels = HashMap::new();
        severity_levels.insert("info".to_string(), SeverityLevel::Info);
        severity_levels.insert("warning".to_string(), SeverityLevel::Warning);
        severity_levels.insert("error".to_string(), SeverityLevel::Error);
        severity_levels.insert("critical".to_string(), SeverityLevel::Critical);

        Self {
            version: "1.0.0".to_string(),
            standards: HashMap::new(),
            severity_levels,
            critical_rules: vec![
                "security-*".to_string(),
                "compilation-error".to_string(),
                "type-error".to_string(),
            ],
        }
    }
}

/// Configuration validation result
#[derive(Debug, Clone)]
pub struct ConfigValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Standards Configuration Manager with versioning for hot-reload support
pub struct StandardsConfigurationManager {
    config: Arc<RwLock<Option<StandardsConfig>>>,
    loaded_from: Arc<RwLock<Option<String>>>,
    version: Arc<AtomicU64>,
}

impl StandardsConfigurationManager {
    /// Create a new Standards Configuration Manager
    pub fn new() -> Self {
        Self {
            config: Arc::new(RwLock::new(None)),
            loaded_from: Arc::new(RwLock::new(None)),
            version: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Load configuration from a file (JSON or YAML)
    pub fn load_from_file(&self, path: &Path) -> Result<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read configuration file: {}", e))?;

        let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

        let config = match extension {
            "yaml" | "yml" => self.parse_yaml(&content)?,
            "json" => self.parse_json(&content)?,
            _ => {
                return Err(anyhow!(
                    "Unsupported configuration format: {}. Expected .yaml, .yml, or .json",
                    extension
                ))
            },
        };

        // Validate the configuration
        self.validate_config(&config)?;

        // Store the configuration
        {
            let mut cfg = self
                .config
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on config: {}", e))?;
            *cfg = Some(config);
        }

        {
            let mut loaded = self
                .loaded_from
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on loaded_from: {}", e))?;
            *loaded = Some(path.to_string_lossy().to_string());
        }

        // Increment version to signal configuration change
        self.version.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }

    /// Load configuration from JSON string
    pub fn load_from_json(&self, json: &str) -> Result<()> {
        let config = self.parse_json(json)?;
        self.validate_config(&config)?;

        {
            let mut cfg = self
                .config
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on config: {}", e))?;
            *cfg = Some(config);
        }

        // Increment version to signal configuration change
        self.version.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }

    /// Load configuration from YAML string
    pub fn load_from_yaml(&self, yaml: &str) -> Result<()> {
        let config = self.parse_yaml(yaml)?;
        self.validate_config(&config)?;

        {
            let mut cfg = self
                .config
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on config: {}", e))?;
            *cfg = Some(config);
        }

        // Increment version to signal configuration change
        self.version.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }

    /// Parse JSON configuration
    fn parse_json(&self, json: &str) -> Result<StandardsConfig> {
        let raw: serde_json::Value = serde_json::from_str(json)
            .map_err(|e| anyhow!("Failed to parse JSON configuration: {}", e))?;

        self.build_config_from_json_value(&raw)
    }

    /// Parse YAML configuration
    fn parse_yaml(&self, yaml: &str) -> Result<StandardsConfig> {
        let raw: serde_yaml::Value = serde_yaml::from_str(yaml)
            .map_err(|e| anyhow!("Failed to parse YAML configuration: {}", e))?;

        self.build_config_from_yaml_value(&raw)
    }

    /// Build StandardsConfig from a serde_json::Value
    fn build_config_from_json_value(&self, value: &serde_json::Value) -> Result<StandardsConfig> {
        let version = value
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("1.0.0")
            .to_string();

        let mut standards = HashMap::new();
        if let Some(standards_obj) = value.get("standards").and_then(|v| v.as_object()) {
            for (language, lang_config) in standards_obj {
                let rules = self.parse_json_rules(lang_config)?;
                let enabled = lang_config
                    .get("enabled")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);

                standards.insert(
                    language.clone(),
                    LanguageStandards {
                        language: language.clone(),
                        rules,
                        enabled,
                    },
                );
            }
        }

        let mut severity_levels = HashMap::new();
        if let Some(severity_obj) = value.get("severity_levels").and_then(|v| v.as_object()) {
            for (name, _) in severity_obj {
                if let Ok(level) = SeverityLevel::from_str(name) {
                    severity_levels.insert(name.clone(), level);
                }
            }
        }

        let critical_rules = value
            .get("critical_rules")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        Ok(StandardsConfig {
            version,
            standards,
            severity_levels,
            critical_rules,
        })
    }

    /// Build StandardsConfig from a serde_yaml::Value
    fn build_config_from_yaml_value(&self, value: &serde_yaml::Value) -> Result<StandardsConfig> {
        // Convert YAML to JSON for uniform processing
        let json_value = serde_json::to_value(value)
            .map_err(|e| anyhow!("Failed to convert YAML to JSON: {}", e))?;
        self.build_config_from_json_value(&json_value)
    }

    /// Parse rules from a language configuration
    fn parse_json_rules(&self, lang_config: &serde_json::Value) -> Result<Vec<StandardRule>> {
        let mut rules = Vec::new();

        if let Some(rules_array) = lang_config.get("rules").and_then(|v| v.as_array()) {
            for rule_value in rules_array {
                let rule = self.parse_json_rule(rule_value)?;
                rules.push(rule);
            }
        }

        Ok(rules)
    }

    /// Parse a single rule
    fn parse_json_rule(&self, rule_value: &serde_json::Value) -> Result<StandardRule> {
        let id = rule_value
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Rule missing required field: id"))?
            .to_string();

        let name = rule_value
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Rule missing required field: name"))?
            .to_string();

        let description = rule_value
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let pattern = rule_value
            .get("pattern")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let severity_str = rule_value
            .get("severity")
            .and_then(|v| v.as_str())
            .unwrap_or("warning");

        let severity = SeverityLevel::from_str(severity_str)?;

        let enabled = rule_value
            .get("enabled")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        let mut parameters = HashMap::new();
        if let Some(params_obj) = rule_value.get("parameters").and_then(|v| v.as_object()) {
            for (key, val) in params_obj {
                if let Some(s) = val.as_str() {
                    parameters.insert(key.clone(), s.to_string());
                }
            }
        }

        Ok(StandardRule {
            id,
            name,
            description,
            pattern,
            severity,
            enabled,
            parameters,
        })
    }

    /// Validate the configuration
    fn validate_config(&self, config: &StandardsConfig) -> Result<()> {
        let mut errors = Vec::new();

        // Validate version
        if config.version.is_empty() {
            errors.push("Configuration version cannot be empty".to_string());
        }

        // Validate standards
        for (language, lang_standards) in &config.standards {
            if language.is_empty() {
                errors.push("Language name cannot be empty".to_string());
            }

            // Validate rules
            for rule in &lang_standards.rules {
                if rule.id.is_empty() {
                    errors.push(format!("Rule in language '{}' has empty id", language));
                }
                if rule.name.is_empty() {
                    errors.push(format!("Rule in language '{}' has empty name", language));
                }
                if rule.pattern.is_empty() {
                    errors.push(format!(
                        "Rule '{}' in language '{}' has empty pattern",
                        rule.id, language
                    ));
                }
            }
        }

        // Validate critical rules reference existing rules
        for critical_rule in &config.critical_rules {
            let mut found = false;
            for lang_standards in config.standards.values() {
                if lang_standards.rules.iter().any(|r| {
                    r.id == *critical_rule || r.id.starts_with(&format!("{}*", critical_rule))
                }) {
                    found = true;
                    break;
                }
            }
            if !found && !critical_rule.ends_with('*') {
                errors.push(format!(
                    "Critical rule '{}' does not reference any existing rule",
                    critical_rule
                ));
            }
        }

        if !errors.is_empty() {
            return Err(anyhow!(
                "Configuration validation failed:\n{}",
                errors.join("\n")
            ));
        }

        Ok(())
    }

    /// Get the current configuration
    pub fn get_config(&self) -> Result<StandardsConfig> {
        self.config
            .read()
            .map_err(|e| anyhow!("Failed to acquire read lock on config: {}", e))?
            .clone()
            .ok_or_else(|| anyhow!("No configuration loaded"))
    }

    /// Get standards for a specific language
    pub fn get_language_standards(&self, language: &str) -> Result<LanguageStandards> {
        let config = self.get_config()?;
        config
            .standards
            .get(language)
            .cloned()
            .ok_or_else(|| anyhow!("No standards configured for language: {}", language))
    }

    /// Get a specific rule by ID
    pub fn get_rule(&self, language: &str, rule_id: &str) -> Result<StandardRule> {
        let lang_standards = self.get_language_standards(language)?;
        lang_standards
            .rules
            .iter()
            .find(|r| r.id == rule_id)
            .cloned()
            .ok_or_else(|| anyhow!("Rule not found: {} in language {}", rule_id, language))
    }

    /// Check if a rule is critical
    pub fn is_critical_rule(&self, rule_id: &str) -> Result<bool> {
        let config = self.get_config()?;
        Ok(config.critical_rules.iter().any(|cr| {
            if cr.ends_with('*') {
                rule_id.starts_with(&cr[..cr.len() - 1])
            } else {
                rule_id == cr
            }
        }))
    }

    /// Update configuration (hot-reload)
    pub fn update_config(&self, config: StandardsConfig) -> Result<()> {
        self.validate_config(&config)?;

        {
            let mut cfg = self
                .config
                .write()
                .map_err(|e| anyhow!("Failed to acquire write lock on config: {}", e))?;
            *cfg = Some(config);
        }

        // Increment version to signal configuration change
        self.version.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }

    /// Get the path the configuration was loaded from
    pub fn get_loaded_from(&self) -> Option<String> {
        self.loaded_from.read().ok().and_then(|guard| guard.clone())
    }

    /// Get the current configuration version
    /// This version increments every time the configuration is updated
    pub fn get_version(&self) -> u64 {
        self.version.load(Ordering::SeqCst)
    }

    /// Check if configuration has been updated since the given version
    pub fn has_been_updated_since(&self, version: u64) -> bool {
        self.get_version() != version
    }

    /// Validate a configuration without loading it
    pub fn validate_configuration(&self, config: &StandardsConfig) -> ConfigValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Validate version
        if config.version.is_empty() {
            errors.push("Configuration version cannot be empty".to_string());
        }

        // Validate standards
        for (language, lang_standards) in &config.standards {
            if language.is_empty() {
                errors.push("Language name cannot be empty".to_string());
            }

            if lang_standards.rules.is_empty() {
                warnings.push(format!("Language '{}' has no rules configured", language));
            }

            // Validate rules
            for rule in &lang_standards.rules {
                if rule.id.is_empty() {
                    errors.push(format!("Rule in language '{}' has empty id", language));
                }
                if rule.name.is_empty() {
                    errors.push(format!("Rule in language '{}' has empty name", language));
                }
                if rule.pattern.is_empty() {
                    errors.push(format!(
                        "Rule '{}' in language '{}' has empty pattern",
                        rule.id, language
                    ));
                }
            }
        }

        // Validate critical rules reference existing rules
        for critical_rule in &config.critical_rules {
            let mut found = false;
            for lang_standards in config.standards.values() {
                if lang_standards.rules.iter().any(|r| {
                    r.id == *critical_rule || r.id.starts_with(&format!("{}*", critical_rule))
                }) {
                    found = true;
                    break;
                }
            }
            if !found && !critical_rule.ends_with('*') {
                warnings.push(format!(
                    "Critical rule '{}' does not reference any existing rule",
                    critical_rule
                ));
            }
        }

        ConfigValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        }
    }
}

impl Default for StandardsConfigurationManager {
    fn default() -> Self {
        Self::new()
    }
}
