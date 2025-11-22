#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_error_display() {
        let error = ProtocolError::ValidationError("Invalid schema".to_string());
        assert_eq!(error.to_string(), "Validation error: Invalid schema");
    }

    #[test]
    fn test_protocol_error_is_error() {
        let error: Box<dyn std::error::Error> =
            Box::new(ProtocolError::TimeoutError("Request timed out".to_string()));
        assert!(!error.to_string().is_empty());
    }
}

