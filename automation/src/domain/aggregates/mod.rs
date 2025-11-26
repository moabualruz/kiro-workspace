//! Domain aggregates - Clusters of entities and value objects.
//!
//! This module contains aggregates that cluster related entities and value objects
//! into cohesive units. Aggregates are treated as single units for consistency
//! and transaction boundaries.
//!
//! # Principles
//!
//! - Aggregates have a single aggregate root entity
//! - Aggregates maintain consistency boundaries
//! - Aggregates are the unit of transaction
//! - External references use aggregate root identity only
