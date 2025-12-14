//! Lazy Module Loader
//!
//! Implements lazy loading for non-critical modules and resources.
//! Modules are registered with initializer functions and loaded on-demand
//! on first access, with state tracking to prevent re-initialization.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Error type for lazy loading operations
#[derive(Debug, Clone)]
pub enum LazyLoadError {
    /// Module initialization failed
    InitializationFailed(String),
    /// Module not found
    ModuleNotFound(String),
    /// Module dependency not met
    DependencyNotMet(String),
}

impl std::fmt::Display for LazyLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LazyLoadError::InitializationFailed(msg) => write!(f, "Initialization failed: {}", msg),
            LazyLoadError::ModuleNotFound(name) => write!(f, "Module not found: {}", name),
            LazyLoadError::DependencyNotMet(name) => write!(f, "Dependency not met: {}", name),
        }
    }
}

impl std::error::Error for LazyLoadError {}

/// Result type for lazy loading operations
pub type LazyLoadResult<T> = Result<T, LazyLoadError>;

/// Represents a lazy-loadable module with its initializer function
pub struct LazyModule {
    /// Module name
    pub name: String,
    /// Initializer function that returns Result
    initializer: Box<dyn Fn() -> LazyLoadResult<()> + Send + Sync>,
    /// Whether the module has been initialized
    initialized: bool,
    /// Optional dependencies that must be loaded first
    dependencies: Vec<String>,
}

impl LazyModule {
    /// Creates a new lazy module
    pub fn new<F>(name: String, initializer: F) -> Self
    where
        F: Fn() -> LazyLoadResult<()> + Send + Sync + 'static,
    {
        Self {
            name,
            initializer: Box::new(initializer),
            initialized: false,
            dependencies: Vec::new(),
        }
    }

    /// Creates a new lazy module with dependencies
    pub fn with_dependencies<F>(name: String, initializer: F, dependencies: Vec<String>) -> Self
    where
        F: Fn() -> LazyLoadResult<()> + Send + Sync + 'static,
    {
        Self {
            name,
            initializer: Box::new(initializer),
            initialized: false,
            dependencies,
        }
    }

    /// Initializes the module by calling its initializer function
    fn initialize(&mut self) -> LazyLoadResult<()> {
        (self.initializer)()?;
        self.initialized = true;
        Ok(())
    }

    /// Returns whether the module has been initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Returns the module's dependencies
    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }
}

/// Lazy Module Loader
///
/// Manages lazy loading of modules with on-demand initialization.
/// Tracks initialization state and prevents re-initialization.
pub struct LazyModuleLoader {
    /// Map of module names to lazy modules
    modules: Arc<Mutex<HashMap<String, LazyModule>>>,
    /// Set of initialized module names
    initialized: Arc<Mutex<HashSet<String>>>,
}

