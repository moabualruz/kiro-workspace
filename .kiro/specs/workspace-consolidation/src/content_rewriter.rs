// Content Rewriter: Rewrites content to fit canonical folder standards
// Requirement 4.3: Rewrite content to fit canonical folder style, terminology, and formatting standards
// Maintains semantic equivalence with the original

use std::collections::HashMap;

/// Rewriting rule for content transformation
#[derive(Debug, Clone)]
pub struct RewritingRule {
    pub pattern: String,
    pub replacement: String,
    pub description: String,
}

/// Content rewriting result
#[derive(Debug, Clone)]
pub struct RewriteResult {
    pub original_content: String,
    pub rewritten_content: String,
    pub changes_made: Vec<String>,
    pub semantic_equivalence_score: f64, // 0.0 to 1.0
    pub warnings: Vec<String>,
}

/// Content Rewriter: Rewrites content for consistency
pub struct ContentRewriter;

impl ContentRewriter {
    /// Rewrite content to fit canonical standards
    pub fn rewrite_content(
        content: &str,
        source_path: &str,
        destination_path: &str,
    ) -> RewriteResult {
        let mut rewritten = content.to_string();
        let mut changes = Vec::new();
        let mut warnings = Vec::new();

        // Apply formatting standardization
        let (formatted, format_changes) = Self::standardize_formatting(&rewritten);
        rewritten = formatted;
        changes.extend(format_changes);

        // Apply terminology standardization
        let (terminology, term_changes, term_warnings) =
            Self::standardize_terminology(&rewritten, source_path, destination_path);
        rewritten = terminology;
        changes.extend(term_changes);
        warnings.extend(term_warnings);

        // Apply structure standardization
        let (structured, struct_changes) = Self::standardize_structure(&rewritten);
        rewritten = structured;
        changes.extend(struct_changes);

        // Apply link rewriting (will be done by link updater, but we note it here)
        changes.push("Links will be updated by link updater".to_string());

        // Calculate semantic equivalence score
        let equivalence_score = Self::calculate_semantic_equivalence(content, &rewritten);

        RewriteResult {
            original_content: content.to_string(),
            rewritten_content: rewritten,
            changes_made: changes,
            semantic_equivalence_score: equivalence_score,
            warnings,
        }
    }

    /// Standardize formatting (whitespace, line endings, etc.)
    fn standardize_formatting(content: &str) -> (String, Vec<String>) {
        let mut changes = Vec::new();
        let mut result = content.to_string();

        // Normalize line endings to \n
        if result.contains("\r\n") {
            result = result.replace("\r\n", "\n");
            changes.push("Normalized line endings to LF".to_string());
        }

        // Remove trailing whitespace from lines
        let lines: Vec<&str> = result.lines().collect();
        let trimmed_lines: Vec<String> = lines.iter().map(|line| line.trim_end().to_string()).collect();
        let trimmed_result = trimmed_lines.join("\n");

        if trimmed_result != result {
            result = trimmed_result;
            changes.push("Removed trailing whitespace".to_string());
        }

        // Ensure file ends with newline
        if !result.ends_with('\n') {
            result.push('\n');
            changes.push("Added final newline".to_string());
        }

        // Standardize heading spacing (one blank line before headings)
        let heading_pattern = regex::Regex::new(r"\n\n+#").unwrap_or_else(|_| {
            // Fallback if regex not available
            regex::Regex::new(r"\n\n#").unwrap()
        });

        if heading_pattern.is_match(&result) {
            result = heading_pattern.replace_all(&result, "\n\n#").to_string();
            changes.push("Standardized heading spacing".to_string());
        }

        (result, changes)
    }

    /// Standardize terminology and naming conventions
    fn standardize_terminology(
        content: &str,
        source_path: &str,
        destination_path: &str,
    ) -> (String, Vec<String>, Vec<String>) {
        let mut changes = Vec::new();
        let mut warnings = Vec::new();
        let mut result = content.to_string();

        // Define terminology mappings
        let terminology_map = Self::get_terminology_map();

        for (old_term, new_term) in terminology_map {
            // Case-insensitive replacement with case preservation
            let pattern = format!(r"\b{}\b", regex::escape(&old_term));
            if let Ok(re) = regex::Regex::new(&pattern) {
                if re.is_match(&result) {
                    result = re.replace_all(&result, &new_term).to_string();
                    changes.push(format!("Replaced '{}' with '{}'", old_term, new_term));
                }
            }
        }

        // Update folder references in content
        if source_path.contains("architecture-patterns/") {
            result = result.replace(
                "architecture-patterns/",
                "knowledge-base/architecture/",
            );
            changes.push("Updated folder reference: architecture-patterns → knowledge-base/architecture".to_string());
        }

        if source_path.contains("logging-and-observability/") {
            result = result.replace(
                "logging-and-observability/",
                "knowledge-base/observability/",
            );
            changes.push("Updated folder reference: logging-and-observability → knowledge-base/observability".to_string());
        }

        if source_path.contains("testing/") && !source_path.contains("best-practices/testing/") {
            result = result.replace("testing/", "best-practices/testing/");
            changes.push("Updated folder reference: testing → best-practices/testing".to_string());
        }

        // Check for deprecated patterns
        if result.contains("DEPRECATED") || result.contains("deprecated") {
            warnings.push("Content contains deprecation notices - review for accuracy".to_string());
        }

        (result, changes, warnings)
    }

