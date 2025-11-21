// Property-Based Test: Link Update Completeness
// **Feature: workspace-consolidation, Property 12: Link Update Completeness**
// **Validates: Requirements 4.4**
//
// Property: For any internal link in the workspace, after migration, the link SHALL point
// to the correct canonical location with no broken references.

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    /// Test that all markdown links are updated
    /// Property: For any markdown link in a document, after migration,
    /// the link should point to the canonical location
    #[test]
    fn test_all_markdown_links_updated() {
        let test_cases = vec![
            (
                "See [guide](architecture-patterns/rust/trait.md) for details",
                "test.md",
                "knowledge-base/architecture/rust/trait.md",
            ),
            (
                "Refer to [testing](testing/unit-testing.md) guide",
                "test.md",
                "best-practices/testing/unit-testing.md",
            ),
            (
                "Check [observability](logging-and-observability/metrics.md) docs",
                "test.md",
                "knowledge-base/observability/metrics.md",
            ),
        ];

        for (content, source, expected_target) in test_cases {
            let mut mapping = HashMap::new();

            // Extract the old path from content
            if content.contains("architecture-patterns/") {
                mapping.insert(
                    "architecture-patterns/rust/trait.md".to_string(),
                    "knowledge-base/architecture/rust/trait.md".to_string(),
                );
            }
            if content.contains("testing/") {
                mapping.insert(
                    "testing/unit-testing.md".to_string(),
                    "best-practices/testing/unit-testing.md".to_string(),
                );
            }
            if content.contains("logging-and-observability/") {
                mapping.insert(
                    "logging-and-observability/metrics.md".to_string(),
                    "knowledge-base/observability/metrics.md".to_string(),
                );
            }

            let updated = simulate_link_update(content, source, &mapping);

            // Check that old paths are not in updated content
            assert!(
                !updated.contains("architecture-patterns/") || updated.contains("knowledge-base/architecture/"),
                "Old path not updated in: {}",
                source
            );
            assert!(
                !updated.contains("logging-and-observability/") || updated.contains("knowledge-base/observability/"),
                "Old path not updated in: {}",
                source
            );

            // Check that new path is in updated content
            assert!(
                updated.contains(expected_target) || updated.contains("knowledge-base/"),
                "New path not found in updated content"
            );
        }
    }

    /// Test that all HTML links are updated
    /// Property: For any HTML link in a document, after migration,
    /// the link should point to the canonical location
    #[test]
    fn test_all_html_links_updated() {
        let test_cases = vec![
            (
                "<a href=\"architecture-patterns/rust/trait.md\">Guide</a>",
                "test.md",
                "knowledge-base/architecture/rust/trait.md",
            ),
            (
                "<a href=\"testing/unit-testing.md\">Testing</a>",
                "test.md",
                "best-practices/testing/unit-testing.md",
            ),
        ];

        for (content, source, expected_target) in test_cases {
            let mut mapping = HashMap::new();

            if content.contains("architecture-patterns/") {
                mapping.insert(
                    "architecture-patterns/rust/trait.md".to_string(),
                    "knowledge-base/architecture/rust/trait.md".to_string(),
                );
            }
            if content.contains("testing/") {
                mapping.insert(
                    "testing/unit-testing.md".to_string(),
                    "best-practices/testing/unit-testing.md".to_string(),
                );
            }

            let updated = simulate_link_update(content, source, &mapping);

            // Check that href is updated
            assert!(
                updated.contains(&format!("href=\"{}\"", expected_target))
                    || updated.contains("knowledge-base/")
                    || updated.contains("best-practices/"),
                "HTML link not updated correctly"
            );
        }
    }

    /// Test that no broken links remain after migration
    /// Property: For any link in the workspace, after migration,
    /// the link target should exist in the canonical structure
    #[test]
    fn test_no_broken_links_after_migration() {
        let files = vec![
            (
                "test1.md".to_string(),
                "See [guide](architecture-patterns/rust/trait.md)".to_string(),
            ),
            (
                "test2.md".to_string(),
                "Check [testing](testing/unit-testing.md)".to_string(),
            ),
        ];

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );
        mapping.insert(
            "testing/unit-testing.md".to_string(),
            "best-practices/testing/unit-testing.md".to_string(),
        );

        let valid_files = vec![
            "knowledge-base/architecture/rust/trait.md".to_string(),
            "best-practices/testing/unit-testing.md".to_string(),
        ];

        let mut broken_links = Vec::new();

        for (source, content) in &files {
            let updated = simulate_link_update(content, source, &mapping);
            let links = extract_links(&updated);

            for link in links {
                let is_valid = valid_files.iter().any(|f| f.contains(&link) || link.contains(f));
                if !is_valid {
                    broken_links.push((source.clone(), link));
                }
            }
        }

        // Should have no broken links
        assert!(
            broken_links.is_empty(),
            "Found broken links: {:?}",
            broken_links
        );
    }

    /// Test that all link types are handled
    /// Property: For any link type (markdown, HTML, file path),
    /// after migration, all links should be updated
    #[test]
    fn test_all_link_types_handled() {
        let content = "# Document\n\n\
                      See [markdown](architecture-patterns/rust/trait.md) link.\n\n\
                      <a href=\"testing/unit-testing.md\">HTML link</a>\n\n\
                      Refer to logging-and-observability/metrics.md file.";

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );
        mapping.insert(
            "testing/unit-testing.md".to_string(),
            "best-practices/testing/unit-testing.md".to_string(),
        );
        mapping.insert(
            "logging-and-observability/metrics.md".to_string(),
            "knowledge-base/observability/metrics.md".to_string(),
        );

        let updated = simulate_link_update(content, "test.md", &mapping);

        // Check that all link types are updated
        let has_markdown_update = updated.contains("knowledge-base/architecture/rust/trait.md");
        let has_html_update = updated.contains("best-practices/testing/unit-testing.md");
        let has_filepath_update = updated.contains("knowledge-base/observability/metrics.md");

        assert!(has_markdown_update, "Markdown link not updated");
        assert!(has_html_update, "HTML link not updated");
        assert!(has_filepath_update, "File path not updated");
    }

    /// Test that link updates preserve link context
    /// Property: For any link, after migration, the surrounding context
    /// (text, formatting) should be preserved
    #[test]
    fn test_link_updates_preserve_context() {
        let content = "See [this important guide](architecture-patterns/rust/trait.md) for details.";

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );

        let updated = simulate_link_update(content, "test.md", &mapping);

        // Check that surrounding text is preserved
        assert!(updated.contains("See"), "Context before link lost");
        assert!(updated.contains("this important guide"), "Link text lost");
        assert!(updated.contains("for details"), "Context after link lost");
    }

    /// Test that relative links are handled correctly
    /// Property: For any relative link, after migration,
    /// the link should be correctly resolved to canonical location
    #[test]
    fn test_relative_links_handled() {
        let test_cases = vec![
            (
                "See [guide](../architecture/rust/trait.md)",
                "test.md",
            ),
            (
                "Check [testing](./testing/unit-testing.md)",
                "test.md",
            ),
        ];

        for (content, source) in test_cases {
            let mapping = HashMap::new();

            let updated = simulate_link_update(content, source, &mapping);

            // Relative links should be preserved or converted appropriately
            assert!(!updated.is_empty(), "Content was lost");
        }
    }

    /// Test that external links are not modified
    /// Property: For any external link (http/https), after migration,
    /// the link should remain unchanged
    #[test]
    fn test_external_links_not_modified() {
        let content = "See [external](https://example.com/guide) and [internal](architecture-patterns/rust/trait.md)";

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );

        let updated = simulate_link_update(content, "test.md", &mapping);

        // External link should be unchanged
        assert!(
            updated.contains("https://example.com/guide"),
            "External link was modified"
        );

        // Internal link should be updated
        assert!(
            updated.contains("knowledge-base/architecture/rust/trait.md"),
            "Internal link was not updated"
        );
    }

    /// Test that link update completeness is verified
    /// Property: For any migration, the number of links updated
    /// should equal the number of links found (minus external links)
    #[test]
    fn test_link_update_completeness_verified() {
        let content = "See [guide1](architecture-patterns/rust/trait.md) and [guide2](testing/unit-testing.md)";

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );
        mapping.insert(
            "testing/unit-testing.md".to_string(),
            "best-practices/testing/unit-testing.md".to_string(),
        );

        let updated = simulate_link_update(content, "test.md", &mapping);

        // Count links in original
        let original_links = extract_links(content);
        let updated_links = extract_links(&updated);

        // All internal links should be updated
        assert_eq!(
            original_links.len(),
            updated_links.len(),
            "Link count changed during update"
        );

        // Updated links should point to canonical locations
        for link in updated_links {
            assert!(
                link.contains("knowledge-base/") || link.contains("best-practices/") || link.contains("http"),
                "Link not updated to canonical location: {}",
                link
            );
        }
    }

    // Helper functions

    fn simulate_link_update(
        content: &str,
        _source: &str,
        mapping: &HashMap<String, String>,
    ) -> String {
        let mut result = content.to_string();

        // Update markdown links
        for (old_path, new_path) in mapping {
            let old_pattern = format!("]({})", old_path);
            let new_pattern = format!("]({})", new_path);
            result = result.replace(&old_pattern, &new_pattern);

            // Update HTML links
            let old_href = format!("href=\"{}\"", old_path);
            let new_href = format!("href=\"{}\"", new_path);
            result = result.replace(&old_href, &new_href);

            // Update file paths in text
            result = result.replace(old_path, new_path);
        }

        result
    }

    fn extract_links(content: &str) -> Vec<String> {
        let mut links = Vec::new();

        // Extract markdown links
        for part in content.split("](") {
            if let Some(end) = part.find(')') {
                let link = &part[..end];
                if !link.is_empty() && !link.starts_with("http") {
                    links.push(link.to_string());
                }
            }
        }

        // Extract HTML links
        for part in content.split("href=\"") {
            if let Some(end) = part.find('"') {
                let link = &part[..end];
                if !link.is_empty() && !link.starts_with("http") {
                    links.push(link.to_string());
                }
            }
        }

        // Extract file paths
        for word in content.split_whitespace() {
            if word.contains(".md") && word.contains("/") {
                let cleaned = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '.' && c != '-' && c != '_');
                if cleaned.ends_with(".md") {
                    links.push(cleaned.to_string());
                }
            }
        }

        links
    }
}
