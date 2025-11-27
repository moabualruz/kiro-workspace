//! Validation framework for commands and queries.
//!
//! This module provides traits and utilities for validating commands and queries
//! before they are processed by handlers. Validation ensures that only valid
//! data is processed, preventing invalid state from corrupting the application.
//!
//! # Architecture
//!
//! The validation framework provides:
//! - **CommandValidator trait**: For validating command fields
//! - **QueryValidator trait**: For validating query fields
//! - **Validation errors**: Detailed error messages with context
//! - **Reusable validators**: Common validation patterns
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::validation::CommandValidator;
//! use crate::application::commands::CreateProjectCommand;
//! use crate::application::errors::CommandError;
//!
//! let command = CreateProjectCommand::new(...);
//! command.validate()?;  // Returns Err if validation fails
//! ```

use crate::application::errors::{CommandError, QueryError};

/// Trait for validating commands before processing.
///
/// Implementations should validate all command fields and return
/// appropriate errors if validation fails.
///
/// # Examples
///
/// ```ignore
/// use crate::application::validation::CommandValidator;
/// use crate::application::commands::CreateProjectCommand;
/// use crate::application::errors::CommandError;
///
/// impl CommandValidator for CreateProjectCommand {
///     fn validate(&self) -> Result<(), CommandError> {
///         if self.name.is_empty() {
///             return Err(CommandError::ValidationError {
///                 command_type: "CreateProject".to_string(),
///                 reason: "Project name cannot be empty".to_string(),
///             });
///         }
///         Ok(())
///     }
/// }
/// ```
pub trait CommandValidator {
    /// Validates the command and returns an error if validation fails.
    ///
    /// # Returns
    ///
    /// * `Ok(())` if validation passes
    /// * `Err(CommandError)` if validation fails
    fn validate(&self) -> Result<(), CommandError>;
}

/// Trait for validating queries before processing.
///
/// Implementations should validate all query fields and return
/// appropriate errors if validation fails.
///
/// # Examples
///
/// ```ignore
/// use crate::application::validation::QueryValidator;
/// use crate::application::queries::GetProjectQuery;
/// use crate::application::errors::QueryError;
///
/// impl QueryValidator for GetProjectQuery {
///     fn validate(&self) -> Result<(), QueryError> {
///         if self.project_id.is_empty() {
///             return Err(QueryError::ValidationError {
///                 query_type: "GetProject".to_string(),
///                 reason: "Project ID cannot be empty".to_string(),
///             });
///         }
///         Ok(())
///     }
/// }
/// ```
pub trait QueryValidator {
    /// Validates the query and returns an error if validation fails.
    ///
    /// # Returns
    ///
    /// * `Ok(())` if validation passes
    /// * `Err(QueryError)` if validation fails
    fn validate(&self) -> Result<(), QueryError>;
}

/// Common validation utilities.
pub mod validators {
    use super::*;

