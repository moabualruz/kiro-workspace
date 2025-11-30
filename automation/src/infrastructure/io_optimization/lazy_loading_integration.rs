//! Lazy Loading Integration
//!
//! Provides integration helpers for using the LazyModuleLoader in the startup sequence.
//! Manages module registration and provides utilities for deferred initialization.

use super::lazy_loader::{LazyLoadError, LazyLoadResult, LazyModuleLoader};
use std::sync::Arc;

/// Type alias for module initializer function
pub type ModuleInitializer = (String, Box<dyn Fn() -> LazyLoadResult<()> + Send + Sync>);

/// Lazy loading integration helper
pub struct LazyLoadingIntegration {
    loader: Arc<LazyModuleLoader>,
}

impl LazyLoadingIntegration {
    /// Creates a new lazy loading integration helper
    pub fn new(loader: Arc<LazyModuleLoader>) -> Self {
        Self { loader }
    }

    /// Registers a module for lazy loading
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the module
    /// * `initializer` - Function to initialize the module
    ///
    /// # Errors
    ///
    /// Returns an error if the module is already registered.
    pub fn register_module<F>(&self, name: String, initializer: F) -> LazyLoadResult<()>
    where
        F: Fn() -> LazyLoadResult<()> + Send + Sync + 'static,
    {
        self.loader.register(name, Box::new(initializer))
    }

    /// Ensures a module is loaded
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the module to load
    ///
    /// # Errors
    ///
    /// Returns an error if the module initialization fails.
    pub fn ensure_loaded(&self, name: &str) -> LazyLoadResult<()> {
        self.loader.ensure_loaded(name)
    }

    /// Checks if a module is already loaded
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the module
    ///
    /// # Returns
    ///
    /// Returns true if the module is loaded, false otherwise.
    pub fn is_loaded(&self, name: &str) -> bool {
        self.loader.is_loaded(name)
    }

    /// Gets the underlying loader
    pub fn loader(&self) -> Arc<LazyModuleLoader> {
        Arc::clone(&self.loader)
    }

    /// Registers multiple modules at once
    ///
    /// # Arguments
    ///
    /// * `modules` - Vector of (name, initializer) tuples
    ///
    /// # Errors
    ///
    /// Returns an error if any module registration fails.
    pub fn register_modules(&self, modules: Vec<ModuleInitializer>) -> LazyLoadResult<()> {
        for (name, initializer) in modules {
            self.loader.register(name, initializer)?;
        }
        Ok(())
    }

    /// Ensures multiple modules are loaded
    ///
    /// # Arguments
    ///
    /// * `names` - Names of the modules to load
    ///
    /// # Errors
    ///
    /// Returns an error if any module initialization fails.
    pub fn ensure_modules_loaded(&self, names: &[&str]) -> LazyLoadResult<()> {
        for name in names {
            self.loader.ensure_loaded(name)?;
        }
        Ok(())
    }

    /// Gets the count of registered modules
    pub fn module_count(&self) -> usize {
        self.loader.module_count()
    }

    /// Gets the count of loaded modules
    pub fn loaded_count(&self) -> usize {
        self.loader.initialized_count()
    }
}

impl Clone for LazyLoadingIntegration {
    fn clone(&self) -> Self {
        Self {
            loader: Arc::clone(&self.loader),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc as StdArc;

    #[test]
    fn test_register_module() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        let result = integration.register_module("test_module".to_string(), || Ok(()));
        assert!(result.is_ok());
    }

    #[test]
    fn test_ensure_loaded() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        integration
            .register_module("test_module".to_string(), || Ok(()))
            .unwrap();

        let result = integration.ensure_loaded("test_module");
        assert!(result.is_ok());
        assert!(integration.is_loaded("test_module"));
    }

    #[test]
    fn test_is_loaded() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        integration
            .register_module("test_module".to_string(), || Ok(()))
            .unwrap();

        assert!(!integration.is_loaded("test_module"));

        integration.ensure_loaded("test_module").unwrap();
        assert!(integration.is_loaded("test_module"));
    }

    #[test]
    fn test_register_multiple_modules() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        let modules = vec![
            (
                "module1".to_string(),
                Box::new(|| Ok(())) as Box<dyn Fn() -> LazyLoadResult<()> + Send + Sync>,
            ),
            ("module2".to_string(), Box::new(|| Ok(()))),
            ("module3".to_string(), Box::new(|| Ok(()))),
        ];

        let result = integration.register_modules(modules);
        assert!(result.is_ok());
        assert_eq!(integration.module_count(), 3);
    }

    #[test]
    fn test_ensure_multiple_modules_loaded() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        integration
            .register_module("module1".to_string(), || Ok(()))
            .unwrap();
        integration
            .register_module("module2".to_string(), || Ok(()))
            .unwrap();

        let result = integration.ensure_modules_loaded(&["module1", "module2"]);
        assert!(result.is_ok());
        assert_eq!(integration.loaded_count(), 2);
    }

    #[test]
    fn test_module_initialization_tracking() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration = LazyLoadingIntegration::new(loader);

        let initialized = StdArc::new(AtomicBool::new(false));
        let initialized_clone = StdArc::clone(&initialized);

        integration
            .register_module("test_module".to_string(), move || {
                initialized_clone.store(true, Ordering::SeqCst);
                Ok(())
            })
            .unwrap();

        assert!(!initialized.load(Ordering::SeqCst));

        integration.ensure_loaded("test_module").unwrap();
        assert!(initialized.load(Ordering::SeqCst));
    }

    #[test]
    fn test_clone() {
        let loader = Arc::new(LazyModuleLoader::new());
        let integration1 = LazyLoadingIntegration::new(loader);
        let integration2 = integration1.clone();

        integration1
            .register_module("test_module".to_string(), || Ok(()))
            .unwrap();

        // Both should see the same module
        assert_eq!(integration1.module_count(), 1);
        assert_eq!(integration2.module_count(), 1);
    }
}
