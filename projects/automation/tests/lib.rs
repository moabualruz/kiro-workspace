//! Test library for shared test utilities
//!
//! This library provides common test infrastructure including:
//! - Mock implementations of trait abstractions
//! - Test utilities for dependency injection setup
//! - Common test helpers and fixtures
//!
//! # Usage
//!
//! In your test files, you can import from this library:
//!
//! ```ignore
//! use tests::mocks::MockCodeGenerator;
//! use tests::test_utils::create_test_container;
//! ```

#[path = "common/mocks/mod.rs"]
pub mod mocks;
#[path = "common/properties/mod.rs"]
pub mod properties;
#[path = "common/test_utils/mod.rs"]
pub mod test_utils;
