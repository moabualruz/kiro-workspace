//! Normalization system for snapshot testing
//!
//! This module provides functionality to normalize volatile data in snapshots,
//! such as timestamps, UUIDs, and file paths, to enable meaningful comparisons.

use regex::Regex;
use std::sync::OnceLock;

/// A single normalization rule
#[derive(Debug, Clone)]
pub struct NormalizationRule {
    pattern: Regex,
    replacement: String,
    description: String,
}

impl NormalizationRule {
    /// Create a new normalization rule
    pub fn new(pattern: &str, replacement: &str, description: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
            description: description.to_string(),
        })
    }

    /// Apply this rule to text
    pub fn apply(&self, text: &str) -> String {
        self.pattern
            .replace_all(text, &self.replacement)
            .to_string()
    }

    /// Get the description of this rule
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Get the regex pattern as a string
    pub fn pattern_str(&self) -> &str {
        self.pattern.as_str()
    }

    /// Get the replacement string
    pub fn replacement(&self) -> &str {
        &self.replacement
    }
}

/// Normalizer with a collection of normalization rules
#[derive(Debug, Clone)]
pub struct Normalizer {
    rules: Vec<NormalizationRule>,
}

impl Normalizer {
    /// Create a new normalizer with default rules
    pub fn new() -> Self {
        Self {
            rules: Self::default_rules(),
        }
    }

    /// Create an empty normalizer with no rules
    pub fn empty() -> Self {
        Self { rules: Vec::new() }
    }

    /// Get the default normalization rules
    ///
    /// # Default Rules
    ///
    /// ## ISO 8601 Timestamps → `[timestamp]`
    /// Matches timestamps like:
    /// - `2024-11-18T10:30:00Z`
    /// - `2024-11-18T10:30:00.123Z`
    /// - `2024-11-18T10:30:00`
    ///
    /// Example: `"Created at 2024-11-18T10:30:00Z"` → `"Created at [timestamp]"`
    ///
    /// ## UUIDs → `[uuid]`
    /// Matches UUIDs like:
    /// - `550e8400-e29b-41d4-a716-446655440000`
    ///
    /// Example: `"ID: 550e8400-e29b-41d4-a716-446655440000"` → `"ID: [uuid]"`
    ///
    /// ## Unix Home Paths → `[home]`
    /// Matches paths like:
    /// - `/home/username`
    /// - `/Users/username`
    ///
    /// Example: `"/home/user/project/file.txt"` → `"[home]/project/file.txt"`
    ///
    /// ## Windows Home Paths → `[home]`
    /// Matches paths like:
    /// - `C:\Users\username`
    ///
    /// Example: `"C:\\Users\\user\\project\\file.txt"` → `"[home]\\project\\file.txt"`
    ///
    /// ## Temp Directories → `[temp]`
    /// Matches temporary directory paths like:
    /// - `/tmp/abc123` (Unix)
    /// - `C:\Temp\xyz789` (Windows)
    /// - `C:\Windows\Temp\xyz789` (Windows)
    ///
    /// Example: `"/tmp/test-workspace"` → `"[temp]"`
    fn default_rules() -> Vec<NormalizationRule> {
        vec![
            // ISO 8601 timestamps → [timestamp]
            NormalizationRule::new(
                r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?",
                "[timestamp]",
                "ISO 8601 timestamps",
            )
            .expect("Valid regex"),
            // UUIDs → [uuid]
            NormalizationRule::new(
                r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
                "[uuid]",
                "UUIDs",
            )
            .expect("Valid regex"),
            // Unix home paths → [home]
            NormalizationRule::new(
                r"/(?:home|Users)/[^/\s]+",
                "[home]",
                "Unix home directory paths",
            )
            .expect("Valid regex"),
            // Windows home paths → [home]
            NormalizationRule::new(
                r"C:\\Users\\[^\\]+",
                "[home]",
                "Windows home directory paths",
            )
            .expect("Valid regex"),
            // Temp directories (Unix) → [temp]
            NormalizationRule::new(
                r"/tmp/[a-zA-Z0-9_-]+",
                "[temp]",
                "Unix temporary directories",
            )
            .expect("Valid regex"),
            // Temp directories (Windows) → [temp]
            NormalizationRule::new(
                r"C:\\(?:Temp|TEMP|Windows\\Temp)\\[a-zA-Z0-9_-]+",
                "[temp]",
                "Windows temporary directories",
            )
            .expect("Valid regex"),
        ]
    }