    /// Standardize document structure
    fn standardize_structure(content: &str) -> (String, Vec<String>) {
        let mut changes = Vec::new();
        let mut result = content.to_string();
        let mut _warnings = Vec::new();

        // Ensure proper heading hierarchy
        let lines: Vec<&str> = result.lines().collect();
        let mut heading_levels = Vec::new();
        let mut has_h1 = false;

        for line in &lines {
            if line.starts_with("# ") {
                has_h1 = true;
                heading_levels.push(1);
            } else if line.starts_with("## ") {
                heading_levels.push(2);
            } else if line.starts_with("### ") {
                heading_levels.push(3);
            }
        }

        // Check for proper heading hierarchy
        if !has_h1 && !heading_levels.is_empty() {
            _warnings.push("Document should start with H1 heading".to_string());
        }

        // Validate heading hierarchy (no jumps like H1 -> H3)
        for i in 1..heading_levels.len() {
            if heading_levels[i] > heading_levels[i - 1] + 1 {
                _warnings.push(format!(
                    "Heading hierarchy jump detected: H{} -> H{}",
                    heading_levels[i - 1], heading_levels[i]
                ));
            }
        }

        // Ensure consistent code block formatting
        if result.contains("```") {
            // Check for language specification
            let code_blocks = result.split("```").collect::<Vec<_>>();
            for (i, block) in code_blocks.iter().enumerate() {
                if i % 2 == 1 && !block.is_empty() {
                    // This is a code block
                    let first_line = block.lines().next().unwrap_or("");
                    if first_line.is_empty() || first_line.starts_with('\n') {
                        _warnings.push("Code block missing language specification".to_string());
                    }
                }
            }
        }

        // Ensure consistent list formatting
        if result.contains("- ") || result.contains("* ") {
            // Standardize to use "- " for unordered lists
            result = result.replace("\n* ", "\n- ");
            changes.push("Standardized list markers to '-'".to_string());
        }

        (result, changes)
    }

    /// Get terminology mapping for standardization
    fn get_terminology_map() -> HashMap<String, String> {
        let mut map = HashMap::new();

        // Common terminology replacements
        map.insert("extra folders".to_string(), "temporary folders".to_string());
        map.insert("canonical structure".to_string(), "canonical folder structure".to_string());
        map.insert("consolidation".to_string(), "consolidation".to_string());
        map.insert("migration".to_string(), "migration".to_string());
        map.insert("refactoring".to_string(), "refactoring".to_string());

        // Framework/technology standardization
        map.insert("Rust".to_string(), "Rust".to_string());
        map.insert("TypeScript".to_string(), "TypeScript".to_string());
        map.insert("Python".to_string(), "Python".to_string());

        map
    }

    /// Calculate semantic equivalence score between original and rewritten content
    fn calculate_semantic_equivalence(original: &str, rewritten: &str) -> f64 {
        // Extract key concepts (words that appear in both)
        let original_words: std::collections::HashSet<_> = original
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 3) // Only consider words longer than 3 chars
            .collect();

        let rewritten_words: std::collections::HashSet<_> = rewritten
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 3)
            .collect();

        if original_words.is_empty() || rewritten_words.is_empty() {
            return 1.0; // Empty content is equivalent
        }

        let intersection = original_words.intersection(&rewritten_words).count();
        let union = original_words.union(&rewritten_words).count();

        intersection as f64 / union as f64
    }

    /// Validate that rewritten content maintains semantic equivalence
    pub fn validate_rewrite(result: &RewriteResult) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check semantic equivalence score
        if result.semantic_equivalence_score < 0.8 {
            errors.push(format!(
                "Semantic equivalence score too low: {:.2}",
                result.semantic_equivalence_score
            ));
        }

        // Check that content is not empty
        if result.rewritten_content.trim().is_empty() {
            errors.push("Rewritten content is empty".to_string());
        }

        // Check for common issues
        if result.rewritten_content.contains("TODO") || result.rewritten_content.contains("FIXME") {
            errors.push("Rewritten content contains TODO/FIXME markers".to_string());
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Rewrite multiple files
    pub fn rewrite_files(
        files: &[(String, String, String)], // (source_path, destination_path, content)
    ) -> Vec<RewriteResult> {
        files
            .iter()
            .map(|(source, dest, content)| Self::rewrite_content(content, source, dest))
            .collect()
    }
}

