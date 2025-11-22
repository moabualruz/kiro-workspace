//! Shared Utilities
//!
//! This module contains shared utility functions and types used across the application:
//! - Color utilities for terminal output
//! - Execution utilities for running commands
//! - Filesystem utilities for file operations
//! - Project utilities for project management

pub mod colors;
pub mod exec;
pub mod fs;
pub mod project;

pub use colors::*;
pub use exec::*;
pub use fs::*;
pub use project::*;
