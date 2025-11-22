//! Code style pattern extractor implementation
//!
//! This module extracts code style patterns from formatting and conventions.
//! It analyzes indentation, spacing, comment style, line length, and import organization.

use crate::infrastructure::learning::pattern_extraction::traits::{CodeStylePatternExtractor, FormattingMetrics};
use crate::infrastructure::learning::pattern_extraction::models::{CodeStylePattern, StylePatternType};
use anyhow::Result;
use async_trait::async_trait;
use regex::Regex;

/// Concrete implementation of CodeStylePatternExtractor
pub struct DefaultCodeStylePatternExtractor;

impl DefaultCodeStylePatternExtractor {
    /// Create a new code style pattern extractor
    pub fn new() -> Self {
        DefaultCodeStylePatternExtractor
    }

    /// Analyze indentation style (spaces vs tabs, width)
    pub fn analyze_indentation(&self, code: &str) -> (bool, usize) {
        let mut uses_tabs = false;
        let mut space_widths = Vec::new();

        for line in code.lines() {
            if line.is_empty() {
                continue;
            }

            let leading_whitespace = line.len() - line.trim_start().len();
            if leading_whitespace == 0 {
                continue;
            }

            // Check if line starts with tab
            if line.starts_with('\t') {
                uses_tabs = true;
            } else if line.starts_with(' ') {
                // Count leading spaces
                let spaces = line.chars().take_while(|c| *c == ' ').count();
                if spaces > 0 {
                    space_widths.push(spaces);
                }
            }
        }

        // Determine indentation width from space widths
        let indent_width = if space_widths.is_empty() {
            4 // Default to 4 spaces
        } else {
            // Find the GCD of all space widths to determine indent width
            let mut widths = space_widths;
            widths.sort();
            widths.dedup();

            // Most common indent width is likely the smallest non-zero width
            widths.first().copied().unwrap_or(4)
        };

        (uses_tabs, indent_width)
    }

    /// Analyze spacing conventions (around operators, brackets)
    pub fn analyze_spacing(&self, code: &str) -> String {
        let mut spacing_patterns = Vec::new();

        // Check for spaces around operators
        let operator_pattern = Regex::new(r"(\w)\s*([+\-*/=])\s*(\w)").unwrap();
        let mut has_spaces_around_operators = false;
        let mut has_no_spaces_around_operators = false;

        for line in code.lines() {
            for cap in operator_pattern.captures_iter(line) {
                let full_match = cap.get(0).unwrap().as_str();
                if full_match.contains(' ') {
                    has_spaces_around_operators = true;
                } else {
                    has_no_spaces_around_operators = true;
                }
            }
        }

        if has_spaces_around_operators {
            spacing_patterns.push("spaces_around_operators");
        }
        if has_no_spaces_around_operators {
            spacing_patterns.push("no_spaces_around_operators");
        }

        // Check for spaces after commas
        let comma_pattern = Regex::new(r",\s*").unwrap();
        let mut has_spaces_after_comma = false;
        for line in code.lines() {
            if comma_pattern.is_match(line) {
                has_spaces_after_comma = true;
                break;
            }
        }

        if has_spaces_after_comma {
            spacing_patterns.push("spaces_after_comma");
        }

        spacing_patterns.join(", ")
    }

    /// Analyze line length conventions
    pub fn analyze_line_length(&self, code: &str) -> (usize, usize) {
        let mut line_lengths = Vec::new();

        for line in code.lines() {
            line_lengths.push(line.len());
        }

        if line_lengths.is_empty() {
            return (0, 0);
        }

        let average = line_lengths.iter().sum::<usize>() / line_lengths.len();
        let max = *line_lengths.iter().max().unwrap_or(&0);

        (average, max)
    }

    /// Analyze comment style and organization
    pub fn analyze_comment_style(&self, code: &str, language: &str) -> String {
        let comment_patterns = match language {
            "typescript" | "javascript" | "rust" | "go" | "kotlin" | "java" | "php" => {
                vec![
                    ("//", "single_line_comment"),
                    ("/*", "multi_line_comment"),
                ]
            }
            "python" | "dart" => {
                vec![
                    ("#", "single_line_comment"),
                    ("\"\"\"", "multi_line_comment"),
                ]
            }
            _ => vec![("//", "single_line_comment")],
        };

        let mut found_styles = Vec::new();

        for (pattern, style_name) in comment_patterns {
            if let Ok(re) = Regex::new(pattern) {
                if re.is_match(code) {
                    found_styles.push(style_name);
                }
            }
        }

        found_styles.join(", ")
    }

