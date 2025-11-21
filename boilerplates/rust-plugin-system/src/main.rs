use anyhow::Result;
use std::any::Any;

/// Plugin trait
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String>;
    fn as_any(&self) -> &dyn Any;
}

/// Plugin registry
pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        PluginRegistry {
            plugins: Vec::new(),
        }
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn execute(&self, name: &str, input: &str) -> Result<String> {
        self.plugins
            .iter()
            .find(|p| p.name() == name)
            .ok_or_else(|| anyhow::anyhow!("Plugin not found: {}", name))?
            .execute(input)
    }

    pub fn list(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Example plugin
struct ExamplePlugin;

impl Plugin for ExamplePlugin {
    fn name(&self) -> &str {
        "example"
    }

    fn execute(&self, input: &str) -> Result<String> {
        Ok(format!("Processed: {}", input.to_uppercase()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn main() -> Result<()> {
    let mut registry = PluginRegistry::new();
    registry.register(Box::new(ExamplePlugin));

    println!("Available plugins: {:?}", registry.list());

    let result = registry.execute("example", "hello")?;
    println!("Result: {}", result);

    Ok(())
}
