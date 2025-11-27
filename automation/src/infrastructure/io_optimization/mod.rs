//! I/O Optimization Module
//!
//! Provides components for optimizing file I/O operations through buffering,
//! batching, and statistics tracking to reduce system calls and improve performance.
//! Also includes lazy loading infrastructure for deferred module initialization.

pub mod lazy_loader;
pub mod optimizer;
pub mod stats;

pub use lazy_loader::{LazyLoadError, LazyLoadResult, LazyModule, LazyModuleLoader};
pub use optimizer::{IOOptimizer, IOOperation, OperationType};
pub use stats::IOStats;
