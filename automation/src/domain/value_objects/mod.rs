//! Domain value objects - Immutable objects representing domain concepts.
//!
//! This module contains value objects that represent domain concepts without identity.
//! Value objects are immutable and compared by their values rather than identity.
//! Examples include Identity, Namespace, and Version.
//!
//! # Principles
//!
//! - Value objects are immutable
//! - Value objects are compared by value, not identity
//! - Value objects have comprehensive validation
//! - Value objects are lightweight and can be copied

pub mod identity;
pub mod namespace;
pub mod version;

pub use identity::Identity;
pub use namespace::Namespace;
pub use version::Version;