    /// Add a custom normalization rule
    pub fn add_rule(
        &mut self,
        pattern: &str,
        replacement: &str,
        description: &str,
    ) -> Result<(), regex::Error> {
        let rule = NormalizationRule::new(pattern, replacement, description)?;
        self.rules.push(rule);
        Ok(())
    }

    /// Apply all normalization rules to text
    pub fn normalize(&self, text: &str) -> String {
        let mut result = text.to_string();
        for rule in &self.rules {
            result = rule.apply(&result);
        }
        result
    }

    /// Get all rules
    pub fn rules(&self) -> &[NormalizationRule] {
        &self.rules
    }
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new()
    }
}

/// Get a global default normalizer instance
pub fn default_normalizer() -> &'static Normalizer {
    static NORMALIZER: OnceLock<Normalizer> = OnceLock::new();
    NORMALIZER.get_or_init(Normalizer::new)
}

/// Helper to apply normalization to text before snapshot comparison
///
/// This function applies all normalization rules to the input text and returns
/// the normalized version. This is useful when you want to manually normalize
/// text before passing it to `insta::assert_snapshot!`.
///
/// For automatic normalization with insta settings, use the `with_settings!` macro
/// with filters parameter.
///
/// # Example
///
/// ```rust
/// use workspace_tools::testing::normalization::{Normalizer, apply_normalization};
///
/// #[test]
/// fn test_with_normalization() {
///     let normalizer = Normalizer::new();
///     let output = "Created at 2024-11-18T10:30:00Z with ID 550e8400-e29b-41d4-a716-446655440000";
///     
///     let normalized = apply_normalization(&normalizer, output);
///     insta::assert_snapshot!("command_output", normalized);
///     // Snapshot will contain: "Created at [timestamp] with ID [uuid]"
/// }
/// ```
///
/// # Using with insta::with_settings!
///
/// For integration with insta's settings system, you can use the `with_settings!` macro:
///
/// ```rust
/// use workspace_tools::testing::normalization::Normalizer;
///
/// #[test]
/// fn test_with_insta_settings() {
///     let normalizer = Normalizer::new();
///     
///     // Build filters vector from normalizer rules
///     let filters: Vec<(&str, &str)> = normalizer.rules()
///         .iter()
///         .map(|rule| (rule.pattern_str(), rule.replacement()))
///         .collect();
///     
///     insta::with_settings!({filters => filters}, {
///         let output = "Created at 2024-11-18T10:30:00Z";
///         insta::assert_snapshot!("output", output);
///     });
/// }
/// ```
pub fn apply_normalization(normalizer: &Normalizer, text: &str) -> String {
    normalizer.normalize(text)
}

/// Helper to create a filters vector for use with `insta::with_settings!`
///
/// This function converts a `Normalizer` into a vector of filter tuples that can
/// be used with insta's `with_settings!` macro.
///
/// # Example
///
/// ```rust
/// use workspace_tools::testing::normalization::{Normalizer, get_insta_filters};
///
/// #[test]
/// fn test_with_filters() {
///     let normalizer = Normalizer::new();
///     let filters = get_insta_filters(&normalizer);
///     
///     insta::with_settings!({filters => filters}, {
///         let output = "ID: 550e8400-e29b-41d4-a716-446655440000";
///         insta::assert_snapshot!("output", output);
///     });
/// }
/// ```
pub fn get_insta_filters(normalizer: &Normalizer) -> Vec<(&str, &str)> {
    normalizer
        .rules()
        .iter()
        .map(|rule| (rule.pattern_str(), rule.replacement()))
        .collect()
}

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
