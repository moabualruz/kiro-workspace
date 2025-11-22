use std::collections::HashMap;

/// Represents a single extracted topic with metadata
#[derive(Debug, Clone)]
pub struct ExtractedTopic {
    pub name: String,
    pub category: String,
    pub source_files: Vec<String>,
    pub description: String,
    pub keywords: Vec<String>,
    pub related_topics: Vec<String>,
}

/// Represents the complete extracted topics documentation
#[derive(Debug, Clone)]
pub struct ExtractedTopicsDocumentation {
    pub topics: Vec<ExtractedTopic>,
    pub total_topics: usize,
    pub categories: HashMap<String, usize>,
    pub searchable_index: SearchableIndex,
}

/// Searchable index for topics
#[derive(Debug, Clone)]
pub struct SearchableIndex {
    pub by_name: HashMap<String, Vec<String>>,
    pub by_category: HashMap<String, Vec<String>>,
    pub by_keyword: HashMap<String, Vec<String>>,
}

/// Result of extracted topics documentation creation
#[derive(Debug, Clone)]
pub struct ExtractedTopicsDocumentationResult {
    pub success: bool,
    pub documentation: Option<ExtractedTopicsDocumentation>,
    pub total_topics_documented: usize,
    pub categories_covered: usize,
    pub errors: Vec<String>,
}

/// Documenter for extracted topics
pub struct ExtractedTopicsDocumenter;

impl ExtractedTopicsDocumenter {
    /// Creates documentation for all extracted topics
    pub fn create_documentation(
        topics: Vec<ExtractedTopic>,
    ) -> ExtractedTopicsDocumentationResult {
        if topics.is_empty() {
            return ExtractedTopicsDocumentationResult {
                success: false,
                documentation: None,
                total_topics_documented: 0,
                categories_covered: 0,
                errors: vec!["No topics provided".to_string()],
            };
        }

        // Build category index
        let mut categories: HashMap<String, usize> = HashMap::new();
        for topic in &topics {
            *categories.entry(topic.category.clone()).or_insert(0) += 1;
        }

        // Build searchable index
        let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
        let mut by_category: HashMap<String, Vec<String>> = HashMap::new();
        let mut by_keyword: HashMap<String, Vec<String>> = HashMap::new();

        for topic in &topics {
            // Index by name
            by_name
                .entry(topic.name.clone())
                .or_insert_with(Vec::new)
                .push(topic.name.clone());

            // Index by category
            by_category
                .entry(topic.category.clone())
                .or_insert_with(Vec::new)
                .push(topic.name.clone());

            // Index by keywords
            for keyword in &topic.keywords {
                by_keyword
                    .entry(keyword.clone())
                    .or_insert_with(Vec::new)
                    .push(topic.name.clone());
            }
        }

        let searchable_index = SearchableIndex {
            by_name,
            by_category,
            by_keyword,
        };

        let total_topics = topics.len();
        let categories_count = categories.len();
        let documentation = ExtractedTopicsDocumentation {
            total_topics,
            categories: categories.clone(),
            topics,
            searchable_index,
        };

        ExtractedTopicsDocumentationResult {
            success: true,
            documentation: Some(documentation),
            total_topics_documented: total_topics,
            categories_covered: categories_count,
            errors: vec![],
        }
    }

