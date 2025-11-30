//! I/O Optimization Module
//!
//! Provides components for optimizing file I/O operations through buffering,
//! batching, and statistics tracking to reduce system calls and improve performance.
//! Also includes lazy loading infrastructure for deferred module initialization.

pub mod config_manager;
pub mod file_operations;
pub mod lazy_loader;
pub mod lazy_loading_integration;
pub mod optimizer;
pub mod startup;
pub mod startup_optimization;
pub mod stats;

#[cfg(test)]
pub mod tests;

pub use config_manager::ConfigurationManager;
pub use file_operations::OptimizedFileOperations;
pub use lazy_loader::{LazyLoadError, LazyLoadResult, LazyModule, LazyModuleLoader};
pub use lazy_loading_integration::LazyLoadingIntegration;
pub use optimizer::{IOOperation, IOOptimizer, OperationType};
pub use startup::{ModuleStatistics, StartupInitializer};
pub use startup_optimization::{StartupOptimizationContext, StartupOptimizationReport};
pub use stats::IOStats;
