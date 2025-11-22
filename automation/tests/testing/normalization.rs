#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timestamp_normalization() {
        let normalizer = Normalizer::new();
        let input = "Created at 2024-11-18T10:30:00Z";
        let output = normalizer.normalize(input);
        assert_eq!(output, "Created at [timestamp]");
    }

    #[test]
    fn test_uuid_normalization() {
        let normalizer = Normalizer::new();
        let input = "ID: 550e8400-e29b-41d4-a716-446655440000";
        let output = normalizer.normalize(input);
        assert_eq!(output, "ID: [uuid]");
    }

    #[test]
    fn test_unix_path_normalization() {
        let normalizer = Normalizer::new();
        let input = "/home/user/project/file.txt";
        let output = normalizer.normalize(input);
        assert_eq!(output, "[home]/project/file.txt");
    }

    #[test]
    fn test_windows_path_normalization() {
        let normalizer = Normalizer::new();
        let input = "C:\\Users\\user\\project\\file.txt";
        let output = normalizer.normalize(input);
        assert_eq!(output, "[home]\\project\\file.txt");
    }

    #[test]
    fn test_custom_rule() {
        let mut normalizer = Normalizer::empty();
        normalizer
            .add_rule(r"password:\s*\S+", "password: [REDACTED]", "Passwords")
            .unwrap();

        let input = "password: secret123";
        let output = normalizer.normalize(input);
        assert_eq!(output, "password: [REDACTED]");
    }

    #[test]
    fn test_multiple_rules() {
        let normalizer = Normalizer::new();
        let input = "User 550e8400-e29b-41d4-a716-446655440000 created at 2024-11-18T10:30:00Z in /home/user/project";
        let output = normalizer.normalize(input);
        assert_eq!(
            output,
            "User [uuid] created at [timestamp] in [home]/project"
        );
    }

    #[test]
    fn test_apply_normalization() {
        let normalizer = Normalizer::new();
        let output = "Created at 2024-11-18T10:30:00Z with ID 550e8400-e29b-41d4-a716-446655440000";

        let normalized = apply_normalization(&normalizer, output);
        assert_eq!(normalized, "Created at [timestamp] with ID [uuid]");
    }

    #[test]
    fn test_get_insta_filters() {
        let normalizer = Normalizer::new();
        let filters = get_insta_filters(&normalizer);

        // Should have all default rules
        assert_eq!(filters.len(), 6); // 6 default rules

        // Verify filters are tuples of (&str, &str)
        for (pattern, replacement) in filters {
            assert!(!pattern.is_empty());
            assert!(!replacement.is_empty());
        }
    }

    #[test]
    fn test_empty_normalizer_filters() {
        let normalizer = Normalizer::empty();
        let filters = get_insta_filters(&normalizer);

        assert_eq!(filters.len(), 0);
    }
}

