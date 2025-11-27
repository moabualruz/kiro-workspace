//! Startup Initialization with Lazy Loading
//!
//! Manages the startup sequence and lazy loading of non-critical modules.
//! Provides a centralized place to register and manage lazy-loaded modules.

use super::lazy_loader::{LazyLoadError, LazyLoadResult, LazyModuleLoader};
use std::sync::Arc;

/// Startup initializer that manages lazy loading of modules
pub struct StartupInitializer {
    lazy_loader: Arc<LazyModuleLoader>,
}

impl StartupInitializer {
    /// Creates a new startup initializer
    pub fn new() -> Self {
        Self {
            lazy_loader: Arc::new(LazyModuleLoader::new()),
        }
    }

    /// Initializes the startup sequence with lazy loading
    pub fn initialize(&self) -> LazyLoadResult<()> {
        // Register non-critical modules for lazy loading
        self.register_lazy_modules()?;
        Ok(())
    }

    /// Registers all non-critical modules for lazy loading
    fn register_lazy_modules(&self) -> LazyLoadResult<()> {
        // Register LLM integration module
        self.lazy_loader.register(
            "llm_integration".to_string(),
            || {
                // Placeholder for LLM integration initialization
                // In a real implementation, this would initialize LLM clients
                Ok(())
            },
        )?;

        // Register learning system module
        self.lazy_loader.register(
            "learning_system".to_string(),
            || {
                // Placeholder for learning system initialization
                // In a real implementation, this would initialize learning models
                Ok(())
            },
        )?;

        // Register MCP server module
        self.lazy_loader.register(
            "mcp_server".to_string(),
            || {
                // Placeholder for MCP server initialization
                // In a real implementation, this would initialize server infrastructure
                Ok(())
            },
        )?;

        // Register workflow engine module
        self.lazy_loader.register(
            "workflow_engine".to_string(),
            || {
                // Placeholder for workflow engine initialization
                // In a real implementation, this would initialize workflow orchestration
                Ok(())
            },
        )?;

        // Register boilerplate management module
        self.lazy_loader.register(
            "boilerplate_management".to_string(),
            || {
                // Placeholder for boilerplate management initialization
                // In a real implementation, this would scan boilerplate directories
                Ok(())
            },
        )?;

        // Register governance module
        self.lazy_loader.register(
            "governance".to_string(),
            || {
                // Placeholder for governance initialization
                // In a real implementation, this would initialize governance rules
                Ok(())
            },
        )?;

        Ok(())
    }

    /// Ensures a module is loaded before use
    pub fn ensure_module_loaded(&self, module_name: &str) -> LazyLoadResult<()> {
        self.lazy_loader.ensure_loaded(module_name)
    }

    /// Checks if a module is already loaded
    pub fn is_module_loaded(&self, module_name: &str) -> bool {
        self.lazy_loader.is_loaded(module_name)
    }

    /// Returns the lazy module loader for direct access
    pub fn lazy_loader(&self) -> Arc<LazyModuleLoader> {
        Arc::clone(&self.lazy_loader)
    }

    /// Returns statistics about registered and loaded modules
    pub fn module_statistics(&self) -> ModuleStatistics {
        ModuleStatistics {
            total_registered: self.lazy_loader.module_count(),
            total_initialized: self.lazy_loader.initialized_count(),
            registered_modules: self.lazy_loader.registered_modules(),
            initialized_modules: self.lazy_loader.initialized_modules(),
        }
    }
}

impl Default for StartupInitializer {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about module loading
#[derive(Debug, Clone)]
pub struct ModuleStatistics {
    /// Total number of registered modules
    pub total_registered: usize,
    /// Total number of initialized modules
    pub total_initialized: usize,
    /// List of registered module names
    pub registered_modules: Vec<String>,
    /// List of initialized module names
    pub initialized_modules: Vec<String>,
}

impl ModuleStatistics {
    /// Returns the number of modules still pending initialization
    pub fn pending_modules(&self) -> usize {
        self.total_registered - self.total_initialized
    }

    /// Returns the percentage of modules that have been initialized
    pub fn initialization_percentage(&self) -> f64 {
        if self.total_registered == 0 {
            0.0
        } else {
            (self.total_initialized as f64 / self.total_registered as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_startup_initializer_creation() {
        let initializer = StartupInitializer::new();
        assert!(initializer.lazy_loader.module_count() == 0);
    }

    #[test]
    fn test_startup_initializer_initialization() {
        let initializer = StartupInitializer::new();
        let result = initializer.initialize();
        assert!(result.is_ok());
        assert_eq!(initializer.lazy_loader.module_count(), 6);
    }

    #[test]
    fn test_module_statistics() {
        let initializer = StartupInitializer::new();
        initializer.initialize().unwrap();

        let stats = initializer.module_statistics();
        assert_eq!(stats.total_registered, 6);
        assert_eq!(stats.total_initialized, 0);
        assert_eq!(stats.pending_modules(), 6);
        assert_eq!(stats.initialization_percentage(), 0.0);
    }

    #[test]
    fn test_ensure_module_loaded() {
        let initializer = StartupInitializer::new();
        initializer.initialize().unwrap();

        assert!(!initializer.is_module_loaded("llm_integration"));
        let result = initializer.ensure_module_loaded("llm_integration");
        assert!(result.is_ok());
        assert!(initializer.is_module_loaded("llm_integration"));
    }

    #[test]
    fn test_module_statistics_after_loading() {
        let initializer = StartupInitializer::new();
        initializer.initialize().unwrap();

        initializer.ensure_module_loaded("llm_integration").unwrap();
        initializer.ensure_module_loaded("learning_system").unwrap();

        let stats = initializer.module_statistics();
        assert_eq!(stats.total_registered, 6);
        assert_eq!(stats.total_initialized, 2);
        assert_eq!(stats.pending_modules(), 4);
        assert!(stats.initialization_percentage() > 30.0);
        assert!(stats.initialization_percentage() < 40.0);
    }

    #[test]
    fn test_ensure_nonexistent_module() {
        let initializer = StartupInitializer::new();
        initializer.initialize().unwrap();

        let result = initializer.ensure_module_loaded("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_default_initializer() {
        let initializer = StartupInitializer::default();
        assert!(initializer.initialize().is_ok());
    }
}
