//! Property-based tests for lazy loading correctness
//!
//! **Feature: f15-io-optimization, Property 4: Lazy Loading Correctness**
//! **Validates: Requirements F15-4 (Acceptance Criteria 2)**
//!
//! Property: For any lazy-loaded module, the module SHALL be initialized exactly once
//! on first access, and subsequent accesses SHALL return the same initialized state
//! without re-initialization.

use proptest::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use workspace_tools::infrastructure::io_optimization::{LazyLoadError, LazyModuleLoader};

/// Strategy for generating module names
fn module_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z_][a-z0-9_]{0,19}".prop_map(|s| s.to_string())
}

/// Strategy for generating sequences of unique module names
fn module_names_strategy() -> impl Strategy<Value = Vec<String>> {
    prop::collection::hash_set(module_name_strategy(), 1..10)
        .prop_map(|set| set.into_iter().collect())
}

proptest! {
    /// Property: Module is initialized exactly once on first access
    ///
    /// For any module registered with a lazy loader, calling ensure_loaded
    /// multiple times should result in the initializer being called exactly once.
    #[test]
    fn prop_lazy_module_initialized_exactly_once(
        module_name in module_name_strategy()
    ) {
        let loader = LazyModuleLoader::new();
        let init_count = Arc::new(AtomicUsize::new(0));
        let init_count_clone = Arc::clone(&init_count);

        // Register module with counter
        let result = loader.register(module_name.clone(), move || {
            init_count_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        });
        prop_assert!(result.is_ok());

        // Load module multiple times
        for _ in 0..5 {
            let result = loader.ensure_loaded(&module_name);
            prop_assert!(result.is_ok());
        }

        // Verify initializer was called exactly once
        prop_assert_eq!(init_count.load(Ordering::SeqCst), 1);
    }

    /// Property: Module state is consistent after initialization
    ///
    /// For any module, after calling ensure_loaded, is_loaded should return true
    /// consistently for all subsequent calls.
    #[test]
    fn prop_lazy_module_state_consistent(
        module_name in module_name_strategy()
    ) {
        let loader = LazyModuleLoader::new();
        loader.register(module_name.clone(), || Ok(())).unwrap();

        // Before loading
        prop_assert!(!loader.is_loaded(&module_name));

        // Load module
        loader.ensure_loaded(&module_name).unwrap();

        // After loading, state should be consistent
        for _ in 0..10 {
            prop_assert!(loader.is_loaded(&module_name));
        }
    }

    /// Property: Multiple modules can be loaded independently
    ///
    /// For any set of modules, each module should be initialized independently
    /// and loading one module should not affect the state of others.
    #[test]
    fn prop_multiple_modules_independent(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();
        let init_counts: Vec<Arc<AtomicUsize>> = module_names
            .iter()
            .map(|_| Arc::new(AtomicUsize::new(0)))
            .collect();

        // Register all modules
        for (i, name) in module_names.iter().enumerate() {
            let count = Arc::clone(&init_counts[i]);
            let result = loader.register(name.clone(), move || {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            });
            prop_assert!(result.is_ok());
        }

        // Load each module once
        for name in &module_names {
            let result = loader.ensure_loaded(name);
            prop_assert!(result.is_ok());
        }

        // Verify each module was initialized exactly once
        for count in &init_counts {
            prop_assert_eq!(count.load(Ordering::SeqCst), 1);
        }

        // Verify all modules are loaded
        for name in &module_names {
            prop_assert!(loader.is_loaded(name));
        }
    }

    /// Property: Unregistered modules cannot be loaded
    ///
    /// For any module name that was not registered, ensure_loaded should fail
    /// with ModuleNotFound error.
    #[test]
    fn prop_unregistered_module_fails(
        module_name in module_name_strategy()
    ) {
        let loader = LazyModuleLoader::new();
        let result = loader.ensure_loaded(&module_name);
        prop_assert!(result.is_err());
        match result {
            Err(LazyLoadError::ModuleNotFound(name)) => {
                prop_assert_eq!(name, module_name);
            }
            _ => prop_assert!(false, "Expected ModuleNotFound error"),
        }
    }

    /// Property: Module count reflects registered modules
    ///
    /// For any set of modules registered, module_count should equal the number
    /// of registered modules.
    #[test]
    fn prop_module_count_accurate(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();

        for (i, name) in module_names.iter().enumerate() {
            loader.register(name.clone(), || Ok(())).unwrap();
            prop_assert_eq!(loader.module_count(), i + 1);
        }
    }

    /// Property: Initialized count reflects loaded modules
    ///
    /// For any set of modules, initialized_count should equal the number
    /// of modules that have been loaded.
    #[test]
    fn prop_initialized_count_accurate(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();

        // Register all modules
        for name in &module_names {
            loader.register(name.clone(), || Ok(())).unwrap();
        }

        // Load modules one by one and verify count
        for (i, name) in module_names.iter().enumerate() {
            loader.ensure_loaded(name).unwrap();
            prop_assert_eq!(loader.initialized_count(), i + 1);
        }
    }

    /// Property: Registered modules list is accurate
    ///
    /// For any set of modules registered, registered_modules should return
    /// exactly those modules.
    #[test]
    fn prop_registered_modules_list_accurate(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();

        for name in &module_names {
            loader.register(name.clone(), || Ok(())).unwrap();
        }

        let registered = loader.registered_modules();
        prop_assert_eq!(registered.len(), module_names.len());

        for name in &module_names {
            prop_assert!(registered.contains(name));
        }
    }

    /// Property: Initialized modules list is accurate
    ///
    /// For any set of modules, initialized_modules should return exactly
    /// those modules that have been loaded.
    #[test]
    fn prop_initialized_modules_list_accurate(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();

        for name in &module_names {
            loader.register(name.clone(), || Ok(())).unwrap();
        }

        // Load first half of modules
        let half = module_names.len() / 2;
        for name in module_names.iter().take(half) {
            loader.ensure_loaded(name).unwrap();
        }

        let initialized = loader.initialized_modules();
        prop_assert_eq!(initialized.len(), half);

        for name in module_names.iter().take(half) {
            prop_assert!(initialized.contains(name));
        }

        for name in module_names.iter().skip(half) {
            prop_assert!(!initialized.contains(name));
        }
    }

    /// Property: Failed initialization prevents module from being marked as loaded
    ///
    /// For any module that fails initialization, is_loaded should return false
    /// and subsequent calls to ensure_loaded should fail.
    #[test]
    fn prop_failed_initialization_prevents_loading(
        module_name in module_name_strategy()
    ) {
        let loader = LazyModuleLoader::new();
        loader
            .register(module_name.clone(), || {
                Err(LazyLoadError::InitializationFailed(
                    "Test failure".to_string(),
                ))
            })
            .unwrap();

        let result = loader.ensure_loaded(&module_name);
        prop_assert!(result.is_err());
        prop_assert!(!loader.is_loaded(&module_name));
    }

    /// Property: Cloned loader shares state
    ///
    /// For any loader with registered and loaded modules, cloning the loader
    /// should preserve the state of registered and loaded modules.
    #[test]
    fn prop_cloned_loader_shares_state(
        module_names in module_names_strategy()
    ) {
        let loader = LazyModuleLoader::new();

        for name in &module_names {
            loader.register(name.clone(), || Ok(())).unwrap();
        }

        // Load first half
        let half = module_names.len() / 2;
        for name in module_names.iter().take(half) {
            loader.ensure_loaded(name).unwrap();
        }

        // Clone loader
        let cloned = loader.clone();

        // Verify cloned loader has same state
        prop_assert_eq!(cloned.module_count(), loader.module_count());
        prop_assert_eq!(cloned.initialized_count(), loader.initialized_count());

        for name in module_names.iter().take(half) {
            prop_assert!(cloned.is_loaded(name));
        }

        for name in module_names.iter().skip(half) {
            prop_assert!(!cloned.is_loaded(name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lazy_loading_basic() {
        let loader = LazyModuleLoader::new();
        loader.register("test".to_string(), || Ok(())).unwrap();
        assert!(!loader.is_loaded("test"));
        loader.ensure_loaded("test").unwrap();
        assert!(loader.is_loaded("test"));
    }

    #[test]
    fn test_lazy_loading_initialization_count() {
        let counter = Arc::new(AtomicUsize::new(0));
        let counter_clone = Arc::clone(&counter);

        let loader = LazyModuleLoader::new();
        loader
            .register("test".to_string(), move || {
                counter_clone.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
            .unwrap();

        loader.ensure_loaded("test").unwrap();
        loader.ensure_loaded("test").unwrap();
        loader.ensure_loaded("test").unwrap();

        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_lazy_loading_multiple_modules() {
        let loader = LazyModuleLoader::new();
        loader.register("mod1".to_string(), || Ok(())).unwrap();
        loader.register("mod2".to_string(), || Ok(())).unwrap();
        loader.register("mod3".to_string(), || Ok(())).unwrap();

        assert_eq!(loader.module_count(), 3);
        assert_eq!(loader.initialized_count(), 0);

        loader.ensure_loaded("mod1").unwrap();
        assert_eq!(loader.initialized_count(), 1);

        loader.ensure_loaded("mod2").unwrap();
        assert_eq!(loader.initialized_count(), 2);

        loader.ensure_loaded("mod3").unwrap();
        assert_eq!(loader.initialized_count(), 3);
    }

    #[test]
    fn test_lazy_loading_unregistered_module() {
        let loader = LazyModuleLoader::new();
        let result = loader.ensure_loaded("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_lazy_loading_failed_initialization() {
        let loader = LazyModuleLoader::new();
        loader
            .register("failing".to_string(), || {
                Err(LazyLoadError::InitializationFailed(
                    "Test failure".to_string(),
                ))
            })
            .unwrap();

        let result = loader.ensure_loaded("failing");
        assert!(result.is_err());
        assert!(!loader.is_loaded("failing"));
    }
}
