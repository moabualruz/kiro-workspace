//! A Rust library demonstrating best practices for public APIs
//!
//! This library provides core functionality for processing data.
//!
//! # Examples
//!
//! ```
//! use rust_library::Processor;
//!
//! let processor = Processor::new();
//! let result = processor.process("hello").unwrap();
//! assert_eq!(result, "HELLO");
//! ```

pub mod error;
pub mod processor;

pub use error::{Error, Result};
pub use processor::Processor;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