impl LazyModuleLoader {
    /// Creates a new lazy module loader
    pub fn new() -> Self {
        Self {
            modules: Arc::new(Mutex::new(HashMap::new())),
            initialized: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    /// Registers a new lazy module
    pub fn register<F>(&self, name: String, initializer: F) -> LazyLoadResult<()>
    where
        F: Fn() -> LazyLoadResult<()> + Send + Sync + 'static,
    {
        let mut modules = self.modules.lock().unwrap();
        if modules.contains_key(&name) {
            return Err(LazyLoadError::InitializationFailed(format!(
                "Module '{}' already registered",
                name
            )));
        }
        modules.insert(name.clone(), LazyModule::new(name, initializer));
        Ok(())
    }

    /// Registers a new lazy module with dependencies
    pub fn register_with_dependencies<F>(
        &self,
        name: String,
        initializer: F,
        dependencies: Vec<String>,
    ) -> LazyLoadResult<()>
    where
        F: Fn() -> LazyLoadResult<()> + Send + Sync + 'static,
    {
        let mut modules = self.modules.lock().unwrap();
        if modules.contains_key(&name) {
            return Err(LazyLoadError::InitializationFailed(format!(
                "Module '{}' already registered",
                name
            )));
        }
        modules.insert(
            name.clone(),
            LazyModule::with_dependencies(name, initializer, dependencies),
        );
        Ok(())
    }

    /// Ensures a module is loaded, initializing it if necessary
    pub fn ensure_loaded(&self, name: &str) -> LazyLoadResult<()> {
        // Check if already initialized
        {
            let initialized = self.initialized.lock().unwrap();
            if initialized.contains(name) {
                return Ok(());
            }
        }

        // Get the module and check dependencies
        let dependencies = {
            let modules = self.modules.lock().unwrap();
            let module = modules
                .get(name)
                .ok_or_else(|| LazyLoadError::ModuleNotFound(name.to_string()))?;

            module.dependencies().to_vec()
        };

        // Load dependencies first
        for dep in dependencies {
            self.ensure_loaded(&dep)?;
        }

        // Initialize the module
        {
            let mut modules = self.modules.lock().unwrap();
            let module = modules
                .get_mut(name)
                .ok_or_else(|| LazyLoadError::ModuleNotFound(name.to_string()))?;

            if !module.is_initialized() {
                module.initialize()?;
            }
        }

        // Mark as initialized
        {
            let mut initialized = self.initialized.lock().unwrap();
            initialized.insert(name.to_string());
        }

        Ok(())
    }

    /// Checks if a module is loaded
    pub fn is_loaded(&self, name: &str) -> bool {
        let initialized = self.initialized.lock().unwrap();
        initialized.contains(name)
    }

    /// Returns the list of all registered modules
    pub fn registered_modules(&self) -> Vec<String> {
        let modules = self.modules.lock().unwrap();
        modules.keys().cloned().collect()
    }

    /// Returns the list of initialized modules
    pub fn initialized_modules(&self) -> Vec<String> {
        let initialized = self.initialized.lock().unwrap();
        initialized.iter().cloned().collect()
    }

    /// Returns the number of registered modules
    pub fn module_count(&self) -> usize {
        let modules = self.modules.lock().unwrap();
        modules.len()
    }

    /// Returns the number of initialized modules
    pub fn initialized_count(&self) -> usize {
        let initialized = self.initialized.lock().unwrap();
        initialized.len()
    }
}

impl Default for LazyModuleLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for LazyModuleLoader {
    fn clone(&self) -> Self {
        Self {
            modules: Arc::clone(&self.modules),
            initialized: Arc::clone(&self.initialized),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc as StdArc;

    #[test]
    fn test_register_module() {
        let loader = LazyModuleLoader::new();
        let result = loader.register("test_module".to_string(), || Ok(()));
        assert!(result.is_ok());
    }

    #[test]
    fn test_register_duplicate_module() {
        let loader = LazyModuleLoader::new();
        loader
            .register("test_module".to_string(), || Ok(()))
            .unwrap();
        let result = loader.register("test_module".to_string(), || Ok(()));
        assert!(result.is_err());
    }

    #[test]
    fn test_ensure_loaded() {
        let loader = LazyModuleLoader::new();
        loader
            .register("test_module".to_string(), || Ok(()))
            .unwrap();
        assert!(!loader.is_loaded("test_module"));
        loader.ensure_loaded("test_module").unwrap();
        assert!(loader.is_loaded("test_module"));
    }

    #[test]
    fn test_ensure_loaded_idempotent() {
        let counter = StdArc::new(AtomicUsize::new(0));
        let counter_clone = StdArc::clone(&counter);

        let loader = LazyModuleLoader::new();
        loader
            .register("test_module".to_string(), move || {
                counter_clone.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
            .unwrap();

        loader.ensure_loaded("test_module").unwrap();
        loader.ensure_loaded("test_module").unwrap();
        loader.ensure_loaded("test_module").unwrap();

        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_module_not_found() {
        let loader = LazyModuleLoader::new();
        let result = loader.ensure_loaded("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_registered_modules() {
        let loader = LazyModuleLoader::new();
        loader.register("module1".to_string(), || Ok(())).unwrap();
        loader.register("module2".to_string(), || Ok(())).unwrap();
        loader.register("module3".to_string(), || Ok(())).unwrap();

        let modules = loader.registered_modules();
        assert_eq!(modules.len(), 3);
        assert!(modules.contains(&"module1".to_string()));
        assert!(modules.contains(&"module2".to_string()));
        assert!(modules.contains(&"module3".to_string()));
    }

    #[test]
    fn test_initialized_modules() {
        let loader = LazyModuleLoader::new();
        loader.register("module1".to_string(), || Ok(())).unwrap();
        loader.register("module2".to_string(), || Ok(())).unwrap();

        loader.ensure_loaded("module1").unwrap();
        let initialized = loader.initialized_modules();
        assert_eq!(initialized.len(), 1);
        assert!(initialized.contains(&"module1".to_string()));
    }

    #[test]
    fn test_module_count() {
        let loader = LazyModuleLoader::new();
        assert_eq!(loader.module_count(), 0);
        loader.register("module1".to_string(), || Ok(())).unwrap();
        assert_eq!(loader.module_count(), 1);
        loader.register("module2".to_string(), || Ok(())).unwrap();
        assert_eq!(loader.module_count(), 2);
    }

    #[test]
    fn test_initialized_count() {
        let loader = LazyModuleLoader::new();
        loader.register("module1".to_string(), || Ok(())).unwrap();
        loader.register("module2".to_string(), || Ok(())).unwrap();

        assert_eq!(loader.initialized_count(), 0);
        loader.ensure_loaded("module1").unwrap();
        assert_eq!(loader.initialized_count(), 1);
        loader.ensure_loaded("module2").unwrap();
        assert_eq!(loader.initialized_count(), 2);
    }

    #[test]
    fn test_initialization_failure() {
        let loader = LazyModuleLoader::new();
        loader
            .register("failing_module".to_string(), || {
                Err(LazyLoadError::InitializationFailed(
                    "Test failure".to_string(),
                ))
            })
            .unwrap();

        let result = loader.ensure_loaded("failing_module");
        assert!(result.is_err());
        assert!(!loader.is_loaded("failing_module"));
    }

    #[test]
    fn test_dependencies() {
        let loader = LazyModuleLoader::new();
        loader.register("dep1".to_string(), || Ok(())).unwrap();
        loader.register("dep2".to_string(), || Ok(())).unwrap();
        loader
            .register_with_dependencies(
                "main".to_string(),
                || Ok(()),
                vec!["dep1".to_string(), "dep2".to_string()],
            )
            .unwrap();

        loader.ensure_loaded("main").unwrap();
        assert!(loader.is_loaded("main"));
        assert!(loader.is_loaded("dep1"));
        assert!(loader.is_loaded("dep2"));
    }

    #[test]
    fn test_clone() {
        let loader = LazyModuleLoader::new();
        loader.register("module1".to_string(), || Ok(())).unwrap();
        loader.ensure_loaded("module1").unwrap();

        let cloned = loader.clone();
        assert!(cloned.is_loaded("module1"));
        assert_eq!(cloned.module_count(), 1);
    }
}
