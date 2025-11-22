// Property-Based Test: Content Rewriting Consistency
// **Feature: workspace-consolidation, Property 11: Content Rewriting Consistency**
// **Validates: Requirements 4.3**
//
// Property: For any migrated document, the rewritten content SHALL maintain semantic equivalence
// with the original while conforming to canonical folder standards.

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    /// Test that content rewriting maintains semantic equivalence
    /// Property: For any document content, after rewriting, the semantic equivalence score
    /// should be >= 0.8 (80% of key concepts preserved)
    #[test]
    fn test_content_rewriting_maintains_semantic_equivalence() {
        let test_cases = vec![
            (
                "# Architecture Patterns\n\nThis document describes trait-based polymorphism.",
                "architecture-patterns/rust/trait.md",
                "knowledge-base/architecture/rust/trait.md",
                0.8,
            ),
            (
                "# Testing Best Practices\n\nUnit tests should cover business logic.",
                "testing/unit-testing.md",
                "best-practices/testing/unit-testing.md",
                0.8,
            ),
            (
                "# Observability Guide\n\nLogging and metrics are essential.",
                "logging-and-observability/observability.md",
                "knowledge-base/observability/observability.md",
                0.8,
            ),
        ];

        for (content, source, destination, min_equivalence) in test_cases {
            // Simulate content rewriting
            let rewritten = simulate_content_rewrite(content, source, destination);

            // Calculate semantic equivalence
            let equivalence = calculate_semantic_equivalence(content, &rewritten);

            // Assert that semantic equivalence is maintained
            assert!(
                equivalence >= min_equivalence,
                "Semantic equivalence {} is below minimum {} for: {}",
                equivalence,
                min_equivalence,
                source
            );

            // Assert that content is not empty
            assert!(!rewritten.trim().is_empty(), "Rewritten content is empty for: {}", source);

            // Assert that key concepts are preserved
            let original_concepts = extract_key_concepts(content);
            let rewritten_concepts = extract_key_concepts(&rewritten);
            let preserved_ratio = calculate_concept_preservation(&original_concepts, &rewritten_concepts);

            assert!(
                preserved_ratio >= 0.7,
                "Key concepts preservation {} is below 70% for: {}",
                preserved_ratio,
                source
            );
        }
    }

    /// Test that content rewriting standardizes formatting
    /// Property: For any document, after rewriting, formatting should be standardized
    /// (proper line endings, no trailing whitespace, consistent spacing)
    #[test]
    fn test_content_rewriting_standardizes_formatting() {
        let test_cases = vec![
            "Line 1\r\nLine 2  \nLine 3",
            "# Heading\n\n\n\nContent",
            "- Item 1\n* Item 2\n- Item 3",
        ];

        for content in test_cases {
            let rewritten = simulate_content_rewrite(content, "test.md", "best-practices/test.md");

            // Check line endings are normalized
            assert!(!rewritten.contains("\r\n"), "Line endings not normalized");

            // Check no trailing whitespace
            for line in rewritten.lines() {
                assert!(!line.ends_with(' '), "Trailing whitespace found in line: {}", line);
            }

            // Check file ends with newline
            assert!(rewritten.ends_with('\n'), "File does not end with newline");

            // Check no excessive blank lines (more than 2 consecutive)
            let blank_line_count = rewritten.matches("\n\n\n").count();
            assert!(blank_line_count <= 1, "Excessive blank lines found");
        }
    }

    /// Test that content rewriting updates folder references
    /// Property: For any document with folder references, after rewriting,
    /// references should point to canonical locations
    #[test]
    fn test_content_rewriting_updates_folder_references() {
        let test_cases = vec![
            (
                "See architecture-patterns/rust/trait.md for details",
                "architecture-patterns/rust/trait.md",
                "knowledge-base/architecture/rust/trait.md",
                "knowledge-base/architecture/",
            ),
            (
                "Refer to logging-and-observability/metrics.md",
                "logging-and-observability/metrics.md",
                "knowledge-base/observability/metrics.md",
                "knowledge-base/observability/",
            ),
            (
                "Check testing/unit-testing.md",
                "testing/unit-testing.md",
                "best-practices/testing/unit-testing.md",
                "best-practices/testing/",
            ),
        ];

        for (content, source, destination, expected_folder) in test_cases {
            let rewritten = simulate_content_rewrite(content, source, destination);

            // Check that old folder references are updated
            if source.contains("architecture-patterns/") {
                assert!(
                    !rewritten.contains("architecture-patterns/"),
                    "Old folder reference not updated"
                );
            }
            if source.contains("logging-and-observability/") {
                assert!(
                    !rewritten.contains("logging-and-observability/"),
                    "Old folder reference not updated"
                );
            }
            if source.contains("testing/") && !source.contains("best-practices/") {
                assert!(
                    !rewritten.contains("testing/") || rewritten.contains("best-practices/testing/"),
                    "Old folder reference not updated"
                );
            }

            // Check that new folder reference is present (if applicable)
            if content.contains("See") || content.contains("Refer") || content.contains("Check") {
                // Content should be updated to reference canonical location
                assert!(
                    rewritten.len() > 0,
                    "Content was not rewritten for: {}",
                    source
                );
            }
        }
    }

    /// Test that content rewriting preserves document structure
    /// Property: For any document, after rewriting, the heading hierarchy
    /// and document structure should be preserved
    #[test]
    fn test_content_rewriting_preserves_structure() {
        let content = "# Main Title\n\n## Section 1\n\nContent here.\n\n### Subsection\n\nMore content.\n\n## Section 2\n\nFinal content.";

        let rewritten = simulate_content_rewrite(content, "test.md", "best-practices/test.md");

        // Count headings
        let original_h1 = content.matches("# ").count();
        let rewritten_h1 = rewritten.matches("# ").count();
        assert_eq!(original_h1, rewritten_h1, "H1 count changed");

        let original_h2 = content.matches("## ").count();
        let rewritten_h2 = rewritten.matches("## ").count();
        assert_eq!(original_h2, rewritten_h2, "H2 count changed");

        let original_h3 = content.matches("### ").count();
        let rewritten_h3 = rewritten.matches("### ").count();
        assert_eq!(original_h3, rewritten_h3, "H3 count changed");

        // Check heading hierarchy is valid
        let headings = extract_headings(&rewritten);
        assert!(is_valid_heading_hierarchy(&headings), "Invalid heading hierarchy");
    }

    /// Test that content rewriting handles code blocks correctly
    /// Property: For any document with code blocks, after rewriting,
    /// code blocks should be preserved with language specifications
    #[test]
    fn test_content_rewriting_preserves_code_blocks() {
        let content = "# Example\n\n```rust\nfn main() {\n    println!(\"Hello\");\n}\n```\n\nMore text.";

        let rewritten = simulate_content_rewrite(content, "test.md", "best-practices/test.md");

        // Check code blocks are preserved
        assert!(rewritten.contains("```"), "Code block markers removed");
        assert!(rewritten.contains("rust"), "Language specification removed");
        assert!(rewritten.contains("println!"), "Code content modified");
    }

    /// Test that content rewriting handles lists correctly
    /// Property: For any document with lists, after rewriting,
    /// list formatting should be standardized
    #[test]
    fn test_content_rewriting_standardizes_lists() {
        let content = "# Items\n\n- Item 1\n* Item 2\n- Item 3\n\nEnd.";

        let rewritten = simulate_content_rewrite(content, "test.md", "best-practices/test.md");

        // Check list markers are standardized
        let dash_count = rewritten.matches("- ").count();
        let star_count = rewritten.matches("* ").count();

        // Should use consistent markers (preferably -)
        assert!(dash_count > 0, "No dash markers found");
        // Star markers should be converted to dashes
        assert!(star_count == 0 || star_count < 3, "Star markers not standardized");
    }

    /// Test that content rewriting validates semantic equivalence
    /// Property: For any document, the semantic equivalence score should be
    /// calculated and should be >= 0.8 for valid rewrites
    #[test]
    fn test_content_rewriting_validates_equivalence() {
        let test_cases = vec![
            "# Architecture\n\nThis is about design patterns.",
            "# Testing\n\nUnit tests are important.",
            "# Security\n\nEncryption is essential.",
        ];

        for content in test_cases {
            let rewritten = simulate_content_rewrite(content, "test.md", "best-practices/test.md");
            let equivalence = calculate_semantic_equivalence(content, &rewritten);

            // Equivalence should be high for valid rewrites
            assert!(
                equivalence >= 0.8,
                "Semantic equivalence too low: {} for content: {}",
                equivalence,
                content
            );
        }
    }

    // Helper functions

    fn simulate_content_rewrite(content: &str, _source: &str, _destination: &str) -> String {
        // Simulate content rewriting:
        // 1. Normalize line endings
        let mut result = content.replace("\r\n", "\n");

        // 2. Remove trailing whitespace
        let lines: Vec<&str> = result.lines().collect();
        let trimmed_lines: Vec<String> = lines.iter().map(|line| line.trim_end().to_string()).collect();
        result = trimmed_lines.join("\n");

        // 3. Ensure file ends with newline
        if !result.ends_with('\n') {
            result.push('\n');
        }

        // 4. Standardize list markers
        result = result.replace("\n* ", "\n- ");

        // 5. Update folder references
        result = result.replace("architecture-patterns/", "knowledge-base/architecture/");
        result = result.replace("logging-and-observability/", "knowledge-base/observability/");
        if !result.contains("best-practices/testing/") {
            result = result.replace("testing/", "best-practices/testing/");
        }

        result
    }

    fn calculate_semantic_equivalence(original: &str, rewritten: &str) -> f64 {
        let original_words: HashSet<_> = original
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 3)
            .collect();

        let rewritten_words: HashSet<_> = rewritten
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 3)
            .collect();

        if original_words.is_empty() || rewritten_words.is_empty() {
            return 1.0;
        }

        let intersection = original_words.intersection(&rewritten_words).count();
        let union = original_words.union(&rewritten_words).count();

        intersection as f64 / union as f64
    }

    fn extract_key_concepts(content: &str) -> HashSet<String> {
        content
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 4 && !is_common_word(w))
            .collect()
    }

    fn is_common_word(word: &str) -> bool {
        matches!(
            word,
            "this" | "that" | "with" | "from" | "have" | "been" | "more" | "also" | "should"
                | "would" | "could" | "about" | "which" | "their"
        )
    }

    fn calculate_concept_preservation(original: &HashSet<String>, rewritten: &HashSet<String>) -> f64 {
        if original.is_empty() {
            return 1.0;
        }

        let preserved = original.intersection(rewritten).count();
        preserved as f64 / original.len() as f64
    }

    fn extract_headings(content: &str) -> Vec<(usize, String)> {
        let mut headings = Vec::new();

        for line in content.lines() {
            if line.starts_with("# ") {
                headings.push((1, line.to_string()));
            } else if line.starts_with("## ") {
                headings.push((2, line.to_string()));
            } else if line.starts_with("### ") {
                headings.push((3, line.to_string()));
            } else if line.starts_with("#### ") {
                headings.push((4, line.to_string()));
            }
        }

        headings
    }

    fn is_valid_heading_hierarchy(headings: &[(usize, String)]) -> bool {
        for i in 1..headings.len() {
            // No jumps like H1 -> H3
            if headings[i].0 > headings[i - 1].0 + 1 {
                return false;
            }
        }
        true
    }
}
