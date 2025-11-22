//! Interactive Workflows Module
//!
//! Provides a comprehensive interactive command-line interface for guiding developers
//! through complex automation workflows with prompts, validation, progress feedback,
//! and workflow summaries.
//!
//! This module implements the Interactive Workflows feature (M6-2) with:
//! - Input Prompt Engine: Display prompts and collect user input
//! - Input Validation Engine: Validate input against constraints
//! - Progress Feedback Engine: Track and display workflow progress
//! - Workflow Summary Engine: Generate and display workflow summaries

pub mod command_wrapper;
pub mod error_handler;
pub mod errors;
pub mod help_integration;
pub mod loader;
pub mod models;
pub mod orchestrator;
pub mod progress_engine;
pub mod prompt_engine;
pub mod summary_engine;
pub mod validation_engine;
pub mod workflow_registry;

#[cfg(test)]
pub mod cli_integration_tests;
#[cfg(test)]
pub mod orchestrator_tests;
#[cfg(test)]
pub mod property_based_tests;
