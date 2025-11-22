use std::collections::HashMap;

/// Represents a deleted folder record
#[derive(Debug, Clone)]
pub struct DeletedFolderRecord {
    pub folder_path: String,
    pub content_merged_to: Vec<String>,
    pub files_count: usize,
    pub consolidation_summary: String,
    pub reason_for_deletion: String,
}

/// Represents the complete deleted folders documentation
#[derive(Debug, Clone)]
pub struct DeletedFoldersDocumentation {
    pub deleted_folders: Vec<DeletedFolderRecord>,
    pub total_folders_deleted: usize,
    pub total_files_consolidated: usize,
    pub consolidation_summary: ConsolidationSummary,
}

/// Summary of consolidation
#[derive(Debug, Clone)]
pub struct ConsolidationSummary {
    pub folders_by_reason: HashMap<String, usize>,
    pub destination_folders: HashMap<String, usize>,
    pub total_content_items: usize,
}

/// Result of deleted folders documentation creation
#[derive(Debug, Clone)]
pub struct DeletedFoldersDocumentationResult {
    pub success: bool,
    pub documentation: Option<DeletedFoldersDocumentation>,
    pub total_folders_documented: usize,
    pub total_files_consolidated: usize,
    pub errors: Vec<String>,
}

/// Documenter for deleted folders
pub struct DeletedFoldersDocumenter;

impl DeletedFoldersDocumenter {
    /// Creates documentation for all deleted folders
    pub fn create_documentation(
        deleted_folders: Vec<DeletedFolderRecord>,
    ) -> DeletedFoldersDocumentationResult {
        if deleted_folders.is_empty() {
            return DeletedFoldersDocumentationResult {
                success: false,
                documentation: None,
                total_folders_documented: 0,
                total_files_consolidated: 0,
                errors: vec!["No deleted folders provided".to_string()],
            };
        }

        // Calculate statistics
        let total_files_consolidated: usize = deleted_folders.iter().map(|f| f.files_count).sum();

        // Build consolidation summary
        let mut folders_by_reason: HashMap<String, usize> = HashMap::new();
        let mut destination_folders: HashMap<String, usize> = HashMap::new();
        let mut total_content_items = 0;

        for folder in &deleted_folders {
            *folders_by_reason
                .entry(folder.reason_for_deletion.clone())
                .or_insert(0) += 1;

            for destination in &folder.content_merged_to {
                *destination_folders.entry(destination.clone()).or_insert(0) += 1;
            }

            total_content_items += folder.content_merged_to.len();
        }

        let consolidation_summary = ConsolidationSummary {
            folders_by_reason,
            destination_folders,
            total_content_items,
        };

        let total_folders = deleted_folders.len();
        let documentation = DeletedFoldersDocumentation {
            total_folders_deleted: total_folders,
            total_files_consolidated,
            deleted_folders,
            consolidation_summary,
        };

        DeletedFoldersDocumentationResult {
            success: true,
            documentation: Some(documentation),
            total_folders_documented: total_folders,
            total_files_consolidated,
            errors: vec![],
        }
    }

