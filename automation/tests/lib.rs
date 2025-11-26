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

pub mod mocks;
pub mod test_utils;
pub mod properties;
