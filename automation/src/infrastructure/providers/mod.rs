//! Provider infrastructure module
//!
//! Provides implementations of the Provider trait for various AI model providers.
//! Currently includes:
//! - Ollama (local models)
//! - Additional providers can be added here

pub mod ollama;
pub mod registry;

pub use ollama::{OllamaConfig, OllamaProvider};
pub use registry::ProviderRegistry;

/// Create a default provider registry with all available providers
pub fn create_default_registry() -> Result<ProviderRegistry, Box<dyn std::error::Error>> {
    let registry = ProviderRegistry::new();

    // Register Ollama provider
    let ollama_config = OllamaConfig::default();
    let ollama_provider = std::sync::Arc::new(OllamaProvider::new(ollama_config)?);
    registry.register(ollama_provider.clone());

    // Set Ollama as default provider
    registry.set_default("ollama")?;

    Ok(registry)
}
