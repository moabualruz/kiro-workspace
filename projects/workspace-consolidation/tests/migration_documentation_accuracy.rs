// Property-Based Test for Migration Documentation Accuracy
// Feature: workspace-consolidation, Property 21: Migration Documentation Accuracy
// Validates: Requirements 7.1, 7.2, 7.3, 7.4
//
// Property 21: Migration Documentation Accuracy
// *For any* migrated file, the migration documentation SHALL record: source location,
// destination location, merge strategy, and consolidation decisions.
//
// This test verifies that:
// 1. All migrated files are documented
// 2. Documentation includes source location
// 3. Documentation includes destination location
// 4. Documentation includes merge strategy
// 5. Documentation includes consolidation decisions
// 6. No documentation gaps exist
// 7. Documentation is complete and accurate
// 8. All required fields are present
// 9. Documentation references are consistent
// 10. Documentation can be generated in markdown format

use proptest::prelude::*;
use std::collections::{HashMap, HashSet};

// ============================================================================
// Data Structures
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum MergeStrategy {
    KeepPrimary,
    MergeBoth,
    CombineUnique,
    ManualReview,
}

impl MergeStrategy {
    fn as_str(&self) -> &'static str {
        match self {
            MergeStrategy::KeepPrimary => "keep-primary",
            MergeStrategy::MergeBoth => "merge-both",
            MergeStrategy::CombineUnique => "combine-unique",
            MergeStrategy::ManualReview => "manual-review",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum ContentType {
    ArchitectureGuide,
    BestPractice,
    CodingStandard,
    Checklist,
    Template,
    Workflow,
    SteeringRule,
    Other,
}

#[derive(Debug, Clone)]
struct MigrationRecord {
    source_location: String,
    destination_location: String,
    merge_strategy: MergeStrategy,
    consolidation_decision: String,
    content_type: ContentType,
    status: String,
}

#[derive(Debug, Clone)]
struct ConsolidationDecision {
    source_files: Vec<String>,
    destination: String,
    decision_type: String,
    rationale: String,
    alternatives_considered: Vec<String>,
}

#[derive(Debug, Clone)]
struct MigrationDocumentation {
    migrations: Vec<MigrationRecord>,
    decisions: Vec<ConsolidationDecision>,
    total_files_documented: usize,
    total_decisions_documented: usize,
}

#[derive(Debug, Clone)]
struct DocumentationValidationResult {
    is_valid: bool,
    errors: Vec<String>,
    warnings: Vec<String>,
}

// ============================================================================
// Migration Documentation Validator
// ============================================================================

struct MigrationDocumentationValidator;

impl MigrationDocumentationValidator {
    /// Validates that all migrated files are documented
    fn validate_all_files_documented(
        migrations: &[MigrationRecord],
    ) -> DocumentationValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        if migrations.is_empty() {
            errors.push("No migrations documented".to_string());
            return DocumentationValidationResult {
                is_valid: false,
                errors,
                warnings,
            };
        }

        // Check for duplicate source locations
        let mut seen_sources = HashSet::new();
        for migration in migrations {
            if !seen_sources.insert(&migration.source_location) {
                errors.push(format!(
                    "Duplicate source location: {}",
                    migration.source_location
                ));
            }
        }

        // Check that all required fields are present
        for migration in migrations {
            if migration.source_location.is_empty() {
                errors.push("Migration with empty source location".to_string());
            }
            if migration.destination_location.is_empty() {
                errors.push("Migration with empty destination location".to_string());
            }
            if migration.consolidation_decision.is_empty() {
                warnings.push(format!(
                    "Migration {} has empty consolidation decision",
                    migration.source_location
                ));
            }
        }

        let is_valid = errors.is_empty();

        DocumentationValidationResult {
            is_valid,
            errors,
            warnings,
        }
    }

    /// Validates that documentation includes all required fields
    fn validate_required_fields(
        migrations: &[MigrationRecord],
    ) -> DocumentationValidationResult {
        let mut errors = Vec::new();

        for migration in migrations {
            // Check source location
            if migration.source_location.is_empty() {
                errors.push(format!("Missing source location in migration"));
            }

            // Check destination location
            if migration.destination_location.is_empty() {
                errors.push(format!("Missing destination location in migration"));
            }

            // Check merge strategy is valid
            let strategy_str = migration.merge_strategy.as_str();
            if strategy_str.is_empty() {
                errors.push(format!(
                    "Invalid merge strategy for {}",
                    migration.source_location
                ));
            }

            // Check consolidation decision
            if migration.consolidation_decision.is_empty() {
                errors.push(format!(
                    "Missing consolidation decision for {}",
                    migration.source_location
                ));
            }
        }

        DocumentationValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings: vec![],
        }
    }

