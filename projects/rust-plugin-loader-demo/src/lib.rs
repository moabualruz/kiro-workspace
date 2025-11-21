//! Plugin Architecture Demo
//!
//! This library demonstrates plugin architecture patterns in Rust.
//! It includes:
//!
//! - Plugin trait definition
//! - Plugin registry
//! - Plugin lifecycle management
//! - Plugin communication

use std::collections::HashMap;
use thiserror::Error;

/// Plugin errors
#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Plugin not found: {0}")]
    NotFound(String),
    #[error("Plugin already registered: {0}")]
    AlreadyRegistered(String),
    #[error("Plugin error: {0}")]
    ExecutionError(String),
}

/// Plugin trait that all plugins must implement
pub trait Plugin: Send + Sync {
    /// Get plugin name
    fn name(&self) -> &str;

    /// Get plugin version
    fn version(&self) -> &str;

    /// Initialize the plugin
    fn init(&self) -> Result<(), PluginError>;

    /// Execute plugin functionality
    fn execute(&self, input: &str) -> Result<String, PluginError>;

    /// Shutdown the plugin
    fn shutdown(&self) -> Result<(), PluginError>;
}

/// Plugin registry for managing plugins
pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn Plugin>>,
}

impl PluginRegistry {
    /// Create a new plugin registry
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }

    /// Register a plugin
    pub fn register(&mut self, plugin: Box<dyn Plugin>) -> Result<(), PluginError> {
        let name = plugin.name().to_string();

        if self.plugins.contains_key(&name) {
            return Err(PluginError::AlreadyRegistered(name));
        }

        plugin.init()?;
        self.plugins.insert(name, plugin);
        Ok(())
    }

    /// Unregister a plugin
    pub fn unregister(&mut self, name: &str) -> Result<(), PluginError> {
        let plugin = self
            .plugins
            .remove(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;

        plugin.shutdown()?;
        Ok(())
    }

    /// Execute a plugin
    pub fn execute(&self, name: &str, input: &str) -> Result<String, PluginError> {
        let plugin = self
            .plugins
            .get(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;

        plugin.execute(input)
    }

    /// List all registered plugins
    pub fn list_plugins(&self) -> Vec<(String, String)> {
        self.plugins
            .iter()
            .map(|(name, plugin)| (name.clone(), plugin.version().to_string()))
            .collect()
    }

    /// Get plugin count
    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// Example plugins

/// Uppercase plugin
pub struct UppercasePlugin;

impl Plugin for UppercasePlugin {
    fn name(&self) -> &str {
        "uppercase"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn init(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Initializing {}", self.name());
        Ok(())
    }

    fn execute(&self, input: &str) -> Result<String, PluginError> {
        Ok(input.to_uppercase())
    }

    fn shutdown(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Shutting down {}", self.name());
        Ok(())
    }
}

/// Reverse plugin
pub struct ReversePlugin;

impl Plugin for ReversePlugin {
    fn name(&self) -> &str {
        "reverse"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn init(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Initializing {}", self.name());
        Ok(())
    }

    fn execute(&self, input: &str) -> Result<String, PluginError> {
        Ok(input.chars().rev().collect())
    }

    fn shutdown(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Shutting down {}", self.name());
        Ok(())
    }
}

/// Word count plugin
pub struct WordCountPlugin;

impl Plugin for WordCountPlugin {
    fn name(&self) -> &str {
        "word-count"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn init(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Initializing {}", self.name());
        Ok(())
    }

    fn execute(&self, input: &str) -> Result<String, PluginError> {
        let count = input.split_whitespace().count();
        Ok(format!("Word count: {}", count))
    }

    fn shutdown(&self) -> Result<(), PluginError> {
        println!("[PLUGIN] Shutting down {}", self.name());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_registry_creation() {
        let registry = PluginRegistry::new();
        assert_eq!(registry.plugin_count(), 0);
    }

    #[test]
    fn test_register_plugin() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(UppercasePlugin);
        assert!(registry.register(plugin).is_ok());
        assert_eq!(registry.plugin_count(), 1);
    }

    #[test]
    fn test_execute_plugin() {
        let mut registry = PluginRegistry::new();
        registry.register(Box::new(UppercasePlugin)).unwrap();

        let result = registry.execute("uppercase", "hello");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "HELLO");
    }

    #[test]
    fn test_multiple_plugins() {
        let mut registry = PluginRegistry::new();
        registry.register(Box::new(UppercasePlugin)).unwrap();
        registry.register(Box::new(ReversePlugin)).unwrap();
        registry.register(Box::new(WordCountPlugin)).unwrap();

        assert_eq!(registry.plugin_count(), 3);
    }

    #[test]
    fn test_list_plugins() {
        let mut registry = PluginRegistry::new();
        registry.register(Box::new(UppercasePlugin)).unwrap();
        registry.register(Box::new(ReversePlugin)).unwrap();

        let plugins = registry.list_plugins();
        assert_eq!(plugins.len(), 2);
    }

    #[test]
    fn test_unregister_plugin() {
        let mut registry = PluginRegistry::new();
        registry.register(Box::new(UppercasePlugin)).unwrap();
        assert_eq!(registry.plugin_count(), 1);

        assert!(registry.unregister("uppercase").is_ok());
        assert_eq!(registry.plugin_count(), 0);
    }

    #[test]
    fn test_plugin_not_found() {
        let registry = PluginRegistry::new();
        let result = registry.execute("nonexistent", "test");
        assert!(result.is_err());
    }
}