    /// Analyze import organization
    pub fn analyze_import_organization(&self, code: &str, language: &str) -> String {
        let import_pattern = match language {
            "typescript" | "javascript" => r#"^import\s+.*from\s+['"]"#,
            "python" => r#"^import\s+|^from\s+.*import\s+"#,
            "rust" => r#"^use\s+"#,
            "go" => r#"^import\s+"#,
            "kotlin" | "java" => r#"^import\s+"#,
            "php" => r#"^use\s+"#,
            "dart" => r#"^import\s+|^export\s+"#,
            _ => r#"^import\s+"#,
        };

        if let Ok(re) = Regex::new(import_pattern) {
            let mut imports = Vec::new();
            for line in code.lines() {
                if re.is_match(line) {
                    imports.push(line.trim());
                }
            }

            if imports.is_empty() {
                return "no_imports".to_string();
            }

            // Check if imports are grouped
            let mut groups = 0;
            let mut last_was_import = false;

            for line in code.lines() {
                let is_import = re.is_match(line);
                if is_import && !last_was_import {
                    groups += 1;
                }
                last_was_import = is_import;
            }

            if groups > 1 {
                "grouped_imports".to_string()
            } else {
                "sequential_imports".to_string()
            }
        } else {
            "unknown".to_string()
        }
    }

    /// Get style guide reference for a language
    pub fn get_style_guide_reference(&self, language: &str) -> Option<String> {
        match language {
            "typescript" => Some("style-guides/typescript.md".to_string()),
            "python" => Some("style-guides/python.md".to_string()),
            "rust" => Some("style-guides/rust.md".to_string()),
            "go" => Some("style-guides/go.md".to_string()),
            "kotlin" => Some("style-guides/kotlin.md".to_string()),
            "java" => Some("style-guides/java.md".to_string()),
            "php" => Some("style-guides/php.md".to_string()),
            "dart" => Some("style-guides/dart.md".to_string()),
            _ => None,
        }
    }
}

impl Default for DefaultCodeStylePatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CodeStylePatternExtractor for DefaultCodeStylePatternExtractor {
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<CodeStylePattern>> {
        let mut patterns = Vec::new();

        // Analyze formatting
        let metrics = self.analyze_formatting(code)?;

        // Detect conventions
        let conventions = self.detect_conventions(&metrics);

        // Create patterns for each detected convention
        for convention in conventions {
            let (pattern_name, description) = match convention {
                StylePatternType::IndentationStyle => {
                    let indent_type = if metrics.uses_tabs {
                        "tabs"
                    } else {
                        "spaces"
                    };
                    (
                        format!("indentation_{}", indent_type),
                        format!(
                            "Uses {} for indentation (width: {})",
                            indent_type, metrics.indentation_width
                        ),
                    )
                }
                StylePatternType::SpacingConvention => (
                    "spacing_convention".to_string(),
                    format!("Spacing conventions: {}", metrics.average_line_length),
                ),
                StylePatternType::CommentStyle => (
                    "comment_style".to_string(),
                    format!("Comment style: {}", metrics.comment_style),
                ),
                StylePatternType::LineLength => (
                    "line_length".to_string(),
                    format!(
                        "Average line length: {}, Max: {}",
                        metrics.average_line_length, metrics.max_line_length
                    ),
                ),
                StylePatternType::ImportOrganization => (
                    "import_organization".to_string(),
                    format!("Import organization: {}", metrics.comment_style),
                ),
            };

            patterns.push(CodeStylePattern {
                pattern_name,
                pattern_type: convention,
                language: language.to_string(),
                style_guide_reference: self.get_style_guide_reference(language),
                description,
            });
        }

        Ok(patterns)
    }

    fn analyze_formatting(&self, code: &str) -> Result<FormattingMetrics> {
        let (uses_tabs, indentation_width) = self.analyze_indentation(code);
        let (average_line_length, max_line_length) = self.analyze_line_length(code);

        Ok(FormattingMetrics {
            indentation_width,
            uses_tabs,
            average_line_length,
            max_line_length,
            comment_style: "standard".to_string(),
        })
    }

    fn detect_conventions(&self, _metrics: &FormattingMetrics) -> Vec<StylePatternType> {
        let mut conventions = Vec::new();

        // Always detect indentation style
        conventions.push(StylePatternType::IndentationStyle);

        // Detect spacing convention
        conventions.push(StylePatternType::SpacingConvention);

        // Detect comment style
        conventions.push(StylePatternType::CommentStyle);

        // Detect line length convention
        conventions.push(StylePatternType::LineLength);

        // Detect import organization
        conventions.push(StylePatternType::ImportOrganization);

        conventions
    }
}

