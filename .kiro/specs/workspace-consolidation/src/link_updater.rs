// Link Updater: Updates internal links to point to new canonical locations
// Requirement 4.4: Update all internal links and references to point to new locations

use std::collections::HashMap;

/// Link type classification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkType {
    /// Markdown link: [text](path)
    MarkdownLink,
    /// Reference link: [text][ref]
    ReferenceLink,
    /// HTML link: <a href="path">
    HtmlLink,
    /// Code reference: path in code
    CodeReference,
    /// File path in text
    FilePath,
}

/// Link information
#[derive(Debug, Clone)]
pub struct Link {
    pub link_type: LinkType,
    pub source_path: String,
    pub target_path: String,
    pub line_number: usize,
    pub context: String, // The line containing the link
}

/// Link update result
#[derive(Debug, Clone)]
pub struct LinkUpdate {
    pub source_path: String,
    pub old_target: String,
    pub new_target: String,
    pub link_type: LinkType,
    pub line_number: usize,
    pub success: bool,
    pub error: Option<String>,
}

/// Link validation result
#[derive(Debug, Clone)]
pub struct LinkValidation {
    pub source_path: String,
    pub target_path: String,
    pub is_valid: bool,
    pub error: Option<String>,
}

/// Result of link updating operation
#[derive(Debug, Clone)]
pub struct LinkUpdateResult {
    pub files_processed: usize,
    pub links_found: usize,
    pub links_updated: usize,
    pub links_failed: usize,
    pub broken_links: Vec<LinkValidation>,
    pub updates: Vec<LinkUpdate>,
}

/// Link Updater: Updates internal links to new canonical locations
pub struct LinkUpdater;

impl LinkUpdater {
    /// Find all links in content
    pub fn find_links(content: &str, source_path: &str) -> Vec<Link> {
        let mut links = Vec::new();
        let mut found_paths_in_line = std::collections::HashSet::new();

        for (line_number, line) in content.lines().enumerate() {
            found_paths_in_line.clear();

            // Find markdown links: [text](path)
            if let Some(start) = line.find("](") {
                if let Some(end) = line[start + 2..].find(')') {
                    let target = &line[start + 2..start + 2 + end];
                    if !target.is_empty() && !target.starts_with("http") {
                        links.push(Link {
                            link_type: LinkType::MarkdownLink,
                            source_path: source_path.to_string(),
                            target_path: target.to_string(),
                            line_number,
                            context: line.to_string(),
                        });
                        found_paths_in_line.insert(target.to_string());
                    }
                }
            }

            // Find HTML links: href="path"
            if let Some(start) = line.find("href=\"") {
                if let Some(end) = line[start + 6..].find('"') {
                    let target = &line[start + 6..start + 6 + end];
                    if !target.is_empty() && !target.starts_with("http") {
                        links.push(Link {
                            link_type: LinkType::HtmlLink,
                            source_path: source_path.to_string(),
                            target_path: target.to_string(),
                            line_number,
                            context: line.to_string(),
                        });
                        found_paths_in_line.insert(target.to_string());
                    }
                }
            }

            // Find file paths in text (heuristic: paths with / and .md)
            // Only if we haven't already found them as markdown/html links
            if line.contains(".md") && line.contains("/") {
                // Extract potential file paths
                let parts: Vec<&str> = line.split_whitespace().collect();
                for part in parts {
                    if part.contains(".md") && part.contains("/") {
                        // Remove common punctuation
                        let cleaned = part.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '.' && c != '-' && c != '_');
                        // Only add if it's a valid path (no brackets or parentheses)
                        if cleaned.ends_with(".md") && !cleaned.contains('[') && !cleaned.contains(']') 
                            && !cleaned.contains('(') && !cleaned.contains(')') 
                            && !found_paths_in_line.contains(cleaned) {
                            links.push(Link {
                                link_type: LinkType::FilePath,
                                source_path: source_path.to_string(),
                                target_path: cleaned.to_string(),
                                line_number,
                                context: line.to_string(),
                            });
                            found_paths_in_line.insert(cleaned.to_string());
                        }
                    }
                }
            }
        }

