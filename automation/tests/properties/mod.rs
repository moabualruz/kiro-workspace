//! Property-based tests for architectural correctness
//!
//! This module contains property-based tests that verify the 13 correctness properties
//! of the layered architecture design.

pub mod behavioral_equivalence;
pub mod cli_benchmarks;
pub mod command_bus_routing;
pub mod command_validation;
pub mod core_benchmarks;
pub mod event_bus_publishing;
pub mod event_handler_registration;
pub mod event_handler_resilience;
pub mod infrastructure_benchmarks;
pub mod injection_properties;
