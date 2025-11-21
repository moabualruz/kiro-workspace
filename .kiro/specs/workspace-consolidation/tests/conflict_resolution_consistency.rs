// Property-Based Test for Conflict Resolution Consistency
// Feature: workspace-consolidation, Property 10: Conflict Resolution Consistency
// Validates: Requirements 4.2
//
// Property 10: Conflict Resolution Consistency
// *For any* pair of conflicting documents, the conflict resolver SHALL apply the same
// resolution strategy consistently and document the rationale.
//
// This test verifies that:
// 1. Conflicts are detected consistently
// 2. Resolution strategy is deterministic
// 3. Authoritative version is chosen consistently
// 4. Rationale is always documented
// 5. No contradictory resolutions
// 6. Canonical folders are preferred
// 7. Recency is considered
// 8. Completeness is considered

use proptest::prelude::*;
use std::collections::HashSet;

// ============================================================================
// Data Structures
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConflictType {
    Duplicate,
    Similar,
    Contradictory,
    Overlapping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResolutionStrategy {
    KeepPrimary,
    MergeBoth,
    CombineUnique,
    ManualReview,
}

#[derive(Debug, Clone)]
struct FileConflict {
    file1: String,
    file2: String,
    conflict_type: ConflictType,
    similarity_score: f64,
    file1_size: usize,
    file2_size: usize,
    file1_last_modified: String,
    file2_last_modified: String,
}

#[derive(Debug, Clone)]
struct ConflictResolution {
    file1: String,
    file2: String,
    strategy: ResolutionStrategy,
    authoritative_version: String,
    rationale: String,
}

#[derive(Debug, Clone)]
struct ResolutionResult {
    conflicts: Vec<FileConflict>,
    resolutions: Vec<ConflictResolution>,
    unresolved_conflicts: Vec<FileConflict>,
}

// ============================================================================
// Conflict Resolver Implementation
// ============================================================================

struct ConflictResolver;

impl ConflictResolver {
    fn detect_conflicts(
        files: &[(String, String, usize, String)],
    ) -> Vec<FileConflict> {
        let mut conflicts = Vec::new();

        for i in 0..files.len() {
            for j in (i + 1)..files.len() {
                let (path1, content1, size1, modified1) = &files[i];
                let (path2, content2, size2, modified2) = &files[j];

                let similarity = Self::calculate_similarity(content1, content2);

                if similarity > 0.7 {
                    let conflict_type = if similarity > 0.95 {
                        ConflictType::Duplicate
                    } else if similarity > 0.8 {
                        ConflictType::Similar
                    } else if Self::is_contradictory(content1, content2) {
                        ConflictType::Contradictory
                    } else {
                        ConflictType::Overlapping
                    };

                    conflicts.push(FileConflict {
                        file1: path1.clone(),
                        file2: path2.clone(),
                        conflict_type,
                        similarity_score: similarity,
                        file1_size: *size1,
                        file2_size: *size2,
                        file1_last_modified: modified1.clone(),
                        file2_last_modified: modified2.clone(),
                    });
                }
            }
        }

        conflicts
    }

    fn resolve_conflict(conflict: &FileConflict) -> ConflictResolution {
        let strategy = match conflict.conflict_type {
            ConflictType::Duplicate => ResolutionStrategy::KeepPrimary,
            ConflictType::Similar => ResolutionStrategy::CombineUnique,
            ConflictType::Contradictory => ResolutionStrategy::ManualReview,
            ConflictType::Overlapping => ResolutionStrategy::MergeBoth,
        };

        let authoritative_version = Self::determine_authoritative_version(
            &conflict.file1,
            &conflict.file2,
            conflict.file1_size,
            conflict.file2_size,
            &conflict.file1_last_modified,
            &conflict.file2_last_modified,
        );

        let rationale = Self::generate_rationale(conflict, &authoritative_version, strategy);

        ConflictResolution {
            file1: conflict.file1.clone(),
            file2: conflict.file2.clone(),
            strategy,
            authoritative_version,
            rationale,
        }
    }

    fn resolve_conflicts(conflicts: &[FileConflict]) -> ResolutionResult {
        let mut resolutions = Vec::new();
        let mut unresolved = Vec::new();

        for conflict in conflicts {
            let resolution = Self::resolve_conflict(conflict);

            if resolution.strategy == ResolutionStrategy::ManualReview {
                unresolved.push(conflict.clone());
            } else {
                resolutions.push(resolution);
            }
        }

        ResolutionResult {
            conflicts: conflicts.to_vec(),
            resolutions,
            unresolved_conflicts: unresolved,
        }
    }

    fn calculate_similarity(text1: &str, text2: &str) -> f64 {
        if text1 == text2 {
            return 1.0;
        }

        let words1: HashSet<_> = text1
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .collect();
        let words2: HashSet<_> = text2
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .collect();

        if words1.is_empty() || words2.is_empty() {
            return 0.0;
        }

        let intersection = words1.intersection(&words2).count();
        let union = words1.union(&words2).count();

        intersection as f64 / union as f64
    }

    fn is_contradictory(text1: &str, text2: &str) -> bool {
        let contradictory_pairs = vec![
            ("must", "must not"),
            ("should", "should not"),
            ("always", "never"),
            ("required", "optional"),
        ];

        let text1_lower = text1.to_lowercase();
        let text2_lower = text2.to_lowercase();

        for (word1, word2) in contradictory_pairs {
            if (text1_lower.contains(word1) && text2_lower.contains(word2))
                || (text1_lower.contains(word2) && text2_lower.contains(word1))
            {
                return true;
            }
        }

        false
    }

    fn determine_authoritative_version(
        file1: &str,
        file2: &str,
        size1: usize,
        size2: usize,
        modified1: &str,
        modified2: &str,
    ) -> String {
        // Prefer canonical folders
        let is_canonical1 = Self::is_canonical_folder(file1);
        let is_canonical2 = Self::is_canonical_folder(file2);

        if is_canonical1 && !is_canonical2 {
            return file1.to_string();
        }
        if is_canonical2 && !is_canonical1 {
            return file2.to_string();
        }

        // Prefer more recent
        if modified1 > modified2 {
            file1.to_string()
        } else if modified2 > modified1 {
            file2.to_string()
        } else {
            // Prefer larger (more complete)
            if size1 >= size2 {
                file1.to_string()
            } else {
                file2.to_string()
            }
        }
    }

    fn is_canonical_folder(path: &str) -> bool {
        let canonical_folders = vec![
            "best-practices/",
            "boilerplates/",
            "checklists/",
            "knowledge-base/",
            "operations/",
            "projects/",
            "shared/",
            "style-guides/",
            "templates/",
            ".kiro/steering/",
        ];

        canonical_folders.iter().any(|folder| path.starts_with(folder))
    }

    fn generate_rationale(
        conflict: &FileConflict,
        authoritative: &str,
        strategy: ResolutionStrategy,
    ) -> String {
        match strategy {
            ResolutionStrategy::KeepPrimary => {
                format!(
                    "Keeping {} as authoritative ({}% similarity)",
                    authoritative,
                    (conflict.similarity_score * 100.0) as u32
                )
            }
            ResolutionStrategy::MergeBoth => {
                format!("Merging both versions, {} is primary", authoritative)
            }
            ResolutionStrategy::CombineUnique => {
                format!("Combining unique content, {} is base", authoritative)
            }
            ResolutionStrategy::ManualReview => {
                format!("Requires manual review - contradictory content")
            }
        }
    }

    fn validate_resolutions(resolutions: &[ConflictResolution]) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        for resolution in resolutions {
            if resolution.authoritative_version != resolution.file1
                && resolution.authoritative_version != resolution.file2
            {
                errors.push(format!(
                    "Invalid authoritative version for conflict between {} and {}",
                    resolution.file1, resolution.file2
                ));
            }

            if resolution.rationale.is_empty() {
                errors.push(format!(
                    "Missing rationale for conflict between {} and {}",
                    resolution.file1, resolution.file2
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

// ============================================================================
// Property-Based Test Generators
// ============================================================================

fn arb_conflict_type() -> impl Strategy<Value = ConflictType> {
    prop_oneof![
        Just(ConflictType::Duplicate),
        Just(ConflictType::Similar),
        Just(ConflictType::Contradictory),
        Just(ConflictType::Overlapping),
    ]
}

fn arb_file_conflict() -> impl Strategy<Value = FileConflict> {
    (
        "[a-z_]{5,20}\\.md",
        "[a-z_]{5,20}\\.md",
        arb_conflict_type(),
        0.7f64..1.0f64,
        100usize..1000usize,
        100usize..1000usize,
        "2024-01-[0-3][0-9]",
        "2024-01-[0-3][0-9]",
    )
        .prop_map(
            |(file1, file2, conflict_type, similarity, size1, size2, modified1, modified2)| {
                FileConflict {
                    file1,
                    file2,
                    conflict_type,
                    similarity_score: similarity,
                    file1_size: size1,
                    file2_size: size2,
                    file1_last_modified: modified1,
                    file2_last_modified: modified2,
                }
            },
        )
}

// ============================================================================
// Property-Based Tests
// ============================================================================

proptest! {
    /// Property 1: Resolution strategy is deterministic
    /// For any conflict, resolving it twice SHALL produce the same strategy.
    #[test]
    fn prop_resolution_strategy_deterministic(
        conflict in arb_file_conflict(),
    ) {
        let resolution1 = ConflictResolver::resolve_conflict(&conflict);
        let resolution2 = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution1.strategy, resolution2.strategy);
    }

    /// Property 2: Authoritative version is one of the conflicting files
    /// For any resolution, the authoritative version SHALL be one of the two files.
    #[test]
    fn prop_authoritative_is_one_of_files(
        conflict in arb_file_conflict(),
    ) {
        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert!(
            resolution.authoritative_version == resolution.file1
                || resolution.authoritative_version == resolution.file2,
            "Authoritative version is neither file"
        );
    }

    /// Property 3: Rationale is always documented
    /// For any resolution, the rationale SHALL be non-empty.
    #[test]
    fn prop_rationale_documented(
        conflict in arb_file_conflict(),
    ) {
        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert!(
            !resolution.rationale.is_empty(),
            "Resolution has no rationale"
        );
    }

    /// Property 4: Duplicate conflicts use KeepPrimary strategy
    /// For any duplicate conflict, the strategy SHALL be KeepPrimary.
    #[test]
    fn prop_duplicate_uses_keep_primary(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.conflict_type = ConflictType::Duplicate;
        conflict.similarity_score = 0.99;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.strategy, ResolutionStrategy::KeepPrimary);
    }

    /// Property 5: Contradictory conflicts use ManualReview strategy
    /// For any contradictory conflict, the strategy SHALL be ManualReview.
    #[test]
    fn prop_contradictory_uses_manual_review(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.conflict_type = ConflictType::Contradictory;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.strategy, ResolutionStrategy::ManualReview);
    }

    /// Property 6: Canonical folders are preferred
    /// For any conflict where one file is in a canonical folder, it SHALL be authoritative.
    #[test]
    fn prop_canonical_folder_preferred(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.file1 = "best-practices/file1.md".to_string();
        conflict.file2 = "architecture-patterns/file2.md".to_string();

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.authoritative_version, "best-practices/file1.md");
    }

    /// Property 7: Recency is considered
    /// For any conflict where one file is more recent, it SHALL be preferred.
    #[test]
    fn prop_recency_considered(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.file1_last_modified = "2024-01-01".to_string();
        conflict.file2_last_modified = "2024-01-31".to_string();
        conflict.file1_size = 100;
        conflict.file2_size = 100;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.authoritative_version, conflict.file2);
    }

    /// Property 8: Completeness is considered
    /// For any conflict with same modification date, larger file SHALL be preferred.
    #[test]
    fn prop_completeness_considered(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.file1_last_modified = "2024-01-15".to_string();
        conflict.file2_last_modified = "2024-01-15".to_string();
        conflict.file1_size = 100;
        conflict.file2_size = 500;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.authoritative_version, conflict.file2);
    }

    /// Property 9: All resolutions validate
    /// For any set of resolutions, validation SHALL pass.
    #[test]
    fn prop_all_resolutions_validate(
        conflicts in prop::collection::vec(arb_file_conflict(), 1..20),
    ) {
        let result = ConflictResolver::resolve_conflicts(&conflicts);
        let validation = ConflictResolver::validate_resolutions(&result.resolutions);

        prop_assert!(validation.is_ok(), "Validation failed: {:?}", validation);
    }

    /// Property 10: Contradictory conflicts are unresolved
    /// For any contradictory conflict, it SHALL be in the unresolved list.
    #[test]
    fn prop_contradictory_unresolved(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.conflict_type = ConflictType::Contradictory;

        let result = ConflictResolver::resolve_conflicts(&[conflict.clone()]);

        prop_assert_eq!(result.unresolved_conflicts.len(), 1);
        prop_assert_eq!(result.resolutions.len(), 0);
    }

    /// Property 11: Similar conflicts use CombineUnique strategy
    /// For any similar conflict, the strategy SHALL be CombineUnique.
    #[test]
    fn prop_similar_uses_combine_unique(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.conflict_type = ConflictType::Similar;
        conflict.similarity_score = 0.85;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.strategy, ResolutionStrategy::CombineUnique);
    }

    /// Property 12: Overlapping conflicts use MergeBoth strategy
    /// For any overlapping conflict, the strategy SHALL be MergeBoth.
    #[test]
    fn prop_overlapping_uses_merge_both(
        mut conflict in arb_file_conflict(),
    ) {
        conflict.conflict_type = ConflictType::Overlapping;
        conflict.similarity_score = 0.75;

        let resolution = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution.strategy, ResolutionStrategy::MergeBoth);
    }

    /// Property 13: Resolution is consistent across multiple calls
    /// For any conflict, resolving it multiple times SHALL produce the same result.
    #[test]
    fn prop_resolution_consistent(
        conflict in arb_file_conflict(),
    ) {
        let resolution1 = ConflictResolver::resolve_conflict(&conflict);
        let resolution2 = ConflictResolver::resolve_conflict(&conflict);
        let resolution3 = ConflictResolver::resolve_conflict(&conflict);

        prop_assert_eq!(resolution1.strategy, resolution2.strategy);
        prop_assert_eq!(resolution2.strategy, resolution3.strategy);
        prop_assert_eq!(&resolution1.authoritative_version, &resolution2.authoritative_version);
        prop_assert_eq!(&resolution2.authoritative_version, &resolution3.authoritative_version);
    }

    /// Property 14: Rationale explains the decision
    /// For any resolution, the rationale SHALL mention the strategy or authoritative version.
    #[test]
    fn prop_rationale_explains_decision(
        conflict in arb_file_conflict(),
    ) {
        let resolution = ConflictResolver::resolve_conflict(&conflict);

        let rationale_lower = resolution.rationale.to_lowercase();
        prop_assert!(
            rationale_lower.contains("keeping")
                || rationale_lower.contains("merging")
                || rationale_lower.contains("combining")
                || rationale_lower.contains("manual")
                || rationale_lower.contains("authoritative"),
            "Rationale doesn't explain decision: {}",
            resolution.rationale
        );
    }

    /// Property 15: No contradictory resolutions
    /// For any pair of resolutions, they SHALL NOT contradict each other.
    #[test]
    fn prop_no_contradictory_resolutions(
        conflicts in prop::collection::vec(arb_file_conflict(), 2..10),
    ) {
        let result = ConflictResolver::resolve_conflicts(&conflicts);

        // Check that no two resolutions contradict
        for i in 0..result.resolutions.len() {
            for j in (i + 1)..result.resolutions.len() {
                let res1 = &result.resolutions[i];
                let res2 = &result.resolutions[j];

                // Resolutions don't contradict if they don't involve the same files
                if res1.file1 == res2.file1 || res1.file1 == res2.file2
                    || res1.file2 == res2.file1 || res1.file2 == res2.file2
                {
                    // If they involve the same files, authoritative should be consistent
                    if res1.file1 == res2.file1 && res1.file2 == res2.file2 {
                        prop_assert_eq!(
                            &res1.authoritative_version, &res2.authoritative_version,
                            "Contradictory resolutions for same files"
                        );
                    }
                }
            }
        }
    }
}

