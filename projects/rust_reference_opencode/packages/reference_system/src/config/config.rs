//! Config module - Configuration management and loading system
//!
//! Translated from: packages/opencode/src/config/config.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

// use crate::util::log::Log;
// use crate::util::filesystem::Filesystem;
// use crate::global::Global;
// use crate::flag::flag::Flag;
// use crate::project::instance::Instance;
// use crate::config::markdown::ConfigMarkdown;

/// Configuration information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigInfo {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub agent: HashMap<String, Value>,
    #[serde(default)]
    pub mode: HashMap<String, Value>,
    #[serde(default)]
    pub plugin: Vec<String>,
    #[serde(default)]
    pub command: HashMap<String, Value>,
    #[serde(default)]
    pub permission: HashMap<String, Value>,
    #[serde(default)]
    pub keybinds: HashMap<String, Value>,
    #[serde(default)]
    pub share: Option<String>,
    #[serde(default)]
    pub autoshare: Option<bool>,
    #[serde(default)]
    pub tools: HashMap<String, bool>,
    #[serde(default)]
    pub mcp: HashMap<String, Value>,
    #[serde(default)]
    pub lsp: Option<Value>,
    #[serde(default)]
    pub experimental: Option<HashMap<String, Value>>,
    #[serde(default)]
    pub default_agent: Option<String>,
}

/// Config state containing loaded configuration and directories
#[derive(Debug, Clone)]
pub struct ConfigState {
    pub config: ConfigInfo,
    pub directories: Vec<String>,
}

/// Config namespace - manages configuration loading and merging
pub mod config {
    use super::*;

    // const LOG: Log = Log::create("config");

    /// Global config state
    static CONFIG_STATE: Mutex<Option<Arc<ConfigState>>> = Mutex::new(None);

    /// Load global configuration
    pub async fn load_global() -> Result<ConfigInfo, Box<dyn std::error::Error + Send + Sync>> {
        // Simplified - would load from various sources
        Ok(ConfigInfo {
            username: Some("default".to_string()),
            agent: HashMap::new(),
            mode: HashMap::new(),
            plugin: Vec::new(),
            command: HashMap::new(),
            permission: HashMap::new(),
            keybinds: HashMap::new(),
            share: None,
            autoshare: None,
            tools: HashMap::new(),
            mcp: HashMap::new(),
            lsp: None,
            experimental: None,
            default_agent: Some("build".to_string()),
        })
    }

    /// Load configuration from file
    pub async fn load_from_file(file_path: &str) -> Result<ConfigInfo, Box<dyn std::error::Error + Send + Sync>> {
        // Simplified - would parse JSON/JSONC files
        if Path::new(file_path).exists() {
            let content = std::fs::read_to_string(file_path)?;
            let config: ConfigInfo = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            Ok(ConfigInfo {
                username: None,
                agent: HashMap::new(),
                mode: HashMap::new(),
                plugin: Vec::new(),
                command: HashMap::new(),
                permission: HashMap::new(),
                keybinds: HashMap::new(),
                share: None,
                autoshare: None,
                tools: HashMap::new(),
                mcp: HashMap::new(),
                lsp: None,
                experimental: None,
                default_agent: None,
            })
        }
    }

    /// Merge configurations with plugin array concatenation
    fn merge_with_plugins(target: &mut ConfigInfo, source: &ConfigInfo) {
        // Merge basic fields
        if let Some(username) = &source.username {
            target.username = Some(username.clone());
        }
        if source.default_agent.is_some() {
            target.default_agent = source.default_agent.clone();
        }
        if source.share.is_some() {
            target.share = source.share.clone();
        }
        if source.lsp.is_some() {
            target.lsp = source.lsp.clone();
        }

        // Merge maps
        for (key, value) in &source.agent {
            target.agent.insert(key.clone(), value.clone());
        }
        for (key, value) in &source.mode {
            target.mode.insert(key.clone(), value.clone());
        }
        for (key, value) in &source.command {
            target.command.insert(key.clone(), value.clone());
        }
        for (key, value) in &source.permission {
            target.permission.insert(key.clone(), value.clone());
        }
        for (key, value) in &source.keybinds {
            target.keybinds.insert(key.clone(), value.clone());
        }
        for (key, value) in &source.tools {
            target.tools.insert(key.clone(), *value);
        }
        for (key, value) in &source.mcp {
            target.mcp.insert(key.clone(), value.clone());
        }

        // Concatenate plugin arrays
        let mut plugin_set: std::collections::HashSet<String> = target.plugin.iter().cloned().collect();
        for plugin in &source.plugin {
            plugin_set.insert(plugin.clone());
        }
        target.plugin = plugin_set.into_iter().collect();
    }

    /// Get current configuration
    pub async fn get() -> Result<ConfigInfo, Box<dyn std::error::Error + Send + Sync>> {
        let mut state = CONFIG_STATE.lock().await;
        if let Some(ref config_state) = *state {
            return Ok(config_state.config.clone());
        }

        // Load global config
        let mut config = load_global().await?;

        // Load from config files in various locations
        let config_files = vec![
            "opencode.jsonc",
            "opencode.json",
        ];

        let search_dirs = vec![
            ".".to_string(), // Current directory
            // Would add more directories like home, etc.
        ];

        for dir in search_dirs {
            for file in &config_files {
                let file_path = Path::new(&dir).join(file);
                if file_path.exists() {
                    let file_config = load_from_file(file_path.to_str().unwrap()).await?;
                    merge_with_plugins(&mut config, &file_config);
                }
            }
        }

        // Set defaults
        if config.username.is_none() {
            config.username = Some("user".to_string());
        }

        let config_state = ConfigState {
            config,
            directories: search_dirs,
        };

        *state = Some(Arc::new(config_state));
        Ok(state.as_ref().unwrap().config.clone())
    }

    /// Permission level enum
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum Permission {
        Allow,
        Deny,
        Ask,
    }

    /// Invalid config error
    #[derive(Debug)]
    pub struct InvalidConfigError {
        pub path: String,
        pub message: String,
    }

    impl std::fmt::Display for InvalidConfigError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Invalid config at {}: {}", self.path, self.message)
        }
    }

    impl std::error::Error for InvalidConfigError {}
}

// Re-export main types and functions
pub use config::*;