//! Mock implementations for testing
//!
//! Provides mock implementations of trait abstractions to enable isolated unit testing
//! without external dependencies. These mocks can be configured to simulate various
//! behaviors and verify that high-level modules interact correctly with abstractions.
//!
//! # Architecture
//!
//! Mock implementations follow the same trait contracts as production implementations,
//! allowing them to be used interchangeably in tests through dependency injection.
//!
//! # Mocks Available
//!
//! - [`MockCodeGenerator`]: Mock implementation of `CodeGenerator` trait
//! - [`MockStandardsValidator`]: Mock implementation of `StandardsValidator` trait
//! - [`MockStorageProvider`]: Mock implementation of `StorageProvider` trait
//!
//! # Example
//!
//! ```ignore
//! use tests::mocks::MockCodeGenerator;
//! use std::sync::Arc;
//!
//! #[tokio::test]
//! async fn test_with_mock() {
//!     let mock = Arc::new(MockCodeGenerator::new());
//!     let result = mock.generate(config, context).await;
//!     assert!(result.is_ok());
//! }
//! ```

pub mod mock_code_generator;
pub mod mock_standards_validator;
pub mod mock_storage_provider;

// Re-export mocks for convenient access
pub use mock_code_generator::MockCodeGenerator;
pub use mock_standards_validator::MockStandardsValidator;
pub use mock_storage_provider::MockStorageProvider;
