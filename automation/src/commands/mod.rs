//! Command Implementations
//!
//! This module contains all CLI command implementations including:
//! - Boilerplate management commands
//! - Build and testing commands
//! - Dataset builder commands
//! - Document management commands
//! - Entity management commands
//! - Code generation commands
//! - Learning system commands
//! - Linting commands
//! - Project management commands
//! - Scaffolding commands
//! - Snapshot management commands
//! - Specification commands
//! - Standards commands
//! - Validation commands
//! - Migration commands

pub mod boilerplate;
pub mod build;
pub mod dataset_builder;
pub mod document;
pub mod entity;
pub mod generate;
pub mod generation;
pub mod learning;
pub mod lint;
pub mod project;
pub mod scaffold;
pub mod snapshot;
pub mod spec;
pub mod standards;
pub mod standards_cli;
pub mod standards_validation_cli;
pub mod test;
pub mod validate_schemas;
// pub mod archival;  // Disabled: requires metadata modules not yet implemented
// pub mod portability;  // Disabled: requires storage modules not yet implemented
pub mod migrate;