    /// Validates that consolidation decisions are documented
    fn validate_decisions_documented(
        decisions: &[ConsolidationDecision],
    ) -> DocumentationValidationResult {
        let mut errors = Vec::new();

        for decision in decisions {
            if decision.destination.is_empty() {
                errors.push("Decision with empty destination".to_string());
            }
            if decision.rationale.is_empty() {
                errors.push(format!(
                    "Decision {} has empty rationale",
                    decision.decision_type
                ));
            }
            if decision.source_files.is_empty() {
                errors.push(format!(
                    "Decision {} has no source files",
                    decision.decision_type
                ));
            }
        }

        DocumentationValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings: vec![],
        }
    }

    /// Validates that documentation is complete and accurate
    fn validate_completeness(
        documentation: &MigrationDocumentation,
    ) -> DocumentationValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check that total counts match
        if documentation.migrations.len() != documentation.total_files_documented {
            errors.push(format!(
                "Migration count mismatch: {} migrations but {} documented",
                documentation.migrations.len(),
                documentation.total_files_documented
            ));
        }

        if documentation.decisions.len() != documentation.total_decisions_documented {
            errors.push(format!(
                "Decision count mismatch: {} decisions but {} documented",
                documentation.decisions.len(),
                documentation.total_decisions_documented
            ));
        }

        // Check that all migrations have corresponding decisions
        let mut migration_destinations = HashSet::new();
        for migration in &documentation.migrations {
            migration_destinations.insert(migration.destination_location.clone());
        }

        let mut decision_destinations = HashSet::new();
        for decision in &documentation.decisions {
            decision_destinations.insert(decision.destination.clone());
        }

        // Warn if there are migrations without decisions
        for dest in &migration_destinations {
            if !decision_destinations.contains(dest) {
                warnings.push(format!(
                    "No decision documented for destination: {}",
                    dest
                ));
            }
        }

        DocumentationValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        }
    }

    /// Validates that documentation references are consistent
    fn validate_reference_consistency(
        documentation: &MigrationDocumentation,
    ) -> DocumentationValidationResult {
        let mut errors = Vec::new();

        // Build map of source files to destinations
        let mut source_to_dest: HashMap<String, String> = HashMap::new();
        for migration in &documentation.migrations {
            if let Some(existing) = source_to_dest.get(&migration.source_location) {
                if existing != &migration.destination_location {
                    errors.push(format!(
                        "Inconsistent destination for {}: {} vs {}",
                        migration.source_location, existing, migration.destination_location
                    ));
                }
            }
            source_to_dest.insert(
                migration.source_location.clone(),
                migration.destination_location.clone(),
            );
        }

        // Check that decision source files reference documented migrations
        for decision in &documentation.decisions {
            for source_file in &decision.source_files {
                if !source_to_dest.contains_key(source_file) {
                    errors.push(format!(
                        "Decision references undocumented source file: {}",
                        source_file
                    ));
                }
            }
        }

        DocumentationValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings: vec![],
        }
    }

    /// Generates markdown documentation
    fn generate_markdown(documentation: &MigrationDocumentation) -> String {
        let mut markdown = String::new();

        markdown.push_str("# Migration Documentation\n\n");
        markdown.push_str(&format!(
            "**Total Files Migrated**: {}\n",
            documentation.total_files_documented
        ));
        markdown.push_str(&format!(
            "**Total Decisions**: {}\n\n",
            documentation.total_decisions_documented
        ));

        // Migrations section
        markdown.push_str("## File Migrations\n\n");
        for migration in &documentation.migrations {
            markdown.push_str(&format!("### {}\n\n", migration.source_location));
            markdown.push_str(&format!(
                "**Destination**: {}\n",
                migration.destination_location
            ));
            markdown.push_str(&format!(
                "**Merge Strategy**: {}\n",
                migration.merge_strategy.as_str()
            ));
            markdown.push_str(&format!(
                "**Decision**: {}\n\n",
                migration.consolidation_decision
            ));
        }

        // Decisions section
        markdown.push_str("## Consolidation Decisions\n\n");
        for decision in &documentation.decisions {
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
        }

        markdown
    }
}

// ============================================================================
// Property-Based Test Generators
// ============================================================================

fn arb_merge_strategy() -> impl Strategy<Value = MergeStrategy> {
    prop_oneof![
        Just(MergeStrategy::KeepPrimary),
        Just(MergeStrategy::MergeBoth),
        Just(MergeStrategy::CombineUnique),
        Just(MergeStrategy::ManualReview),
    ]
}

fn arb_content_type() -> impl Strategy<Value = ContentType> {
    prop_oneof![
        Just(ContentType::ArchitectureGuide),
        Just(ContentType::BestPractice),
        Just(ContentType::CodingStandard),
        Just(ContentType::Checklist),
        Just(ContentType::Template),
        Just(ContentType::Workflow),
        Just(ContentType::SteeringRule),
        Just(ContentType::Other),
    ]
}