    /// Generates markdown documentation for deleted folders
    pub fn generate_markdown(documentation: &DeletedFoldersDocumentation) -> String {
        let mut markdown = String::new();

        markdown.push_str("# Deleted Folders Documentation\n\n");
        markdown.push_str(&format!(
            "**Total Folders Deleted**: {}\n",
            documentation.total_folders_deleted
        ));
        markdown.push_str(&format!(
            "**Total Files Consolidated**: {}\n\n",
            documentation.total_files_consolidated
        ));

        // Consolidation summary
        markdown.push_str("## Consolidation Summary\n\n");
        markdown.push_str("### Folders by Reason for Deletion\n\n");
        let mut sorted_reasons: Vec<_> = documentation
            .consolidation_summary
            .folders_by_reason
            .iter()
            .collect();
        sorted_reasons.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (reason, count) in sorted_reasons {
            markdown.push_str(&format!("- **{}**: {} folders\n", reason, count));
        }
        markdown.push_str("\n");

        markdown.push_str("### Content Merged to Destinations\n\n");
        let mut sorted_destinations: Vec<_> = documentation
            .consolidation_summary
            .destination_folders
            .iter()
            .collect();
        sorted_destinations.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (destination, count) in sorted_destinations {
            markdown.push_str(&format!("- **{}**: {} items\n", destination, count));
        }
        markdown.push_str("\n");

        // Detailed deleted folders
        markdown.push_str("## Detailed Deleted Folders\n\n");
        for folder in &documentation.deleted_folders {
            markdown.push_str(&format!("### {}\n\n", folder.folder_path));
            markdown.push_str(&format!("**Files Count**: {}\n", folder.files_count));
            markdown.push_str(&format!(
                "**Reason for Deletion**: {}\n",
                folder.reason_for_deletion
            ));
            markdown.push_str(&format!(
                "**Consolidation Summary**: {}\n\n",
                folder.consolidation_summary
            ));

            if !folder.content_merged_to.is_empty() {
                markdown.push_str("**Content Merged To**:\n");
                for destination in &folder.content_merged_to {
                    markdown.push_str(&format!("- {}\n", destination));
                }
                markdown.push_str("\n");
            }
        }

        markdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_documentation_with_deleted_folders() {
        let deleted_folders = vec![
            DeletedFolderRecord {
                folder_path: "architecture-patterns/".to_string(),
                content_merged_to: vec![
                    "knowledge-base/architecture/".to_string(),
                    "best-practices/architecture/".to_string(),
                ],
                files_count: 15,
                consolidation_summary: "Architecture guides consolidated".to_string(),
                reason_for_deletion: "Temporary folder, content migrated".to_string(),
            },
        ];

        let result = DeletedFoldersDocumenter::create_documentation(deleted_folders);

        assert!(result.success);
        assert_eq!(result.total_folders_documented, 1);
        assert_eq!(result.total_files_consolidated, 15);
        assert!(result.documentation.is_some());
    }

    #[test]
    fn test_create_documentation_empty_folders() {
        let result = DeletedFoldersDocumenter::create_documentation(vec![]);

        assert!(!result.success);
        assert_eq!(result.total_folders_documented, 0);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_consolidation_summary_by_reason() {
        let deleted_folders = vec![
            DeletedFolderRecord {
                folder_path: "folder1/".to_string(),
                content_merged_to: vec!["dest1/".to_string()],
                files_count: 5,
                consolidation_summary: "Summary".to_string(),
                reason_for_deletion: "Temporary".to_string(),
            },
            DeletedFolderRecord {
                folder_path: "folder2/".to_string(),
                content_merged_to: vec!["dest2/".to_string()],
                files_count: 3,
                consolidation_summary: "Summary".to_string(),
                reason_for_deletion: "Temporary".to_string(),
            },
        ];

        let result = DeletedFoldersDocumenter::create_documentation(deleted_folders);
        let doc = result.documentation.unwrap();

        let temp_count = doc
            .consolidation_summary
            .folders_by_reason
            .get("Temporary")
            .unwrap();
        assert_eq!(*temp_count, 2);
    }

    #[test]
    fn test_markdown_generation() {
        let deleted_folders = vec![
            DeletedFolderRecord {
                folder_path: "old-folder/".to_string(),
                content_merged_to: vec!["new-location/".to_string()],
                files_count: 10,
                consolidation_summary: "Consolidated".to_string(),
                reason_for_deletion: "Temporary".to_string(),
            },
        ];

        let result = DeletedFoldersDocumenter::create_documentation(deleted_folders);
        let doc = result.documentation.unwrap();
        let markdown = DeletedFoldersDocumenter::generate_markdown(&doc);

        assert!(markdown.contains("# Deleted Folders Documentation"));
        assert!(markdown.contains("old-folder/"));
        assert!(markdown.contains("new-location/"));
        assert!(markdown.contains("10"));
    }
}