    /// Generates markdown documentation for extracted topics
    pub fn generate_markdown(documentation: &ExtractedTopicsDocumentation) -> String {
        let mut markdown = String::new();

        markdown.push_str("# Extracted Topics Documentation\n\n");
        markdown.push_str(&format!(
            "**Total Topics**: {}\n",
            documentation.total_topics
        ));
        markdown.push_str(&format!(
            "**Categories**: {}\n\n",
            documentation.categories.len()
        ));

        // Category summary
        markdown.push_str("## Category Summary\n\n");
        for (category, count) in &documentation.categories {
            markdown.push_str(&format!("- **{}**: {} topics\n", category, count));
        }
        markdown.push_str("\n");

        // Topics by category
        markdown.push_str("## Topics by Category\n\n");
        let mut sorted_categories: Vec<_> = documentation.categories.keys().collect();
        sorted_categories.sort();

        for category in sorted_categories {
            markdown.push_str(&format!("### {}\n\n", category));

            let topics_in_category: Vec<_> = documentation
                .topics
                .iter()
                .filter(|t| &t.category == category)
                .collect();

            for topic in topics_in_category {
                markdown.push_str(&format!("#### {}\n\n", topic.name));
                markdown.push_str(&format!("**Description**: {}\n\n", topic.description));

                if !topic.source_files.is_empty() {
                    markdown.push_str("**Source Files**:\n");
                    for file in &topic.source_files {
                        markdown.push_str(&format!("- {}\n", file));
                    }
                    markdown.push_str("\n");
                }

                if !topic.keywords.is_empty() {
                    markdown.push_str("**Keywords**: ");
                    markdown.push_str(&topic.keywords.join(", "));
                    markdown.push_str("\n\n");
                }

                if !topic.related_topics.is_empty() {
                    markdown.push_str("**Related Topics**: ");
                    markdown.push_str(&topic.related_topics.join(", "));
                    markdown.push_str("\n\n");
                }
            }
        }

        // Searchable index
        markdown.push_str("## Searchable Index\n\n");
        markdown.push_str("### By Name\n\n");
        let mut names: Vec<_> = documentation.searchable_index.by_name.keys().collect();
        names.sort();
        for name in names {
            markdown.push_str(&format!("- {}\n", name));
        }

        markdown.push_str("\n### By Keyword\n\n");
        let mut keywords: Vec<_> = documentation.searchable_index.by_keyword.keys().collect();
        keywords.sort();
        for keyword in keywords {
            markdown.push_str(&format!("- {}\n", keyword));
        }

        markdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_documentation_with_topics() {
        let topics = vec![
            ExtractedTopic {
                name: "Rust Traits".to_string(),
                category: "Architecture".to_string(),
                source_files: vec!["architecture-patterns/rust/trait-based-polymorphism.md".to_string()],
                description: "Guide to trait-based polymorphism in Rust".to_string(),
                keywords: vec!["Rust".to_string(), "Traits".to_string(), "Polymorphism".to_string()],
                related_topics: vec!["Generics".to_string()],
            },
            ExtractedTopic {
                name: "Testing Strategies".to_string(),
                category: "Best Practices".to_string(),
                source_files: vec!["testing/rust/unit-testing.md".to_string()],
                description: "Best practices for testing in Rust".to_string(),
                keywords: vec!["Testing".to_string(), "Unit Tests".to_string()],
                related_topics: vec![],
            },
        ];

        let result = ExtractedTopicsDocumenter::create_documentation(topics);

        assert!(result.success);
        assert_eq!(result.total_topics_documented, 2);
        assert_eq!(result.categories_covered, 2);
        assert!(result.documentation.is_some());

        let doc = result.documentation.unwrap();
        assert_eq!(doc.total_topics, 2);
        assert_eq!(doc.categories.len(), 2);
    }

    #[test]
    fn test_create_documentation_empty_topics() {
        let result = ExtractedTopicsDocumenter::create_documentation(vec![]);

        assert!(!result.success);
        assert_eq!(result.total_topics_documented, 0);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_searchable_index_by_category() {
        let topics = vec![
            ExtractedTopic {
                name: "Topic A".to_string(),
                category: "Architecture".to_string(),
                source_files: vec![],
                description: "Description A".to_string(),
                keywords: vec![],
                related_topics: vec![],
            },
            ExtractedTopic {
                name: "Topic B".to_string(),
                category: "Architecture".to_string(),
                source_files: vec![],
                description: "Description B".to_string(),
                keywords: vec![],
                related_topics: vec![],
            },
        ];

        let result = ExtractedTopicsDocumenter::create_documentation(topics);
        let doc = result.documentation.unwrap();

        let arch_topics = doc.searchable_index.by_category.get("Architecture").unwrap();
        assert_eq!(arch_topics.len(), 2);
    }

    #[test]
    fn test_markdown_generation() {
        let topics = vec![
            ExtractedTopic {
                name: "Rust Traits".to_string(),
                category: "Architecture".to_string(),
                source_files: vec!["file1.md".to_string()],
                description: "Guide to traits".to_string(),
                keywords: vec!["Rust".to_string()],
                related_topics: vec![],
            },
        ];

        let result = ExtractedTopicsDocumenter::create_documentation(topics);
        let doc = result.documentation.unwrap();
        let markdown = ExtractedTopicsDocumenter::generate_markdown(&doc);

        assert!(markdown.contains("# Extracted Topics Documentation"));
        assert!(markdown.contains("Rust Traits"));
        assert!(markdown.contains("Architecture"));
        assert!(markdown.contains("Guide to traits"));
    }
}