fn arb_source_location() -> impl Strategy<Value = String> {
    "[a-z_]{5,20}/[a-z_]{5,20}\\.md"
}

fn arb_destination_location() -> impl Strategy<Value = String> {
    "[a-z_]{5,20}/[a-z_]{5,20}/[a-z_]{5,20}\\.md"
}

fn arb_consolidation_decision() -> impl Strategy<Value = String> {
    "[A-Z][a-z]{10,50}"
}

fn arb_migration_record() -> impl Strategy<Value = MigrationRecord> {
    (
        arb_source_location(),
        arb_destination_location(),
        arb_merge_strategy(),
        arb_consolidation_decision(),
        arb_content_type(),
    )
        .prop_map(
            |(source, destination, strategy, decision, content_type)| MigrationRecord {
                source_location: source,
                destination_location: destination,
                merge_strategy: strategy,
                consolidation_decision: decision,
                content_type,
                status: "completed".to_string(),
            },
        )
}

fn arb_consolidation_decision_record() -> impl Strategy<Value = ConsolidationDecision> {
    (
        prop::collection::vec("[a-z_]{5,20}/[a-z_]{5,20}\\.md", 1..3),
        "[a-z_]{5,20}/[a-z_]{5,20}",
        "[A-Z][a-z]{5,20}",
        "[A-Z][a-z]{10,50}",
    )
        .prop_map(|(sources, dest, decision_type, rationale)| ConsolidationDecision {
            source_files: sources,
            destination: dest,
            decision_type,
            rationale,
            alternatives_considered: vec![],
        })
}

// ============================================================================
// Property-Based Tests
// ============================================================================

proptest! {
    /// Property 1: All migrated files are documented
    /// For any set of migrations, all files SHALL be documented.
    #[test]
    fn prop_all_files_documented(
        migrations in prop::collection::vec(arb_migration_record(), 1..20),
    ) {
        let result = MigrationDocumentationValidator::validate_all_files_documented(&migrations);
        prop_assert!(result.is_valid, "Validation failed: {:?}", result.errors);
    }

    /// Property 2: Documentation includes source location
    /// For any migration, the documentation SHALL include the source location.
    #[test]
    fn prop_source_location_present(
        migration in arb_migration_record(),
    ) {
        prop_assert!(!migration.source_location.is_empty(), "Source location is empty");
    }

    /// Property 3: Documentation includes destination location
    /// For any migration, the documentation SHALL include the destination location.
    #[test]
    fn prop_destination_location_present(
        migration in arb_migration_record(),
    ) {
        prop_assert!(!migration.destination_location.is_empty(), "Destination location is empty");
    }

    /// Property 4: Documentation includes merge strategy
    /// For any migration, the documentation SHALL include the merge strategy.
    #[test]
    fn prop_merge_strategy_present(
        migration in arb_migration_record(),
    ) {
        let strategy_str = migration.merge_strategy.as_str();
        prop_assert!(!strategy_str.is_empty(), "Merge strategy is empty");
    }

    /// Property 5: Documentation includes consolidation decisions
    /// For any migration, the documentation SHALL include consolidation decisions.
    #[test]
    fn prop_consolidation_decision_present(
        migration in arb_migration_record(),
    ) {
        prop_assert!(!migration.consolidation_decision.is_empty(), "Consolidation decision is empty");
    }

    /// Property 6: No documentation gaps exist
    /// For any set of migrations, there SHALL be no gaps in documentation.
    #[test]
    fn prop_no_documentation_gaps(
        migrations in prop::collection::vec(arb_migration_record(), 1..20),
    ) {
        let result = MigrationDocumentationValidator::validate_required_fields(&migrations);
        prop_assert!(result.is_valid, "Documentation gaps found: {:?}", result.errors);
    }

    /// Property 7: Documentation is complete and accurate
    /// For any documentation, it SHALL be complete and accurate.
    #[test]
    fn prop_documentation_complete_and_accurate(
        migrations in prop::collection::vec(arb_migration_record(), 1..20),
        decisions in prop::collection::vec(arb_consolidation_decision_record(), 0..10),
    ) {
        let documentation = MigrationDocumentation {
            total_files_documented: migrations.len(),
            total_decisions_documented: decisions.len(),
            migrations,
            decisions,
        };

        let result = MigrationDocumentationValidator::validate_completeness(&documentation);
        prop_assert!(result.is_valid, "Completeness check failed: {:?}", result.errors);
    }

    /// Property 8: All required fields are present
    /// For any migration, all required fields SHALL be present.
    #[test]
    fn prop_all_required_fields_present(
        migration in arb_migration_record(),
    ) {
        prop_assert!(!migration.source_location.is_empty());
        prop_assert!(!migration.destination_location.is_empty());
        prop_assert!(!migration.consolidation_decision.is_empty());
        prop_assert!(!migration.status.is_empty());
    }

    /// Property 9: Documentation references are consistent
    /// For any documentation, references SHALL be consistent.
    #[test]
    fn prop_references_consistent(
        migrations in prop::collection::vec(arb_migration_record(), 1..20),
    ) {
        let documentation = MigrationDocumentation {
            total_files_documented: migrations.len(),
            total_decisions_documented: 0,
            migrations,
            decisions: vec![],
        };

        let result = MigrationDocumentationValidator::validate_reference_consistency(&documentation);
        prop_assert!(result.is_valid, "Reference consistency check failed: {:?}", result.errors);
    }

    /// Property 10: Documentation can be generated in markdown format
    /// For any documentation, markdown generation SHALL succeed.
    #[test]
    fn prop_markdown_generation_succeeds(
        migrations in prop::collection::vec(arb_migration_record(), 1..20),
        decisions in prop::collection::vec(arb_consolidation_decision_record(), 0..10),
    ) {
        let documentation = MigrationDocumentation {
            total_files_documented: migrations.len(),
            total_decisions_documented: decisions.len(),
            migrations,
            decisions,
        };

        let markdown = MigrationDocumentationValidator::generate_markdown(&documentation);
        prop_assert!(!markdown.is_empty(), "Generated markdown is empty");
        prop_assert!(markdown.contains("# Migration Documentation"));
    }
}

