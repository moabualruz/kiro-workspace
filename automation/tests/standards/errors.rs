#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = StandardsEnforcementError::ConfigurationNotFound("test.yaml".to_string());
        assert_eq!(
            error.to_string(),
            "Configuration not found: test.yaml"
        );
    }

    #[test]
    fn test_validation_error_display() {
        let error = StandardsEnforcementError::ValidationError("Invalid pattern".to_string());
        assert_eq!(error.to_string(), "Validation error: Invalid pattern");
    }

    #[test]
    fn test_enforcement_error_display() {
        let error = StandardsEnforcementError::EnforcementFailed("Critical violation".to_string());
        assert_eq!(error.to_string(), "Enforcement failed: Critical violation");
    }
}

