//! Data Transfer Objects (DTOs) for the application layer.
//!
//! DTOs are used to transfer data between layers without exposing
//! domain entities directly. They provide a stable interface for
//! command/query parameters and results.
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::dtos::UserDto;
//!
//! let user_dto = UserDto {
//!     id: "user-123".to_string(),
//!     email: "user@example.com".to_string(),
//!     name: "John Doe".to_string(),
//! };
//! ```

/// Base trait for DTOs.
pub trait Dto: Send + Sync {
    /// Returns the DTO type name for logging and debugging.
    fn dto_type(&self) -> &'static str;
}
