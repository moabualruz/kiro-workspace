//! Normalization examples
//!
//! This module demonstrates how to use normalization to handle volatile data
//! in snapshots, such as timestamps, UUIDs, and file paths.

#[cfg(test)]
mod normalization_examples {
    use workspace_tools::testing::Normalizer;

    /// Example 1: Default normalization
    ///
    /// The default normalizer includes rules for common volatile data:
    /// - ISO 8601 timestamps
    /// - UUIDs
    /// - File paths
    /// - Temp directories
    #[test]
    fn example_default_normalization() {
        let normalizer = Normalizer::new();

        // Timestamps are normalized
        let output = "Created at 2024-11-18T10:30:00Z";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Created at [timestamp]");

        // UUIDs are normalized
        let output = "ID: 550e8400-e29b-41d4-a716-446655440000";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "ID: [uuid]");

        // Paths are normalized
        let output = "/home/user/project/file.txt";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "[home]/project/file.txt");
    }

    /// Example 2: Multiple normalizations
    ///
    /// The normalizer applies all rules to the text, handling multiple
    /// types of volatile data in a single pass.
    #[test]
    fn example_multiple_normalizations() {
        let normalizer = Normalizer::new();

        let output = "User 550e8400-e29b-41d4-a716-446655440000 created at 2024-11-18T10:30:00Z in /home/user/project";
        let normalized = normalizer.normalize(output);

        // All volatile data is normalized
        assert_eq!(
            normalized,
            "User [uuid] created at [timestamp] in [home]/project"
        );
    }

    /// Example 3: Custom normalization rule
    ///
    /// Add custom rules for data not covered by default normalization.
    #[test]
    fn example_custom_rule() {
        let mut normalizer = Normalizer::new();

        // Add a rule to normalize port numbers
        normalizer
            .add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")
            .expect("Valid regex");

        let output = "Server listening on port: 3000";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Server listening on port: [port]");
    }

    /// Example 4: Multiple custom rules
    ///
    /// Add multiple custom rules to handle different types of volatile data.
    #[test]
    fn example_multiple_custom_rules() {
        let mut normalizer = Normalizer::new();

        // Add rules for port numbers and process IDs
        normalizer
            .add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")
            .expect("Valid regex");
        normalizer
            .add_rule(r"pid:\s*\d+", "pid: [pid]", "Process IDs")
            .expect("Valid regex");

        let output = "Server started on port: 3000 with pid: 12345";
        let normalized = normalizer.normalize(output);
        assert_eq!(
            normalized,
            "Server started on port: [port] with pid: [pid]"
        );
    }

    /// Example 5: Security - Redacting API keys
    ///
    /// Use normalization to protect sensitive data like API keys.
    #[test]
    fn example_redact_api_keys() {
        let mut normalizer = Normalizer::new();

        // Add a rule to redact API keys
        normalizer
            .add_rule(
                r"api[_-]?key[\s:=]+[^\s]+",
                "api_key: [REDACTED]",
                "API keys",
            )
            .expect("Valid regex");

        let output = "api_key: sk_live_abc123xyz789";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "api_key: [REDACTED]");
    }

    /// Example 6: Security - Redacting passwords
    ///
    /// Use normalization to protect passwords.
    #[test]
    fn example_redact_passwords() {
        let mut normalizer = Normalizer::new();

        // Add a rule to redact passwords
        normalizer
            .add_rule(
                r"password[\s:=]+[^\s]+",
                "password: [REDACTED]",
                "Passwords",
            )
            .expect("Valid regex");

        let output = "password: MySecurePassword123!";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "password: [REDACTED]");
    }

    /// Example 7: Security - Redacting bearer tokens
    ///
    /// Use normalization to protect authentication tokens.
    #[test]
    fn example_redact_bearer_tokens() {
        let mut normalizer = Normalizer::new();

        // Add a rule to redact bearer tokens
        normalizer
            .add_rule(
                r"Bearer [A-Za-z0-9\-._~+/]+=*",
                "Bearer [REDACTED]",
                "Bearer tokens",
            )
            .expect("Valid regex");

        let output = "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Authorization: Bearer [REDACTED]");
    }

    /// Example 8: Version numbers
    ///
    /// Normalize version numbers that might change between releases.
    #[test]
    fn example_normalize_versions() {
        let mut normalizer = Normalizer::new();

        // Add a rule to normalize version numbers
        normalizer
            .add_rule(
                r"version:\s*\d+\.\d+\.\d+",
                "version: [version]",
                "Version numbers",
            )
            .expect("Valid regex");

        let output = "Running version: 1.2.3";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Running version: [version]");
    }

    /// Example 9: Email addresses
    ///
    /// Normalize email addresses for privacy.
    #[test]
    fn example_normalize_emails() {
        let mut normalizer = Normalizer::new();

        // Add a rule to normalize email addresses
        normalizer
            .add_rule(
                r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
                "[email]",
                "Email addresses",
            )
            .expect("Valid regex");

        let output = "Sent notification to user@example.com";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Sent notification to [email]");
    }

    /// Example 10: IP addresses
    ///
    /// Normalize IP addresses that might vary between environments.
    #[test]
    fn example_normalize_ips() {
        let mut normalizer = Normalizer::new();

        // Add a rule to normalize IP addresses
        normalizer
            .add_rule(
                r"\b(?:\d{1,3}\.){3}\d{1,3}\b",
                "[ip]",
                "IP addresses",
            )
            .expect("Valid regex");

        let output = "Connected from 192.168.1.1";
        let normalized = normalizer.normalize(output);
        assert_eq!(normalized, "Connected from [ip]");
    }

    /// Example 11: Combining default and custom rules
    ///
    /// Use both default normalization and custom rules together.
    #[test]
    fn example_combined_normalization() {
        let mut normalizer = Normalizer::new();

        // Add custom rules on top of default rules
        normalizer
            .add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")
            .expect("Valid regex");

        let output = "User 550e8400-e29b-41d4-a716-446655440000 created at 2024-11-18T10:30:00Z on port: 3000";
        let normalized = normalizer.normalize(output);

        // Both default and custom rules are applied
        assert_eq!(
            normalized,
            "User [uuid] created at [timestamp] on port: [port]"
        );
    }

    /// Example 12: Empty normalizer
    ///
    /// Create a normalizer with no rules for testing purposes.
    #[test]
    fn example_empty_normalizer() {
        let normalizer = Normalizer::empty();

        let output = "Created at 2024-11-18T10:30:00Z";
        let normalized = normalizer.normalize(output);

        // No normalization is applied
        assert_eq!(normalized, output);
    }

    /// Example 13: Viewing normalization rules
    ///
    /// Inspect the rules in a normalizer.
    #[test]
    fn example_view_rules() {
        let normalizer = Normalizer::new();

        // Get all rules
        let rules = normalizer.rules();

        // Default normalizer has 6 rules
        assert_eq!(rules.len(), 6);

        // Each rule has a description
        for rule in rules {
            println!("Rule: {}", rule.description());
        }
    }

    /// Example 14: Regex pattern testing
    ///
    /// Test regex patterns before using them in normalization rules.
    #[test]
    fn example_test_regex_pattern() {
        use regex::Regex;

        // Test a regex pattern
        let pattern = Regex::new(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}").unwrap();

        // Verify it matches timestamps
        assert!(pattern.is_match("2024-11-18T10:30:00"));
        assert!(pattern.is_match("2024-11-18T10:30:00Z"));
        assert!(!pattern.is_match("2024-11-18"));
    }

    /// Example 15: Complex normalization scenario
    ///
    /// A realistic example combining multiple normalization techniques.
    #[test]
    fn example_complex_scenario() {
        let mut normalizer = Normalizer::new();

        // Add custom rules for this specific scenario
        normalizer
            .add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")
            .expect("Valid regex");
        normalizer
            .add_rule(
                r"api[_-]?key[\s:=]+[^\s]+",
                "api_key: [REDACTED]",
                "API keys",
            )
            .expect("Valid regex");

        let output = "Server started at 2024-11-18T10:30:00Z on port: 3000 with ID 550e8400-e29b-41d4-a716-446655440000 and api_key: sk_live_secret";
        let normalized = normalizer.normalize(output);

        // All volatile and sensitive data is normalized
        assert_eq!(
            normalized,
            "Server started at [timestamp] on port: [port] with ID [uuid] and api_key: [REDACTED]"
        );
    }
}
