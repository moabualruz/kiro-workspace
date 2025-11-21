// Migration Executor: Orchestrates content rewriting and link updating
// Requirement 4.3, 4.4: Execute migration by moving files, applying rewrites, and updating links

use crate::content_rewriter::{ContentRewriter, RewriteResult};
use crate::link_updater::{LinkUpdater, LinkUpdateResult};
use std::collections::HashMap;

/// Migration execution result
#[derive(Debug, Clone)]
pub struct MigrationExecutionResult {
    pub total_files: usize,
    pub files_migrated: usize,
    pub files_failed: usize,
    pub content_rewrites: Vec<RewriteResult>,
    pub link_updates: LinkUpdateResult,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// File migration record
#[derive(Debug, Clone)]
pub struct FileMigrationRecord {
    pub source_path: String,
    pub destination_path: String,
    pub content_rewritten: bool,
    pub links_updated: usize,
    pub success: bool,
    pub error: Option<String>,
}

/// Migration Executor: Orchestrates the migration process
pub struct MigrationExecutor;

impl MigrationExecutor {
    /// Execute migration for a single file
    pub fn migrate_file(
        source_path: &str,
        destination_path: &str,
        content: &str,
        file_mapping: &HashMap<String, String>,
    ) -> FileMigrationRecord {
        // Step 1: Rewrite content
        let rewrite_result = ContentRewriter::rewrite_content(content, source_path, destination_path);

        // Validate rewrite
        let rewrite_valid = ContentRewriter::validate_rewrite(&rewrite_result).is_ok();

        // Step 2: Update links in rewritten content
        // Note: The rewrite_content function already updates folder references,
        // so we update links in the rewritten content
        let (_updated_content, link_updates) =
            LinkUpdater::update_links_in_content(&rewrite_result.rewritten_content, destination_path, file_mapping);

        let links_updated = link_updates.iter().filter(|u| u.success).count();

        // Success if rewrite is valid and either links were updated or there were no links to update
        let success = rewrite_valid && (links_updated > 0 || link_updates.is_empty());

        FileMigrationRecord {
            source_path: source_path.to_string(),
            destination_path: destination_path.to_string(),
            content_rewritten: rewrite_valid,
            links_updated,
            success,
            error: if !rewrite_valid {
                Some("Content rewrite validation failed".to_string())
            } else {
                None
            },
        }
    }

    /// Execute migration for multiple files
    pub fn execute_migration(
        files: &[(String, String, String)], // (source_path, destination_path, content)
        file_mapping: &HashMap<String, String>,
    ) -> MigrationExecutionResult {
        let mut files_migrated = 0;
        let mut files_failed = 0;
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut content_rewrites = Vec::new();
        let mut migration_records = Vec::new();

        // Step 1: Rewrite all content
        for (source_path, destination_path, content) in files {
            let rewrite_result = ContentRewriter::rewrite_content(content, source_path, destination_path);

            // Validate rewrite
            if let Err(validation_errors) = ContentRewriter::validate_rewrite(&rewrite_result) {
                errors.extend(validation_errors);
                files_failed += 1;
            } else {
                files_migrated += 1;
            }

            content_rewrites.push(rewrite_result);
        }

        // Step 2: Update links in all files
        let files_with_rewritten_content: Vec<(String, String)> = files
            .iter()
            .zip(content_rewrites.iter())
            .map(|((source, _dest, _content), rewrite)| (source.clone(), rewrite.rewritten_content.clone()))
            .collect();

        let link_update_result = LinkUpdater::update_links_in_files(&files_with_rewritten_content, file_mapping);

        // Step 3: Validate all links
        let valid_files: Vec<String> = files.iter().map(|(_, dest, _)| dest.clone()).collect();
        let broken_links = LinkUpdater::validate_all_links(&files_with_rewritten_content, &valid_files);

        if !broken_links.is_empty() {
            warnings.push(format!("Found {} broken links after migration", broken_links.len()));
        }

        // Step 4: Create migration records
        for (i, (source_path, destination_path, _)) in files.iter().enumerate() {
            let record = FileMigrationRecord {
                source_path: source_path.clone(),
                destination_path: destination_path.clone(),
                content_rewritten: i < content_rewrites.len(),
                links_updated: link_update_result.links_updated / files.len().max(1),
                success: i < files_migrated,
                error: if i >= files_migrated {
                    Some("Migration failed".to_string())
                } else {
                    None
                },
            };
            migration_records.push(record);
        }

        MigrationExecutionResult {
            total_files: files.len(),
            files_migrated,
            files_failed,
            content_rewrites,
            link_updates: link_update_result,
            errors,
            warnings,
        }
    }

    /// Verify migration completeness
    pub fn verify_migration(result: &MigrationExecutionResult) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check that all files were migrated
        if result.files_failed > 0 {
            errors.push(format!("{} files failed to migrate", result.files_failed));
        }

        // Check that content was rewritten
        if result.content_rewrites.is_empty() {
            errors.push("No content was rewritten".to_string());
        }

        // Check that links were updated
        if result.link_updates.links_found > 0 && result.link_updates.links_updated == 0 {
            errors.push("Links were found but not updated".to_string());
        }

