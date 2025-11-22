use std::collections::HashMap;

/// Represents a single file migration record
#[derive(Debug, Clone)]
pub struct FileMigrationRecord {
    pub source_location: String,
    pub destination_location: String,
    pub merge_strategy: String,
    pub consolidation_decision: String,
    pub content_type: String,
    pub status: String,
}

/// Represents the complete file mapping documentation
#[derive(Debug, Clone)]
pub struct FileMappingDocumentation {
    pub migrations: Vec<FileMigrationRecord>,
    pub total_files_migrated: usize,
    pub migration_summary: MigrationSummary,
    pub consolidation_decisions: ConsolidationDecisions,
}

/// Summary of migration statistics
#[derive(Debug, Clone)]
pub struct MigrationSummary {
    pub by_content_type: HashMap<String, usize>,
    pub by_merge_strategy: HashMap<String, usize>,
    pub by_destination: HashMap<String, usize>,
    pub successful_migrations: usize,
    pub failed_migrations: usize,
}

/// Consolidation decisions made during migration
#[derive(Debug, Clone)]
pub struct ConsolidationDecisions {
    pub decisions: Vec<ConsolidationDecision>,
    pub decision_categories: HashMap<String, usize>,
}

/// A single consolidation decision
#[derive(Debug, Clone)]
pub struct ConsolidationDecision {
    pub source_files: Vec<String>,
    pub destination: String,
    pub decision_type: String,
    pub rationale: String,
    pub alternatives_considered: Vec<String>,
}

/// Result of file mapping documentation creation
#[derive(Debug, Clone)]
pub struct FileMappingDocumentationResult {
    pub success: bool,
    pub documentation: Option<FileMappingDocumentation>,
    pub total_files_documented: usize,
    pub errors: Vec<String>,
}

/// Documenter for file mappings
pub struct FileMappingDocumenter;

impl FileMappingDocumenter {
    /// Creates documentation for all file migrations
    pub fn create_documentation(
        migrations: Vec<FileMigrationRecord>,
        decisions: Vec<ConsolidationDecision>,
    ) -> FileMappingDocumentationResult {
        if migrations.is_empty() {
            return FileMappingDocumentationResult {
                success: false,
                documentation: None,
                total_files_documented: 0,
                errors: vec!["No migrations provided".to_string()],
            };
        }

        // Build migration summary
        let mut by_content_type: HashMap<String, usize> = HashMap::new();
        let mut by_merge_strategy: HashMap<String, usize> = HashMap::new();
        let mut by_destination: HashMap<String, usize> = HashMap::new();
        let mut successful_migrations = 0;
        let mut failed_migrations = 0;

        for migration in &migrations {
            *by_content_type
                .entry(migration.content_type.clone())
                .or_insert(0) += 1;
            *by_merge_strategy
                .entry(migration.merge_strategy.clone())
                .or_insert(0) += 1;
            *by_destination
                .entry(migration.destination_location.clone())
                .or_insert(0) += 1;

            if migration.status == "completed" {
                successful_migrations += 1;
            } else {
                failed_migrations += 1;
            }
        }

        let migration_summary = MigrationSummary {
            by_content_type,
            by_merge_strategy,
            by_destination,
            successful_migrations,
            failed_migrations,
        };

        // Build consolidation decisions summary
        let mut decision_categories: HashMap<String, usize> = HashMap::new();
        for decision in &decisions {
            *decision_categories
                .entry(decision.decision_type.clone())
                .or_insert(0) += 1;
        }

        let consolidation_decisions = ConsolidationDecisions {
            decisions,
            decision_categories,
        };

        let total_files = migrations.len();
        let documentation = FileMappingDocumentation {
            total_files_migrated: total_files,
            migrations,
            migration_summary,
            consolidation_decisions,
        };

        FileMappingDocumentationResult {
            success: true,
            documentation: Some(documentation),
            total_files_documented: total_files,
            errors: vec![],
        }
    }

