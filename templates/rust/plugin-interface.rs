// Template: Plugin Interface
// Use this template when defining plugin trait contracts
// Replace {{PluginName}} with your plugin name

use std::any::Any;

/// Plugin metadata
#[derive(Debug, Clone)]
pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
}

/// Main plugin trait that all plugins must implement
pub trait {{PluginName}}: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> PluginMetadata;

    /// Initialize the plugin
    fn init(&mut self) -> Result<(), String>;

    /// Execute the plugin with input
    fn execute(&self, input: &str) -> Result<String, String>;

    /// Shutdown the plugin
    fn shutdown(&mut self) -> Result<(), String>;

    /// Get plugin capabilities
    fn capabilities(&self) -> Vec<String> {
        vec![]
    }

    /// Check if plugin supports a capability
    fn supports(&self, capability: &str) -> bool {
        self.capabilities().contains(&capability.to_string())
    }

    /// Cast to Any for downcasting
    fn as_any(&self) -> &dyn Any;
}

/// Plugin registry for managing multiple plugins
pub struct PluginRegistry {
    plugins: Vec<Box<dyn {{PluginName}}>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        PluginRegistry {
            plugins: Vec::new(),
        }
    }

    /// Register a new plugin
    pub fn register(&mut self, mut plugin: Box<dyn {{PluginName}}>) -> Result<(), String> {
        plugin.init()?;
        self.plugins.push(plugin);
        Ok(())
    }

    /// Get plugin by name
    pub fn get(&self, name: &str) -> Option<&dyn {{PluginName}}> {
        self.plugins
            .iter()
            .find(|p| p.metadata().name == name)
            .map(|p| p.as_ref())
    }

    /// Execute plugin by name
    pub fn execute(&self, name: &str, input: &str) -> Result<String, String> {
        self.get(name)
            .ok_or_else(|| format!("Plugin not found: {}", name))?
            .execute(input)
    }

    /// List all registered plugins
    pub fn list(&self) -> Vec<PluginMetadata> {
        self.plugins.iter().map(|p| p.metadata()).collect()
    }

    /// Shutdown all plugins
    pub fn shutdown_all(&mut self) -> Result<(), String> {
        for plugin in &mut self.plugins {
            plugin.shutdown()?;
        }
        Ok(())
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============ Example Plugin Implementation ============

pub struct ExamplePlugin {
    initialized: bool,
}

impl ExamplePlugin {
    pub fn new() -> Self {
        ExamplePlugin {
            initialized: false,
        }
    }
}

impl Default for ExamplePlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl {{PluginName}} for ExamplePlugin {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "example-plugin".to_string(),
            version: "1.0.0".to_string(),
            author: "Your Name".to_string(),
            description: "Example plugin implementation".to_string(),
        }
    }

    fn init(&mut self) -> Result<(), String> {
        self.initialized = true;
        Ok(())
    }

    fn execute(&self, input: &str) -> Result<String, String> {
        if !self.initialized {
            return Err("Plugin not initialized".to_string());
        }

        Ok(format!("Processed: {}", input.to_uppercase()))
    }

    fn shutdown(&mut self) -> Result<(), String> {
        self.initialized = false;
        Ok(())
    }

    fn capabilities(&self) -> Vec<String> {
        vec![
            "process".to_string(),
            "transform".to_string(),
        ]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_metadata() {
        let plugin = ExamplePlugin::new();
        let meta = plugin.metadata();
        assert_eq!(meta.name, "example-plugin");
        assert_eq!(meta.version, "1.0.0");
    }

    #[test]
    fn test_plugin_init() {
        let mut plugin = ExamplePlugin::new();
        assert!(plugin.init().is_ok());
    }

    #[test]
    fn test_plugin_execute_not_initialized() {
        let plugin = ExamplePlugin::new();
        let result = plugin.execute("test");
        assert!(result.is_err());
    }

    #[test]
    fn test_plugin_execute_initialized() {
        let mut plugin = ExamplePlugin::new();
        plugin.init().unwrap();
        let result = plugin.execute("hello");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Processed: HELLO");
    }

    #[test]
    fn test_plugin_capabilities() {
        let plugin = ExamplePlugin::new();
        assert!(plugin.supports("process"));
        assert!(plugin.supports("transform"));
        assert!(!plugin.supports("unknown"));
    }

    #[test]
    fn test_plugin_registry() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(ExamplePlugin::new());
        assert!(registry.register(plugin).is_ok());

        let plugins = registry.list();
        assert_eq!(plugins.len(), 1);
        assert_eq!(plugins[0].name, "example-plugin");
    }

    #[test]
    fn test_plugin_registry_execute() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(ExamplePlugin::new());
        registry.register(plugin).unwrap();

        let result = registry.execute("example-plugin", "test");
        assert!(result.is_ok());
    }

    #[test]
    fn test_plugin_registry_not_found() {
        let registry = PluginRegistry::new();
        let result = registry.execute("nonexistent", "test");
        assert!(result.is_err());
    }
}