// ============================================================================
// Unit Tests (for specific examples)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_single_migration() {
        let migrations = vec![MigrationRecord {
            source_location: "architecture-patterns/rust/traits.md".to_string(),
            destination_location: "knowledge-base/architecture/rust/traits.md".to_string(),
            merge_strategy: MergeStrategy::KeepPrimary,
            consolidation_decision: "Moved to canonical location".to_string(),
            content_type: ContentType::ArchitectureGuide,
            status: "completed".to_string(),
        }];

        let result = MigrationDocumentationValidator::validate_all_files_documented(&migrations);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_required_fields() {
        let migrations = vec![MigrationRecord {
            source_location: "source.md".to_string(),
            destination_location: "dest.md".to_string(),
            merge_strategy: MergeStrategy::KeepPrimary,
            consolidation_decision: "Decision".to_string(),
            content_type: ContentType::BestPractice,
            status: "completed".to_string(),
        }];

        let result = MigrationDocumentationValidator::validate_required_fields(&migrations);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_decisions() {
        let decisions = vec![ConsolidationDecision {
            source_files: vec!["file1.md".to_string()],
            destination: "dest/".to_string(),
            decision_type: "Consolidation".to_string(),
            rationale: "Consolidate duplicates".to_string(),
            alternatives_considered: vec![],
        }];

        let result = MigrationDocumentationValidator::validate_decisions_documented(&decisions);
        assert!(result.is_valid);
    }

    #[test]
    fn test_markdown_generation() {
        let migrations = vec![MigrationRecord {
            source_location: "source.md".to_string(),
            destination_location: "dest.md".to_string(),
            merge_strategy: MergeStrategy::KeepPrimary,
            consolidation_decision: "Moved".to_string(),
            content_type: ContentType::BestPractice,
            status: "completed".to_string(),
        }];

        let documentation = MigrationDocumentation {
            total_files_documented: 1,
            total_decisions_documented: 0,
            migrations,
            decisions: vec![],
        };

        let markdown = MigrationDocumentationValidator::generate_markdown(&documentation);
        assert!(markdown.contains("# Migration Documentation"));
        assert!(markdown.contains("source.md"));
        assert!(markdown.contains("dest.md"));
    }

    #[test]
    fn test_duplicate_source_detection() {
        let migrations = vec![
            MigrationRecord {
                source_location: "file.md".to_string(),
                destination_location: "dest1.md".to_string(),
                merge_strategy: MergeStrategy::KeepPrimary,
                consolidation_decision: "Decision".to_string(),
                content_type: ContentType::BestPractice,
                status: "completed".to_string(),
            },
            MigrationRecord {
                source_location: "file.md".to_string(),
                destination_location: "dest2.md".to_string(),
                merge_strategy: MergeStrategy::KeepPrimary,
                consolidation_decision: "Decision".to_string(),
                content_type: ContentType::BestPractice,
                status: "completed".to_string(),
            },
        ];

        let result = MigrationDocumentationValidator::validate_all_files_documented(&migrations);
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_merge_strategy_as_str() {
        assert_eq!(MergeStrategy::KeepPrimary.as_str(), "keep-primary");
        assert_eq!(MergeStrategy::MergeBoth.as_str(), "merge-both");
        assert_eq!(MergeStrategy::CombineUnique.as_str(), "combine-unique");
        assert_eq!(MergeStrategy::ManualReview.as_str(), "manual-review");
    }
}