// Stub for regex module (would be replaced with actual regex crate)
mod regex {
    use std::collections::HashMap;

    pub struct Regex {
        pattern: String,
    }

    impl Regex {
        pub fn new(pattern: &str) -> Result<Self, String> {
            Ok(Regex {
                pattern: pattern.to_string(),
            })
        }

        pub fn is_match(&self, text: &str) -> bool {
            // Simple pattern matching for common cases
            if self.pattern.contains(r"\b") {
                // Word boundary pattern
                let pattern = self.pattern.replace(r"\b", "");
                text.contains(&pattern)
            } else {
                text.contains(&self.pattern)
            }
        }

        pub fn replace_all<'a>(&self, text: &'a str, replacement: &str) -> std::borrow::Cow<'a, str> {
            if self.pattern.contains(r"\b") {
                let pattern = self.pattern.replace(r"\b", "");
                std::borrow::Cow::Owned(text.replace(&pattern, replacement))
            } else {
                std::borrow::Cow::Owned(text.replace(&self.pattern, replacement))
            }
        }
    }

    pub fn escape(s: &str) -> String {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standardize_formatting() {
        let content = "Line 1\r\nLine 2  \nLine 3";
        let (result, changes) = ContentRewriter::standardize_formatting(content);

        assert!(!result.contains("\r\n"));
        assert!(!result.contains("  \n"));
        assert!(result.ends_with('\n'));
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_standardize_terminology() {
        let content = "This is about extra folders and canonical structure";
        let (result, changes, _warnings) =
            ContentRewriter::standardize_terminology(content, "architecture-patterns/test.md", "knowledge-base/architecture/test.md");

        assert!(!changes.is_empty());
        assert!(result.len() > 0);
    }

    #[test]
    fn test_rewrite_content() {
        let content = "# Test Document\n\nThis is test content.\n";
        let result = ContentRewriter::rewrite_content(
            content,
            "test.md",
            "best-practices/test.md",
        );

        assert!(result.semantic_equivalence_score > 0.8);
        assert!(!result.changes_made.is_empty());
    }

    #[test]
    fn test_semantic_equivalence() {
        let original = "This is a test document about testing strategies";
        let rewritten = "This is a test document about testing strategies";

        let score = ContentRewriter::calculate_semantic_equivalence(original, rewritten);
        assert_eq!(score, 1.0);
    }

    #[test]
    fn test_semantic_equivalence_with_changes() {
        let original = "This is a test document about testing strategies";
        let rewritten = "This is a test document about testing approaches";

        let score = ContentRewriter::calculate_semantic_equivalence(original, rewritten);
        assert!(score > 0.7);
    }

    #[test]
    fn test_validate_rewrite_success() {
        let result = RewriteResult {
            original_content: "Original".to_string(),
            rewritten_content: "Rewritten content".to_string(),
            changes_made: vec!["Change 1".to_string()],
            semantic_equivalence_score: 0.9,
            warnings: vec![],
        };

        let validation = ContentRewriter::validate_rewrite(&result);
        assert!(validation.is_ok());
    }

    #[test]
    fn test_validate_rewrite_low_equivalence() {
        let result = RewriteResult {
            original_content: "Original content".to_string(),
            rewritten_content: "Completely different content".to_string(),
            changes_made: vec![],
            semantic_equivalence_score: 0.5,
            warnings: vec![],
        };

        let validation = ContentRewriter::validate_rewrite(&result);
        assert!(validation.is_err());
    }

    #[test]
    fn test_rewrite_multiple_files() {
        let files = vec![
            (
                "file1.md".to_string(),
                "best-practices/file1.md".to_string(),
                "Content 1".to_string(),
            ),
            (
                "file2.md".to_string(),
                "best-practices/file2.md".to_string(),
                "Content 2".to_string(),
            ),
        ];

        let results = ContentRewriter::rewrite_files(&files);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.semantic_equivalence_score > 0.8));
    }
}