        links
    }

    /// Update a single link based on file mapping
    pub fn update_link(
        link: &Link,
        file_mapping: &HashMap<String, String>, // old_path -> new_path
    ) -> LinkUpdate {
        let new_target = if let Some(mapped) = file_mapping.get(&link.target_path) {
            mapped.clone()
        } else {
            // Try to find a mapping for a parent directory
            for (old_path, new_path) in file_mapping {
                if link.target_path.starts_with(old_path) {
                    let relative = &link.target_path[old_path.len()..];
                    return LinkUpdate {
                        source_path: link.source_path.clone(),
                        old_target: link.target_path.clone(),
                        new_target: format!("{}{}", new_path, relative),
                        link_type: link.link_type,
                        line_number: link.line_number,
                        success: true,
                        error: None,
                    };
                }
            }

            // No mapping found
            return LinkUpdate {
                source_path: link.source_path.clone(),
                old_target: link.target_path.clone(),
                new_target: link.target_path.clone(),
                link_type: link.link_type,
                line_number: link.line_number,
                success: false,
                error: Some("No mapping found for target path".to_string()),
            };
        };

        LinkUpdate {
            source_path: link.source_path.clone(),
            old_target: link.target_path.clone(),
            new_target,
            link_type: link.link_type,
            line_number: link.line_number,
            success: true,
            error: None,
        }
    }

    /// Update all links in content
    pub fn update_links_in_content(
        content: &str,
        source_path: &str,
        file_mapping: &HashMap<String, String>,
    ) -> (String, Vec<LinkUpdate>) {
        let links = Self::find_links(content, source_path);
        let mut updated_content = content.to_string();
        let mut updates = Vec::new();

        for link in links {
            let update = Self::update_link(&link, file_mapping);

            if update.success && update.old_target != update.new_target {
                // Replace the link in content
                updated_content = Self::replace_link_in_content(
                    &updated_content,
                    &link,
                    &update.new_target,
                );
                updates.push(update);
            } else if !update.success {
                updates.push(update);
            }
        }

        (updated_content, updates)
    }

    /// Replace a link in content
    fn replace_link_in_content(
        content: &str,
        link: &Link,
        new_target: &str,
    ) -> String {
        match link.link_type {
            LinkType::MarkdownLink => {
                // Replace [text](old_path) with [text](new_path)
                let old_pattern = format!("]({})", link.target_path);
                let new_pattern = format!("]({})", new_target);
                content.replace(&old_pattern, &new_pattern)
            }
            LinkType::HtmlLink => {
                // Replace href="old_path" with href="new_path"
                let old_pattern = format!("href=\"{}\"", link.target_path);
                let new_pattern = format!("href=\"{}\"", new_target);
                content.replace(&old_pattern, &new_pattern)
            }
            LinkType::FilePath => {
                // Replace file path in text
                content.replace(&link.target_path, new_target)
            }
            _ => content.to_string(),
        }
    }

    /// Validate that all links point to valid files
    pub fn validate_links(
        links: &[Link],
        valid_files: &[String],
    ) -> Vec<LinkValidation> {
        links
            .iter()
            .map(|link| {
                let is_valid = valid_files.iter().any(|f| {
                    f == &link.target_path || f.ends_with(&format!("/{}", link.target_path))
                });

                LinkValidation {
                    source_path: link.source_path.clone(),
                    target_path: link.target_path.clone(),
                    is_valid,
                    error: if is_valid {
                        None
                    } else {
                        Some(format!("Target file not found: {}", link.target_path))
                    },
                }
            })
            .collect()
    }

    /// Find broken links (links that don't point to valid files)
    pub fn find_broken_links(
        links: &[Link],
        valid_files: &[String],
    ) -> Vec<LinkValidation> {
        Self::validate_links(links, valid_files)
            .into_iter()
            .filter(|v| !v.is_valid)
            .collect()
    }

    /// Update links in multiple files
    pub fn update_links_in_files(
        files: &[(String, String)], // (path, content)
        file_mapping: &HashMap<String, String>,
    ) -> LinkUpdateResult {
        let mut files_processed = 0;
        let mut links_found = 0;
        let mut links_updated = 0;
        let mut links_failed = 0;
        let mut broken_links = Vec::new();
        let mut updates = Vec::new();

        for (source_path, content) in files {
            files_processed += 1;

            let links = Self::find_links(content, source_path);
            links_found += links.len();

            let (_updated_content, link_updates) =
                Self::update_links_in_content(content, source_path, file_mapping);

            for update in link_updates {
                if update.success {
                    links_updated += 1;
                } else {
                    links_failed += 1;
                    broken_links.push(LinkValidation {
                        source_path: update.source_path.clone(),
                        target_path: update.old_target.clone(),
                        is_valid: false,
                        error: update.error.clone(),
                    });
                }
                updates.push(update);
            }
        }

        LinkUpdateResult {
            files_processed,
            links_found,
            links_updated,
            links_failed,
            broken_links,
            updates,
        }
    }

    /// Validate that all links are correct after update
    pub fn validate_all_links(
        files: &[(String, String)], // (path, content)
        valid_files: &[String],
    ) -> Vec<LinkValidation> {
        let mut validations = Vec::new();

        for (source_path, content) in files {
            let links = Self::find_links(content, source_path);
            let file_validations = Self::validate_links(&links, valid_files);
            validations.extend(file_validations);
        }

        validations
    }

    /// Generate a report of link updates
    pub fn generate_report(result: &LinkUpdateResult) -> String {
        format!(
            "Link Update Report:\n\
             Files processed: {}\n\
             Links found: {}\n\
             Links updated: {}\n\
             Links failed: {}\n\
             Broken links: {}\n",
            result.files_processed,
            result.links_found,
            result.links_updated,
            result.links_failed,
            result.broken_links.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_markdown_links() {
        let content = "See [this guide](architecture-patterns/rust/trait.md) for more info.";
        let links = LinkUpdater::find_links(content, "test.md");

        assert_eq!(links.len(), 1);
        assert_eq!(links[0].link_type, LinkType::MarkdownLink);
        assert_eq!(links[0].target_path, "architecture-patterns/rust/trait.md");
    }

    #[test]
    fn test_find_html_links() {
        let content = "See <a href=\"best-practices/testing.md\">this guide</a>";
        let links = LinkUpdater::find_links(content, "test.md");

        assert_eq!(links.len(), 1);
        assert_eq!(links[0].link_type, LinkType::HtmlLink);
        assert_eq!(links[0].target_path, "best-practices/testing.md");
    }

    #[test]
    fn test_find_file_paths() {
        let content = "Refer to knowledge-base/architecture/patterns.md for details.";
        let links = LinkUpdater::find_links(content, "test.md");

        assert!(links.iter().any(|l| l.target_path.contains("patterns.md")));
    }

    #[test]
    fn test_update_link() {
        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );

        let link = Link {
            link_type: LinkType::MarkdownLink,
            source_path: "test.md".to_string(),
            target_path: "architecture-patterns/rust/trait.md".to_string(),
            line_number: 0,
            context: "See [guide](architecture-patterns/rust/trait.md)".to_string(),
        };

        let update = LinkUpdater::update_link(&link, &mapping);

        assert!(update.success);
        assert_eq!(
            update.new_target,
            "knowledge-base/architecture/rust/trait.md"
        );
    }

    #[test]
    fn test_update_links_in_content() {
        let content = "See [guide](architecture-patterns/rust/trait.md) for info.";
        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );

        let (updated, updates) = LinkUpdater::update_links_in_content(content, "test.md", &mapping);

        assert!(updated.contains("knowledge-base/architecture/rust/trait.md"));
        assert_eq!(updates.len(), 1);
        assert!(updates[0].success);
    }

    #[test]
    fn test_validate_links() {
        let links = vec![Link {
            link_type: LinkType::MarkdownLink,
            source_path: "test.md".to_string(),
            target_path: "best-practices/testing.md".to_string(),
            line_number: 0,
            context: "".to_string(),
        }];

        let valid_files = vec!["best-practices/testing.md".to_string()];

        let validations = LinkUpdater::validate_links(&links, &valid_files);

        assert_eq!(validations.len(), 1);
        assert!(validations[0].is_valid);
    }

    #[test]
    fn test_find_broken_links() {
        let links = vec![Link {
            link_type: LinkType::MarkdownLink,
            source_path: "test.md".to_string(),
            target_path: "nonexistent/file.md".to_string(),
            line_number: 0,
            context: "".to_string(),
        }];

        let valid_files = vec!["best-practices/testing.md".to_string()];

        let broken = LinkUpdater::find_broken_links(&links, &valid_files);

        assert_eq!(broken.len(), 1);
        assert!(!broken[0].is_valid);
    }

    #[test]
    fn test_update_links_in_files() {
        let files = vec![(
            "test.md".to_string(),
            "See [guide](architecture-patterns/rust/trait.md)".to_string(),
        )];

        let mut mapping = HashMap::new();
        mapping.insert(
            "architecture-patterns/rust/trait.md".to_string(),
            "knowledge-base/architecture/rust/trait.md".to_string(),
        );

        let result = LinkUpdater::update_links_in_files(&files, &mapping);

        assert_eq!(result.files_processed, 1);
        assert!(result.links_found > 0);
        assert!(result.links_updated > 0);
    }

    #[test]
    fn test_generate_report() {
        let result = LinkUpdateResult {
            files_processed: 10,
            links_found: 50,
            links_updated: 45,
            links_failed: 5,
            broken_links: vec![],
            updates: vec![],
        };

        let report = LinkUpdater::generate_report(&result);

        assert!(report.contains("10"));
        assert!(report.contains("50"));
        assert!(report.contains("45"));
        assert!(report.contains("5"));
    }
}