// ============================================================================
// Unit Tests (for specific examples)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_duplicate_conflict() {
        let conflict = FileConflict {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            conflict_type: ConflictType::Duplicate,
            similarity_score: 0.99,
            file1_size: 100,
            file2_size: 100,
            file1_last_modified: "2024-01-01".to_string(),
            file2_last_modified: "2024-01-02".to_string(),
        };

        let resolution = ConflictResolver::resolve_conflict(&conflict);
        assert_eq!(resolution.strategy, ResolutionStrategy::KeepPrimary);
        assert_eq!(resolution.authoritative_version, "file2.md");
    }

    #[test]
    fn test_resolve_contradictory_conflict() {
        let conflict = FileConflict {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            conflict_type: ConflictType::Contradictory,
            similarity_score: 0.75,
            file1_size: 100,
            file2_size: 100,
            file1_last_modified: "2024-01-01".to_string(),
            file2_last_modified: "2024-01-02".to_string(),
        };

        let resolution = ConflictResolver::resolve_conflict(&conflict);
        assert_eq!(resolution.strategy, ResolutionStrategy::ManualReview);
    }

    #[test]
    fn test_canonical_folder_preference() {
        let conflict = FileConflict {
            file1: "architecture-patterns/file1.md".to_string(),
            file2: "best-practices/file2.md".to_string(),
            conflict_type: ConflictType::Similar,
            similarity_score: 0.85,
            file1_size: 100,
            file2_size: 100,
            file1_last_modified: "2024-01-01".to_string(),
            file2_last_modified: "2024-01-01".to_string(),
        };

        let resolution = ConflictResolver::resolve_conflict(&conflict);
        assert_eq!(resolution.authoritative_version, "best-practices/file2.md");
    }

    #[test]
    fn test_recency_preference() {
        let conflict = FileConflict {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            conflict_type: ConflictType::Similar,
            similarity_score: 0.85,
            file1_size: 100,
            file2_size: 100,
            file1_last_modified: "2024-01-01".to_string(),
            file2_last_modified: "2024-01-31".to_string(),
        };

        let resolution = ConflictResolver::resolve_conflict(&conflict);
        assert_eq!(resolution.authoritative_version, "file2.md");
    }

    #[test]
    fn test_validate_resolutions() {
        let resolutions = vec![ConflictResolution {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            strategy: ResolutionStrategy::KeepPrimary,
            authoritative_version: "file1.md".to_string(),
            rationale: "File1 is more recent".to_string(),
        }];

        let result = ConflictResolver::validate_resolutions(&resolutions);
        assert!(result.is_ok());
    }

    #[test]
    fn test_deterministic_resolution() {
        let conflict = FileConflict {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            conflict_type: ConflictType::Similar,
            similarity_score: 0.85,
            file1_size: 100,
            file2_size: 100,
            file1_last_modified: "2024-01-01".to_string(),
            file2_last_modified: "2024-01-02".to_string(),
        };

        let resolution1 = ConflictResolver::resolve_conflict(&conflict);
        let resolution2 = ConflictResolver::resolve_conflict(&conflict);

        assert_eq!(resolution1.strategy, resolution2.strategy);
        assert_eq!(resolution1.authoritative_version, resolution2.authoritative_version);
    }
}
