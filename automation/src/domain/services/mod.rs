//! Domain services - Stateless services encapsulating business logic.
//!
//! This module contains domain services that encapsulate business logic that
//! doesn't naturally belong to a single entity or value object. Domain services
//! are stateless and pure.
//!
//! # Principles
//!
//! - Domain services are stateless
//! - Domain services are pure (no side effects)
//! - Domain services operate on domain objects
//! - Domain services don't access infrastructure

pub mod validation_service;

pub use validation_service::ValidationService;
