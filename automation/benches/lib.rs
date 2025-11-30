//! Benchmark suite for workspace-tools
//!
//! This module organizes all benchmarks for the workspace-tools project.
//! Benchmarks are organized by component:
//! - `cli`: Command-line interface dispatch benchmarks
//! - `core`: Core generation and pattern extraction benchmarks
//! - `infrastructure`: Standards validation and infrastructure benchmarks
//!
//! Each benchmark module contains Criterion.rs benchmarks that measure
//! performance across critical execution paths.

pub mod cli;
pub mod common;
pub mod core;
pub mod infrastructure;