    /// Validates that a string is not empty.
    ///
    /// # Arguments
    ///
    /// * `value` - The string to validate
    /// * `field_name` - The name of the field being validated
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the string is not empty
    /// * `Err(CommandError::ValidationError)` if the string is empty
    pub fn validate_non_empty_string(
        value: &str,
        field_name: &str,
    ) -> Result<(), CommandError> {
        if value.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: "Unknown".to_string(),
                reason: format!("{} cannot be empty", field_name),
            });
        }
        Ok(())
    }

    /// Validates that a string matches a pattern.
    ///
    /// # Arguments
    ///
    /// * `value` - The string to validate
    /// * `pattern` - The regex pattern to match
    /// * `field_name` - The name of the field being validated
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the string matches the pattern
    /// * `Err(CommandError::ValidationError)` if the string doesn't match
    pub fn validate_pattern(
        value: &str,
        pattern: &str,
        field_name: &str,
    ) -> Result<(), CommandError> {
        let re = regex::Regex::new(pattern).map_err(|e| CommandError::ValidationError {
            command_type: "Unknown".to_string(),
            reason: format!("Invalid regex pattern: {}", e),
        })?;

        if !re.is_match(value) {
            return Err(CommandError::ValidationError {
                command_type: "Unknown".to_string(),
                reason: format!("{} does not match required pattern", field_name),
            });
        }
        Ok(())
    }

    /// Validates that a string length is within bounds.
    ///
    /// # Arguments
    ///
    /// * `value` - The string to validate
    /// * `min_length` - Minimum allowed length (0 for no minimum)
    /// * `max_length` - Maximum allowed length (0 for no maximum)
    /// * `field_name` - The name of the field being validated
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the string length is within bounds
    /// * `Err(CommandError::ValidationError)` if the string length is out of bounds
    pub fn validate_string_length(
        value: &str,
        min_length: usize,
        max_length: usize,
        field_name: &str,
    ) -> Result<(), CommandError> {
        let len = value.len();

        if min_length > 0 && len < min_length {
            return Err(CommandError::ValidationError {
                command_type: "Unknown".to_string(),
                reason: format!(
                    "{} must be at least {} characters long",
                    field_name, min_length
                ),
            });
        }

        if max_length > 0 && len > max_length {
            return Err(CommandError::ValidationError {
                command_type: "Unknown".to_string(),
                reason: format!(
                    "{} must be at most {} characters long",
                    field_name, max_length
                ),
            });
        }

        Ok(())
    }

    /// Validates that a value is within a numeric range.
    ///
    /// # Arguments
    ///
    /// * `value` - The value to validate
    /// * `min` - Minimum allowed value (None for no minimum)
    /// * `max` - Maximum allowed value (None for no maximum)
    /// * `field_name` - The name of the field being validated
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the value is within range
    /// * `Err(CommandError::ValidationError)` if the value is out of range
    pub fn validate_range<T: PartialOrd + std::fmt::Display>(
        value: T,
        min: Option<T>,
        max: Option<T>,
        field_name: &str,
    ) -> Result<(), CommandError> {
        if let Some(min_val) = min {
            if value < min_val {
                return Err(CommandError::ValidationError {
                    command_type: "Unknown".to_string(),
                    reason: format!("{} must be at least {}", field_name, min_val),
                });
            }
        }

        if let Some(max_val) = max {
            if value > max_val {
                return Err(CommandError::ValidationError {
                    command_type: "Unknown".to_string(),
                    reason: format!("{} must be at most {}", field_name, max_val),
                });
            }
        }

        Ok(())
    }

    /// Validates that a collection is not empty.
    ///
    /// # Arguments
    ///
    /// * `collection` - The collection to validate
    /// * `field_name` - The name of the field being validated
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the collection is not empty
    /// * `Err(CommandError::ValidationError)` if the collection is empty
    pub fn validate_non_empty_collection<T>(
        collection: &[T],
        field_name: &str,
    ) -> Result<(), CommandError> {
        if collection.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: "Unknown".to_string(),
                reason: format!("{} cannot be empty", field_name),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_non_empty_string_valid() {
        let result = validators::validate_non_empty_string("test", "name");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_non_empty_string_empty() {
        let result = validators::validate_non_empty_string("", "name");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_string_length_valid() {
        let result = validators::validate_string_length("test", 1, 10, "name");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_string_length_too_short() {
        let result = validators::validate_string_length("t", 2, 10, "name");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_string_length_too_long() {
        let result = validators::validate_string_length("toolongstring", 1, 5, "name");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_range_valid() {
        let result = validators::validate_range(5, Some(1), Some(10), "count");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_range_too_small() {
        let result = validators::validate_range(0, Some(1), Some(10), "count");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_range_too_large() {
        let result = validators::validate_range(11, Some(1), Some(10), "count");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_non_empty_collection_valid() {
        let collection = vec![1, 2, 3];
        let result = validators::validate_non_empty_collection(&collection, "items");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_non_empty_collection_empty() {
        let collection: Vec<i32> = vec![];
        let result = validators::validate_non_empty_collection(&collection, "items");
        assert!(result.is_err());
    }
}