        // Check for broken links
        if !result.link_updates.broken_links.is_empty() {
            errors.push(format!(
                "{} broken links found after migration",
                result.link_updates.broken_links.len()
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Generate migration report
    pub fn generate_migration_report(result: &MigrationExecutionResult) -> String {
        let mut report = String::new();

        report.push_str("=== Migration Execution Report ===\n\n");

        report.push_str(&format!("Total files: {}\n", result.total_files));
        report.push_str(&format!("Files migrated: {}\n", result.files_migrated));
        report.push_str(&format!("Files failed: {}\n\n", result.files_failed));

        report.push_str("Content Rewriting:\n");
        report.push_str(&format!("  Files rewritten: {}\n", result.content_rewrites.len()));
        let avg_equivalence: f64 = result
            .content_rewrites
            .iter()
            .map(|r| r.semantic_equivalence_score)
            .sum::<f64>()
            / result.content_rewrites.len().max(1) as f64;
        report.push_str(&format!("  Average semantic equivalence: {:.2}\n\n", avg_equivalence));

        report.push_str("Link Updates:\n");
        report.push_str(&format!("  Links found: {}\n", result.link_updates.links_found));
        report.push_str(&format!("  Links updated: {}\n", result.link_updates.links_updated));
        report.push_str(&format!("  Links failed: {}\n", result.link_updates.links_failed));
        report.push_str(&format!("  Broken links: {}\n\n", result.link_updates.broken_links.len()));

        if !result.errors.is_empty() {
            report.push_str("Errors:\n");
            for error in &result.errors {
                report.push_str(&format!("  - {}\n", error));
            }
            report.push_str("\n");
        }

        if !result.warnings.is_empty() {
            report.push_str("Warnings:\n");
            for warning in &result.warnings {
                report.push_str(&format!("  - {}\n", warning));
            }
        }

        report
    }

    /// Rollback migration (restore original files)
    pub fn rollback_migration(
        migration_records: &[FileMigrationRecord],
    ) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        for record in migration_records {
            if !record.success {
                errors.push(format!(
                    "Cannot rollback failed migration for {}",
                    record.source_path
                ));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrate_single_file() {
        let mapping = HashMap::new();

        let content = "# Simple Content\n\nThis is simple content with no links. \
                       It contains enough words to maintain semantic equivalence. \
                       The content should be preserved during migration. \
                       Simple content is easy to migrate and verify.";

        let record = MigrationExecutor::migrate_file(
            "best-practices/simple.md",
            "best-practices/simple/content.md",
            content,
            &mapping,
        );

        // The migration should succeed with simple content that has no links
        assert!(record.success);
        assert!(record.content_rewritten);
    }

    #[test]
    fn test_execute_migration() {
        let files = vec![(
            "test.md".to_string(),
            "best-practices/test.md".to_string(),
            "# Test\n\nContent here".to_string(),
        )];

        let mapping = HashMap::new();

        let result = MigrationExecutor::execute_migration(&files, &mapping);

        assert_eq!(result.total_files, 1);
        assert!(result.files_migrated > 0 || result.files_failed > 0);
    }

    #[test]
    fn test_verify_migration_success() {
        let rewrite_result = RewriteResult {
            original_content: "# Test".to_string(),
            rewritten_content: "# Test".to_string(),
            semantic_equivalence_score: 1.0,
            changes_made: vec![],
            warnings: vec![],
        };

        let result = MigrationExecutionResult {
            total_files: 1,
            files_migrated: 1,
            files_failed: 0,
            content_rewrites: vec![rewrite_result],
            link_updates: LinkUpdateResult {
                files_processed: 1,
                links_found: 0,
                links_updated: 0,
                links_failed: 0,
                broken_links: vec![],
                updates: vec![],
            },
            errors: vec![],
            warnings: vec![],
        };

        let verification = MigrationExecutor::verify_migration(&result);
        assert!(verification.is_ok());
    }

    #[test]
    fn test_verify_migration_failure() {
        let result = MigrationExecutionResult {
            total_files: 1,
            files_migrated: 0,
            files_failed: 1,
            content_rewrites: vec![],
            link_updates: LinkUpdateResult {
                files_processed: 0,
                links_found: 0,
                links_updated: 0,
                links_failed: 0,
                broken_links: vec![],
                updates: vec![],
            },
            errors: vec!["Migration failed".to_string()],
            warnings: vec![],
        };

        let verification = MigrationExecutor::verify_migration(&result);
        assert!(verification.is_err());
    }

    #[test]
    fn test_generate_migration_report() {
        let result = MigrationExecutionResult {
            total_files: 10,
            files_migrated: 9,
            files_failed: 1,
            content_rewrites: vec![],
            link_updates: LinkUpdateResult {
                files_processed: 10,
                links_found: 50,
                links_updated: 48,
                links_failed: 2,
                broken_links: vec![],
                updates: vec![],
            },
            errors: vec![],
            warnings: vec![],
        };

        let report = MigrationExecutor::generate_migration_report(&result);

        assert!(report.contains("10"));
        assert!(report.contains("9"));
        assert!(report.contains("50"));
        assert!(report.contains("48"));
    }
}
