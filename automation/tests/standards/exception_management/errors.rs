#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_error_display() {
        let error = ExceptionManagementError::ValidationError("Missing rationale".to_string());
        assert_eq!(error.to_string(), "Validation error: Missing rationale");
    }

    #[test]
    fn test_not_found_error_display() {
        let error = ExceptionManagementError::NotFound("Exception not found".to_string());
        assert_eq!(error.to_string(), "Not found: Exception not found");
    }

    #[test]
    fn test_invalid_scope_error_display() {
        let error = ExceptionManagementError::InvalidScope("Unknown scope type".to_string());
        assert_eq!(error.to_string(), "Invalid scope: Unknown scope type");
    }
}