    /// Generates markdown documentation for file mappings
    pub fn generate_markdown(documentation: &FileMappingDocumentation) -> String {
        let mut markdown = String::new();

        markdown.push_str("# File Mapping Documentation\n\n");
        markdown.push_str(&format!(
            "**Total Files Migrated**: {}\n",
            documentation.total_files_migrated
        ));
        markdown.push_str(&format!(
            "**Successful Migrations**: {}\n",
            documentation.migration_summary.successful_migrations
        ));
        markdown.push_str(&format!(
            "**Failed Migrations**: {}\n\n",
            documentation.migration_summary.failed_migrations
        ));

        // Migration summary by content type
        markdown.push_str("## Migration Summary by Content Type\n\n");
        let mut sorted_types: Vec<_> = documentation
            .migration_summary
            .by_content_type
            .iter()
            .collect();
        sorted_types.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (content_type, count) in sorted_types {
            markdown.push_str(&format!("- **{}**: {} files\n", content_type, count));
        }
        markdown.push_str("\n");

        // Migration summary by merge strategy
        markdown.push_str("## Migration Summary by Merge Strategy\n\n");
        let mut sorted_strategies: Vec<_> = documentation
            .migration_summary
            .by_merge_strategy
            .iter()
            .collect();
        sorted_strategies.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (strategy, count) in sorted_strategies {
            markdown.push_str(&format!("- **{}**: {} files\n", strategy, count));
        }
        markdown.push_str("\n");

        // Migration summary by destination
        markdown.push_str("## Migration Summary by Destination\n\n");
        let mut sorted_destinations: Vec<_> = documentation
            .migration_summary
            .by_destination
            .iter()
            .collect();
        sorted_destinations.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));
        for (destination, count) in sorted_destinations {
            markdown.push_str(&format!("- **{}**: {} files\n", destination, count));
        }
        markdown.push_str("\n");

        // Detailed migrations
        markdown.push_str("## Detailed File Migrations\n\n");
        for migration in &documentation.migrations {
            markdown.push_str(&format!("### {}\n\n", migration.source_location));
            markdown.push_str(&format!(
                "**Destination**: {}\n",
                migration.destination_location
            ));
            markdown.push_str(&format!("**Content Type**: {}\n", migration.content_type));
            markdown.push_str(&format!("**Merge Strategy**: {}\n", migration.merge_strategy));
            markdown.push_str(&format!("**Status**: {}\n", migration.status));
            markdown.push_str(&format!(
                "**Decision**: {}\n\n",
                migration.consolidation_decision
            ));
        }

        // Consolidation decisions
        markdown.push_str("## Consolidation Decisions\n\n");
        for decision in &documentation.consolidation_decisions.decisions {
            markdown.push_str(&format!("### {}\n\n", decision.decision_type));
            markdown.push_str(&format!("**Destination**: {}\n", decision.destination));
            markdown.push_str(&format!("**Rationale**: {}\n\n", decision.rationale));

            if !decision.source_files.is_empty() {
                markdown.push_str("**Source Files**:\n");
                for file in &decision.source_files {
                    markdown.push_str(&format!("- {}\n", file));
                }
                markdown.push_str("\n");
            }

            if !decision.alternatives_considered.is_empty() {
                markdown.push_str("**Alternatives Considered**:\n");
                for alt in &decision.alternatives_considered {
                    markdown.push_str(&format!("- {}\n", alt));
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
    fn test_create_documentation_with_migrations() {
        let migrations = vec![
            FileMigrationRecord {
                source_location: "architecture-patterns/rust/traits.md".to_string(),
                destination_location: "knowledge-base/architecture/rust/traits.md".to_string(),
                merge_strategy: "keep-primary".to_string(),
                consolidation_decision: "Moved to canonical location".to_string(),
                content_type: "architecture-guide".to_string(),
                status: "completed".to_string(),
            },
        ];

        let result = FileMappingDocumenter::create_documentation(migrations, vec![]);

        assert!(result.success);
        assert_eq!(result.total_files_documented, 1);
        assert!(result.documentation.is_some());
    }

    #[test]
    fn test_create_documentation_empty_migrations() {
        let result = FileMappingDocumenter::create_documentation(vec![], vec![]);

        assert!(!result.success);
        assert_eq!(result.total_files_documented, 0);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_migration_summary_by_content_type() {
        let migrations = vec![
            FileMigrationRecord {
                source_location: "file1.md".to_string(),
                destination_location: "dest1.md".to_string(),
                merge_strategy: "keep".to_string(),
                consolidation_decision: "Decision".to_string(),
                content_type: "architecture".to_string(),
                status: "completed".to_string(),
            },
            FileMigrationRecord {
                source_location: "file2.md".to_string(),
                destination_location: "dest2.md".to_string(),
                merge_strategy: "keep".to_string(),
                consolidation_decision: "Decision".to_string(),
                content_type: "architecture".to_string(),
                status: "completed".to_string(),
            },
        ];

        let result = FileMappingDocumenter::create_documentation(migrations, vec![]);
        let doc = result.documentation.unwrap();

        let arch_count = doc.migration_summary.by_content_type.get("architecture").unwrap();
        assert_eq!(*arch_count, 2);
    }

    #[test]
    fn test_markdown_generation() {
        let migrations = vec![
            FileMigrationRecord {
                source_location: "source.md".to_string(),
                destination_location: "dest.md".to_string(),
                merge_strategy: "keep".to_string(),
                consolidation_decision: "Moved".to_string(),
                content_type: "guide".to_string(),
                status: "completed".to_string(),
            },
        ];

        let result = FileMappingDocumenter::create_documentation(migrations, vec![]);
        let doc = result.documentation.unwrap();
        let markdown = FileMappingDocumenter::generate_markdown(&doc);

        assert!(markdown.contains("# File Mapping Documentation"));
        assert!(markdown.contains("source.md"));
        assert!(markdown.contains("dest.md"));
    }
}
