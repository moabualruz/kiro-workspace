//! Provider registry for managing multiple AI model providers
//!
//! The registry allows registration and discovery of providers by ID,
//! and manages the default provider selection.

use crate::core::abstractions::{Provider, ProviderError, ProviderResult};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

/// Provider registry for managing multiple providers
///
/// The registry maintains a collection of providers and allows:
/// - Registration of new providers
/// - Discovery of providers by ID
/// - Selection of a default provider
/// - Listing all available providers
#[derive(Clone)]
pub struct ProviderRegistry {
    providers: Arc<RwLock<HashMap<String, Arc<dyn Provider>>>>,
    default_provider: Arc<RwLock<Option<String>>>,
}

impl ProviderRegistry {
    /// Create a new provider registry
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(HashMap::new())),
            default_provider: Arc::new(RwLock::new(None)),
        }
    }

    /// Register a provider
    ///
    /// Registers a provider with the registry. If a provider with the same ID
    /// already exists, it will be replaced.
    ///
    /// # Arguments
    ///
    /// * `provider` - Provider to register
    pub fn register(&self, provider: Arc<dyn Provider>) {
        let id = provider.id().to_string();
        let mut providers = self.providers.write();
        providers.insert(id, provider);
    }

    /// Get a provider by ID
    ///
    /// Retrieves a provider from the registry by its ID.
    ///
    /// # Arguments
    ///
    /// * `id` - Provider ID
    ///
    /// # Returns
    ///
    /// Returns the provider if found, or an error if not found.
    pub fn get(&self, id: &str) -> ProviderResult<Arc<dyn Provider>> {
        let providers = self.providers.read();
        providers
            .get(id)
            .cloned()
            .ok_or_else(|| ProviderError::new("PROVIDER_NOT_FOUND", format!("Provider not found: {}", id)))
    }

    /// Get the default provider
    ///
    /// Returns the default provider if one has been set.
    ///
    /// # Returns
    ///
    /// Returns the default provider, or an error if no default is set.
    pub fn get_default(&self) -> ProviderResult<Arc<dyn Provider>> {
        let default_id = self.default_provider.read();
        match default_id.as_ref() {
            Some(id) => self.get(id),
            None => Err(ProviderError::new(
                "NO_DEFAULT_PROVIDER",
                "No default provider set",
            )),
        }
    }

    /// Set the default provider
    ///
    /// Sets which provider should be used as the default.
    ///
    /// # Arguments
    ///
    /// * `id` - Provider ID to set as default
    ///
    /// # Returns
    ///
    /// Returns an error if the provider ID is not found.
    pub fn set_default(&self, id: &str) -> ProviderResult<()> {
        // Verify the provider exists
        self.get(id)?;
        
        let mut default = self.default_provider.write();
        *default = Some(id.to_string());
        Ok(())
    }

    /// List all registered providers
    ///
    /// Returns a list of all registered provider IDs.
    pub fn list_providers(&self) -> Vec<String> {
        let providers = self.providers.read();
        providers.keys().cloned().collect()
    }

    /// Check if a provider is registered
    ///
    /// # Arguments
    ///
    /// * `id` - Provider ID to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the provider is registered, `false` otherwise.
    pub fn has_provider(&self, id: &str) -> bool {
        let providers = self.providers.read();
        providers.contains_key(id)
    }

    /// Unregister a provider
    ///
    /// Removes a provider from the registry.
    ///
    /// # Arguments
    ///
    /// * `id` - Provider ID to unregister
    ///
    /// # Returns
    ///
    /// Returns `true` if the provider was removed, `false` if it wasn't found.
    pub fn unregister(&self, id: &str) -> bool {
        let mut providers = self.providers.write();
        
        // If this was the default provider, clear the default
        if let Some(default_id) = self.default_provider.read().as_ref() {
            if default_id == id {
                *self.default_provider.write() = None;
            }
        }
        
        providers.remove(id).is_some()
    }

    /// Clear all providers
    ///
    /// Removes all providers from the registry.
    pub fn clear(&self) {
        let mut providers = self.providers.write();
        providers.clear();
        *self.default_provider.write() = None;
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    struct MockProvider {
        id: String,
    }

    #[async_trait]
    impl Provider for MockProvider {
        fn id(&self) -> &str {
            &self.id
        }

        fn name(&self) -> &str {
            "Mock Provider"
        }

        async fn models(&self) -> ProviderResult<Vec<crate::core::abstractions::ModelInfo>> {
            Ok(vec![])
        }

        async fn chat(
            &self,
            _request: crate::core::abstractions::ChatRequest,
        ) -> ProviderResult<crate::core::abstractions::ChatResponse> {
            Err(ProviderError::new("NOT_IMPLEMENTED", "Mock provider"))
        }

        async fn chat_stream(
            &self,
            _request: crate::core::abstractions::ChatRequest,
        ) -> ProviderResult<crate::core::abstractions::ChatStream> {
            Err(ProviderError::new("NOT_IMPLEMENTED", "Mock provider"))
        }

        async fn count_tokens(&self, _model: &str, _text: &str) -> ProviderResult<usize> {
            Ok(0)
        }

        async fn health_check(&self) -> ProviderResult<bool> {
            Ok(true)
        }
    }

    #[test]
    fn test_register_and_get_provider() {
        let registry = ProviderRegistry::new();
        let provider = Arc::new(MockProvider {
            id: "test".to_string(),
        });

        registry.register(provider.clone());
        let retrieved = registry.get("test").unwrap();
        assert_eq!(retrieved.id(), "test");
    }

    #[test]
    fn test_get_nonexistent_provider() {
        let registry = ProviderRegistry::new();
        let result = registry.get("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_set_default_provider() {
        let registry = ProviderRegistry::new();
        let provider = Arc::new(MockProvider {
            id: "test".to_string(),
        });

        registry.register(provider);
        registry.set_default("test").unwrap();

        let default = registry.get_default().unwrap();
        assert_eq!(default.id(), "test");
    }

    #[test]
    fn test_list_providers() {
        let registry = ProviderRegistry::new();
        let provider1 = Arc::new(MockProvider {
            id: "test1".to_string(),
        });
        let provider2 = Arc::new(MockProvider {
            id: "test2".to_string(),
        });

        registry.register(provider1);
        registry.register(provider2);

        let providers = registry.list_providers();
        assert_eq!(providers.len(), 2);
        assert!(providers.contains(&"test1".to_string()));
        assert!(providers.contains(&"test2".to_string()));
    }

    #[test]
    fn test_unregister_provider() {
        let registry = ProviderRegistry::new();
        let provider = Arc::new(MockProvider {
            id: "test".to_string(),
        });

        registry.register(provider);
        assert!(registry.has_provider("test"));

        registry.unregister("test");
        assert!(!registry.has_provider("test"));
    }

    #[test]
    fn test_clear_providers() {
        let registry = ProviderRegistry::new();
        let provider = Arc::new(MockProvider {
            id: "test".to_string(),
        });

        registry.register(provider);
        registry.set_default("test").unwrap();

        registry.clear();
        assert_eq!(registry.list_providers().len(), 0);
        assert!(registry.get_default().is_err());
    }
}
