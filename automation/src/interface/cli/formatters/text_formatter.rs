//! Human-readable text output formatter.
//!
//! This module provides formatting for human-readable text output.

use super::{OutputFormat, OutputFormatter};

/// Text output formatter
pub struct TextFormatter;

impl OutputFormatter for TextFormatter {
    fn format_success(&self, message: &str) -> String {
        format!("✓ {}", message)
    }

    fn format_error(&self, error: &str) -> String {
        format!("✗ Error: {}", error)
    }

    fn format(&self) -> OutputFormat {
        OutputFormat::Text
    }
}

impl TextFormatter {
    /// Create a new text formatter
    pub fn new() -> Self {
        Self
    }

    /// Format a section header
    pub fn format_header(&self, title: &str) -> String {
        format!("\n{}\n{}", title, "=".repeat(title.len()))
    }

    /// Format a list item
    pub fn format_list_item(&self, item: &str, index: usize) -> String {
        format!("  {}. {}", index + 1, item)
    }

    /// Format a key-value pair
    pub fn format_pair(&self, key: &str, value: &str) -> String {
        format!("  {}: {}", key, value)
    }

    /// Format a warning message
    pub fn format_warning(&self, message: &str) -> String {
        format!("⚠ Warning: {}", message)
    }

    /// Format an info message
    pub fn format_info(&self, message: &str) -> String {
        format!("ℹ {}", message)
    }
}

impl Default for TextFormatter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_success() {
        let formatter = TextFormatter::new();
        let result = formatter.format_success("Operation completed");
        assert!(result.contains("✓"));
        assert!(result.contains("Operation completed"));
    }

    #[test]
    fn test_format_error() {
        let formatter = TextFormatter::new();
        let result = formatter.format_error("Something went wrong");
        assert!(result.contains("✗"));
        assert!(result.contains("Something went wrong"));
    }

    #[test]
    fn test_format_header() {
        let formatter = TextFormatter::new();
        let result = formatter.format_header("Test Header");
        assert!(result.contains("Test Header"));
        assert!(result.contains("==========="));
    }

    #[test]
    fn test_format_list_item() {
        let formatter = TextFormatter::new();
        let result = formatter.format_list_item("Item 1", 0);
        assert!(result.contains("1."));
        assert!(result.contains("Item 1"));
    }

    #[test]
    fn test_format_pair() {
        let formatter = TextFormatter::new();
        let result = formatter.format_pair("Key", "Value");
        assert!(result.contains("Key"));
        assert!(result.contains("Value"));
    }
}
