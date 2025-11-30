//! Unit tests for lazy loading startup initialization
//!
//! Tests the StartupInitializer and module registration/loading functionality.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use workspace_tools::infrastructure::io_optimization::{
    LazyLoadError, LazyModuleLoader, StartupInitializer,
};

#[test]
fn test_startup_initializer_creates_successfully() {
    let initializer = StartupInitializer::new();
    assert!(initializer.initialize().is_ok());
}

#[test]
fn test_startup_initializer_registers_all_modules() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.total_registered, 6);
    assert!(stats
        .registered_modules
        .contains(&"llm_integration".to_string()));
    assert!(stats
        .registered_modules
        .contains(&"learning_system".to_string()));
    assert!(stats.registered_modules.contains(&"mcp_server".to_string()));
    assert!(stats
        .registered_modules
        .contains(&"workflow_engine".to_string()));
    assert!(stats
        .registered_modules
        .contains(&"boilerplate_management".to_string()));
    assert!(stats.registered_modules.contains(&"governance".to_string()));
}

#[test]
fn test_startup_initializer_no_modules_loaded_initially() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.total_initialized, 0);
    assert_eq!(stats.pending_modules(), 6);
}

#[test]
fn test_startup_initializer_load_single_module() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    assert!(!initializer.is_module_loaded("llm_integration"));
    initializer.ensure_module_loaded("llm_integration").unwrap();
    assert!(initializer.is_module_loaded("llm_integration"));
}

#[test]
fn test_startup_initializer_load_multiple_modules() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    initializer.ensure_module_loaded("llm_integration").unwrap();
    initializer.ensure_module_loaded("learning_system").unwrap();
    initializer.ensure_module_loaded("mcp_server").unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.total_initialized, 3);
    assert_eq!(stats.pending_modules(), 3);
}

#[test]
fn test_startup_initializer_load_nonexistent_module() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let result = initializer.ensure_module_loaded("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_startup_initializer_module_statistics() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.total_registered, 6);
    assert_eq!(stats.total_initialized, 0);
    assert_eq!(stats.initialization_percentage(), 0.0);

    initializer.ensure_module_loaded("llm_integration").unwrap();
    let stats = initializer.module_statistics();
    assert!(stats.initialization_percentage() > 15.0);
    assert!(stats.initialization_percentage() < 20.0);
}

#[test]
fn test_lazy_module_loader_basic_registration() {
    let loader = LazyModuleLoader::new();
    let result = loader.register("test".to_string(), || Ok(()));
    assert!(result.is_ok());
}

#[test]
fn test_lazy_module_loader_duplicate_registration() {
    let loader = LazyModuleLoader::new();
    loader.register("test".to_string(), || Ok(())).unwrap();
    let result = loader.register("test".to_string(), || Ok(()));
    assert!(result.is_err());
}

#[test]
fn test_lazy_module_loader_ensure_loaded() {
    let loader = LazyModuleLoader::new();
    loader.register("test".to_string(), || Ok(())).unwrap();

    assert!(!loader.is_loaded("test"));
    loader.ensure_loaded("test").unwrap();
    assert!(loader.is_loaded("test"));
}

#[test]
fn test_lazy_module_loader_idempotent_loading() {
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
fn test_lazy_module_loader_initialization_failure() {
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

#[test]
fn test_lazy_module_loader_module_count() {
    let loader = LazyModuleLoader::new();
    assert_eq!(loader.module_count(), 0);

    loader.register("mod1".to_string(), || Ok(())).unwrap();
    assert_eq!(loader.module_count(), 1);

    loader.register("mod2".to_string(), || Ok(())).unwrap();
    assert_eq!(loader.module_count(), 2);
}

#[test]
fn test_lazy_module_loader_initialized_count() {
    let loader = LazyModuleLoader::new();
    loader.register("mod1".to_string(), || Ok(())).unwrap();
    loader.register("mod2".to_string(), || Ok(())).unwrap();

    assert_eq!(loader.initialized_count(), 0);
    loader.ensure_loaded("mod1").unwrap();
    assert_eq!(loader.initialized_count(), 1);
    loader.ensure_loaded("mod2").unwrap();
    assert_eq!(loader.initialized_count(), 2);
}

#[test]
fn test_lazy_module_loader_registered_modules() {
    let loader = LazyModuleLoader::new();
    loader.register("mod1".to_string(), || Ok(())).unwrap();
    loader.register("mod2".to_string(), || Ok(())).unwrap();
    loader.register("mod3".to_string(), || Ok(())).unwrap();

    let modules = loader.registered_modules();
    assert_eq!(modules.len(), 3);
    assert!(modules.contains(&"mod1".to_string()));
    assert!(modules.contains(&"mod2".to_string()));
    assert!(modules.contains(&"mod3".to_string()));
}

#[test]
fn test_lazy_module_loader_initialized_modules() {
    let loader = LazyModuleLoader::new();
    loader.register("mod1".to_string(), || Ok(())).unwrap();
    loader.register("mod2".to_string(), || Ok(())).unwrap();
    loader.register("mod3".to_string(), || Ok(())).unwrap();

    loader.ensure_loaded("mod1").unwrap();
    loader.ensure_loaded("mod3").unwrap();

    let modules = loader.initialized_modules();
    assert_eq!(modules.len(), 2);
    assert!(modules.contains(&"mod1".to_string()));
    assert!(modules.contains(&"mod3".to_string()));
    assert!(!modules.contains(&"mod2".to_string()));
}

#[test]
fn test_lazy_module_loader_clone_shares_state() {
    let loader = LazyModuleLoader::new();
    loader.register("mod1".to_string(), || Ok(())).unwrap();
    loader.ensure_loaded("mod1").unwrap();

    let cloned = loader.clone();
    assert!(cloned.is_loaded("mod1"));
    assert_eq!(cloned.module_count(), 1);
    assert_eq!(cloned.initialized_count(), 1);
}

#[test]
fn test_lazy_module_loader_with_dependencies() {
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
fn test_lazy_module_loader_missing_dependency() {
    let loader = LazyModuleLoader::new();
    loader
        .register_with_dependencies(
            "main".to_string(),
            || Ok(()),
            vec!["missing_dep".to_string()],
        )
        .unwrap();

    let result = loader.ensure_loaded("main");
    assert!(result.is_err());
}

#[test]
fn test_startup_initializer_default() {
    let initializer = StartupInitializer::default();
    assert!(initializer.initialize().is_ok());
}

#[test]
fn test_startup_initializer_lazy_loader_access() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let lazy_loader = initializer.lazy_loader();
    assert_eq!(lazy_loader.module_count(), 6);
}

#[test]
fn test_module_statistics_initialization_percentage() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.initialization_percentage(), 0.0);

    initializer.ensure_module_loaded("llm_integration").unwrap();
    initializer.ensure_module_loaded("learning_system").unwrap();
    initializer.ensure_module_loaded("mcp_server").unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.initialization_percentage(), 50.0);
}

#[test]
fn test_module_statistics_pending_modules() {
    let initializer = StartupInitializer::new();
    initializer.initialize().unwrap();

    let stats = initializer.module_statistics();
    assert_eq!(stats.pending_modules(), 6);

    initializer.ensure_module_loaded("llm_integration").unwrap();
    let stats = initializer.module_statistics();
    assert_eq!(stats.pending_modules(), 5);
}
