//! Formatting verification for generated documentation
//!
//! Verifies that generated documentation follows markdown standards and
//! has consistent formatting.
//!
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{DocumentationError, Result};
use std::fs;
use std::path::Path;

/// Verifies documentation formatting
///
/// Checks that documentation follows markdown standards and has consistent formatting.
pub struct FormattingVerifier;

impl FormattingVerifier {
    /// Create a new formatting verifier
    pub fn new() -> Self {
        Self
    }

    /// Verify markdown syntax
    ///
    /// Checks for common markdown syntax issues
    pub fn verify_markdown_syntax(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !file_path.exists() {
            return Ok(issues);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        // Check for unmatched brackets
        let open_brackets = content.matches('[').count();
        let close_brackets = content.matches(']').count();
        if open_brackets != close_brackets {
            issues.push(format!(
                "Unmatched brackets: {} open, {} close",
                open_brackets, close_brackets
            ));
        }

        // Check for unmatched parentheses in links
        let open_parens = content.matches('(').count();
        let close_parens = content.matches(')').count();
        if open_parens != close_parens {
            issues.push(format!(
                "Unmatched parentheses: {} open, {} close",
                open_parens, close_parens
            ));
        }

        // Check for unmatched code blocks
        let code_block_count = content.matches("```").count();
        if code_block_count % 2 != 0 {
            issues.push("Unmatched code blocks (odd number of ```)".to_string());
        }

        Ok(issues)
    }

    /// Verify consistent heading levels
    ///
    /// Checks that heading levels are used consistently and don't skip levels
    pub fn verify_heading_levels(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !file_path.exists() {
            return Ok(issues);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        let mut min_level = 7;
        let mut max_level = 0;
        let mut prev_level = 0;

        for line in content.lines() {
            // Count the number of '#' characters at the start of the line
            let level = line.chars().take_while(|c| *c == '#').count();

            if level > 0 && level <= 6 {
                min_level = min_level.min(level);
                max_level = max_level.max(level);

                // Check for skipped levels (e.g., # then ###)
                if prev_level > 0 && level > prev_level + 1 {
                    issues.push(format!(
                        "Heading level skipped: level {} to level {}",
                        prev_level, level
                    ));
                }

                prev_level = level;
            }
        }

        Ok(issues)
    }

    /// Verify code blocks have language specified
    ///
    /// Checks that code blocks specify a language for syntax highlighting
    pub fn verify_code_blocks(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !file_path.exists() {
            return Ok(issues);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        let mut in_code_block = false;
        let mut line_num = 0;

        for line in content.lines() {
            line_num += 1;

            if let Some(after_backticks) = line.strip_prefix("```") {
                if in_code_block {
                    in_code_block = false;
                } else {
                    // Check if language is specified
                    if after_backticks.trim().is_empty() {
                        issues.push(format!(
                            "Code block at line {} does not specify a language",
                            line_num
                        ));
                    }
                    in_code_block = true;
                }
            }
        }

        Ok(issues)
    }

    /// Verify consistent line endings
    ///
    /// Checks that the file uses consistent line endings
    pub fn verify_line_endings(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !file_path.exists() {
            return Ok(issues);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        let crlf_count = content.matches("\r\n").count();
        let lf_count = content.matches('\n').count() - crlf_count;

        if crlf_count > 0 && lf_count > 0 {
            issues.push(format!(
                "Mixed line endings: {} CRLF, {} LF",
                crlf_count, lf_count
            ));
        }

        Ok(issues)
    }

    /// Verify no trailing whitespace
    ///
    /// Checks that lines don't have trailing whitespace
    pub fn verify_no_trailing_whitespace(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !file_path.exists() {
            return Ok(issues);
        }

        let content = fs::read_to_string(file_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read file: {}", e))
        })?;

        let mut line_num = 0;
        for line in content.lines() {
            line_num += 1;
            if line.ends_with(' ') || line.ends_with('\t') {
                issues.push(format!("Line {} has trailing whitespace", line_num));
            }
        }

        Ok(issues)
    }

    /// Verify all formatting rules
    ///
    /// Runs all formatting checks on a file
    pub fn verify_all(&self, file_path: &Path) -> Result<Vec<String>> {
        let mut all_issues = Vec::new();

        all_issues.extend(self.verify_markdown_syntax(file_path)?);
        all_issues.extend(self.verify_heading_levels(file_path)?);
        all_issues.extend(self.verify_code_blocks(file_path)?);
        all_issues.extend(self.verify_line_endings(file_path)?);
        all_issues.extend(self.verify_no_trailing_whitespace(file_path)?);

        Ok(all_issues)
    }
}

impl Default for FormattingVerifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_formatting_verifier_creation() {
        let verifier = FormattingVerifier::new();
        assert_eq!(std::mem::size_of_val(&verifier), 0);
    }

    #[test]
    fn test_verify_markdown_syntax_valid() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        let content = r#"
# Title

[Link](file.md)

```rust
fn main() {}
```
"#;
        fs::write(&file_path, content).unwrap();

        let issues = verifier.verify_markdown_syntax(&file_path).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_verify_markdown_syntax_unmatched_brackets() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        fs::write(&file_path, "[Link").unwrap();

        let issues = verifier.verify_markdown_syntax(&file_path).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("Unmatched brackets"));
    }

    #[test]
    fn test_verify_heading_levels_valid() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        let content = r#"
# Title

## Section

### Subsection
"#;
        fs::write(&file_path, content).unwrap();

        let issues = verifier.verify_heading_levels(&file_path).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_verify_heading_levels_skipped() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        // Use content without leading newline to ensure proper parsing
        let content = "# Title\n\n### Subsection (skipped level 2)\n";
        fs::write(&file_path, content).unwrap();

        let issues = verifier.verify_heading_levels(&file_path).unwrap();
        assert!(
            !issues.is_empty(),
            "Expected issues for skipped heading levels, but got none"
        );
        assert!(
            issues[0].contains("skipped"),
            "Expected 'skipped' in issue message, got: {}",
            issues[0]
        );
    }

    #[test]
    fn test_verify_code_blocks_valid() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        let content = r#"
# Title

```rust
fn main() {}
```

```python
print("hello")
```
"#;
        fs::write(&file_path, content).unwrap();

        let issues = verifier.verify_code_blocks(&file_path).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_verify_code_blocks_no_language() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        let content = r#"
# Title

```
fn main() {}
```
"#;
        fs::write(&file_path, content).unwrap();

        let issues = verifier.verify_code_blocks(&file_path).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("does not specify a language"));
    }

    #[test]
    fn test_verify_no_trailing_whitespace_valid() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        fs::write(&file_path, "# Title\n\nContent\n").unwrap();

        let issues = verifier.verify_no_trailing_whitespace(&file_path).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_verify_no_trailing_whitespace_found() {
        let verifier = FormattingVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");

        fs::write(&file_path, "# Title  \n\nContent\n").unwrap();

        let issues = verifier.verify_no_trailing_whitespace(&file_path).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("trailing whitespace"));
    }
}
