#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csrf_protection_creation() {
        let protection = CsrfProtection::default_protection();
        assert!(protection.config.enabled);
    }

    #[test]
    fn test_generate_token() {
        let protection = CsrfProtection::default_protection();
        let token = protection.generate_token("session-1", None);
        assert!(!token.token.is_empty());
        assert_eq!(token.session_id, "session-1");
        assert!(!token.is_expired());
    }

    #[test]
    fn test_validate_token() {
        let protection = CsrfProtection::default_protection();
        let token = protection.generate_token("session-1", None);
        let result = protection.validate_token(&token.token, "session-1", None);
        assert!(result.valid);
    }

    #[test]
    fn test_validate_token_wrong_session() {
        let protection = CsrfProtection::default_protection();
        let token = protection.generate_token("session-1", None);
        let result = protection.validate_token(&token.token, "session-2", None);
        assert!(!result.valid);
    }

    #[test]
    fn test_validate_token_not_found() {
        let protection = CsrfProtection::default_protection();
        let result = protection.validate_token("invalid-token", "session-1", None);
        assert!(!result.valid);
    }

    #[test]
    fn test_invalidate_token() {
        let protection = CsrfProtection::default_protection();
        let token = protection.generate_token("session-1", None);
        protection.invalidate_token(&token.token);
        let result = protection.validate_token(&token.token, "session-1", None);
        assert!(!result.valid);
    }

    #[test]
    fn test_invalidate_session() {
        let protection = CsrfProtection::default_protection();
        let token1 = protection.generate_token("session-1", None);
        let token2 = protection.generate_token("session-1", None);
        protection.invalidate_session("session-1");
        let result1 = protection.validate_token(&token1.token, "session-1", None);
        let result2 = protection.validate_token(&token2.token, "session-1", None);
        assert!(!result1.valid);
        assert!(!result2.valid);
    }

    #[test]
    fn test_get_stats() {
        let protection = CsrfProtection::default_protection();
        protection.generate_token("session-1", None);
        protection.generate_token("session-1", None);
        let stats = protection.get_stats();
        assert_eq!(stats.total_tokens, 2);
        assert_eq!(stats.active_tokens, 2);
    }

    #[test]
    fn test_validate_from_headers() {
        let protection = CsrfProtection::default_protection();
        let token = protection.generate_token("session-1", None);

        let mut headers = HashMap::new();
        headers.insert("X-CSRF-Token".to_string(), token.token.clone());

        let result = protection.validate_from_headers(&headers, "session-1");
        assert!(result.valid);
    }

    #[test]
    fn test_csrf_disabled() {
        let config = CsrfConfig {
            enabled: false,
            ..Default::default()
        };
        let protection = CsrfProtection::new(config);
        let result = protection.validate_token("any-token", "session-1", None);
        assert!(result.valid);
    }
}

