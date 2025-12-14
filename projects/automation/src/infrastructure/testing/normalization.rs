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
            .unwrap_or_else(|e| panic!("Failed to create ISO 8601 timestamp rule: {}", e)),
            // UUIDs → [uuid]
            NormalizationRule::new(
                r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
                "[uuid]",
                "UUIDs",
            )
            .unwrap_or_else(|e| panic!("Failed to create UUID rule: {}", e)),
            // Unix home paths → [home]
            NormalizationRule::new(
                r"/(?:home|Users)/[^/\s]+",
                "[home]",
                "Unix home directory paths",
            )
            .unwrap_or_else(|e| panic!("Failed to create Unix home path rule: {}", e)),
            // Windows home paths → [home]
            NormalizationRule::new(
                r"C:\\Users\\[^\\]+",
                "[home]",
                "Windows home directory paths",
            )
            .unwrap_or_else(|e| panic!("Failed to create Windows home path rule: {}", e)),
            // Temp directories (Unix) → [temp]
            NormalizationRule::new(
                r"/tmp/[a-zA-Z0-9_-]+",
                "[temp]",
                "Unix temporary directories",
            )
            .unwrap_or_else(|e| panic!("Failed to create Unix temp directory rule: {}", e)),
            // Temp directories (Windows) → [temp]
            NormalizationRule::new(
                r"C:\\(?:Temp|TEMP|Windows\\Temp)\\[a-zA-Z0-9_-]+",
                "[temp]",
                "Windows temporary directories",
            )
            .unwrap_or_else(|e| panic!("Failed to create Windows temp directory rule: {}", e)),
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
/// ```rust,ignore
/// use workspace_tools::testing::normalization::{Normalizer, apply_normalization};
///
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
/// ```rust,ignore
/// use workspace_tools::testing::normalization::Normalizer;
///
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
/// ```rust,ignore
/// use workspace_tools::testing::normalization::{Normalizer, get_insta_filters};
///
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
