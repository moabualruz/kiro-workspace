// Conflict Resolver: Identifies and resolves conflicts between files
// Requirement 4.2: Resolve conflicts by identifying duplicates, merging similar content, and choosing authoritative versions

/// Strategy for resolving conflicts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionStrategy {
    /// Keep the primary (more recent/complete) version
    KeepPrimary,
    /// Merge both versions
    MergeBoth,
    /// Combine unique content from both
    CombineUnique,
    /// Requires manual review
    ManualReview,
}

/// Conflict type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictType {
    /// Exact duplicate content
    Duplicate,
    /// Similar content with differences
    Similar,
    /// Contradictory content
    Contradictory,
    /// Overlapping content
    Overlapping,
}

/// File conflict information
#[derive(Debug, Clone)]
pub struct FileConflict {
    pub file1: String,
    pub file2: String,
    pub conflict_type: ConflictType,
    pub similarity_score: f64, // 0.0 to 1.0
    pub file1_size: usize,
    pub file2_size: usize,
    pub file1_last_modified: String,
    pub file2_last_modified: String,
}

/// Conflict resolution decision
#[derive(Debug, Clone)]
pub struct ConflictResolution {
    pub file1: String,
    pub file2: String,
    pub strategy: ResolutionStrategy,
    pub authoritative_version: String,
    pub rationale: String,
    pub merge_notes: Option<String>,
}

/// Result of conflict resolution
#[derive(Debug, Clone)]
pub struct ConflictResolutionResult {
    pub conflicts: Vec<FileConflict>,
    pub resolutions: Vec<ConflictResolution>,
    pub unresolved_conflicts: Vec<FileConflict>,
}

/// Conflict Resolver: Identifies and resolves conflicts
pub struct ConflictResolver;

impl ConflictResolver {
    /// Detect conflicts between files
    pub fn detect_conflicts(
        files: &[(String, String, usize, String)], // (path, content, size, last_modified)
    ) -> Vec<FileConflict> {
        let mut conflicts = Vec::new();

        for i in 0..files.len() {
            for j in (i + 1)..files.len() {
                let (path1, content1, size1, modified1) = &files[i];
                let (path2, content2, size2, modified2) = &files[j];

                let similarity = Self::calculate_similarity(content1, content2);

                if similarity > 0.7 {
                    // Potential conflict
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

    /// Resolve a single conflict
    pub fn resolve_conflict(conflict: &FileConflict) -> ConflictResolution {
        let strategy = match conflict.conflict_type {
            ConflictType::Duplicate => ResolutionStrategy::KeepPrimary,
            ConflictType::Similar => ResolutionStrategy::CombineUnique,
            ConflictType::Contradictory => ResolutionStrategy::ManualReview,
            ConflictType::Overlapping => ResolutionStrategy::MergeBoth,
        };

        // Determine authoritative version based on:
        // 1. Recency (most recently updated)
        // 2. Completeness (larger file)
        // 3. Source credibility (canonical folders preferred)
        let authoritative_version = Self::determine_authoritative_version(
            &conflict.file1,
            &conflict.file2,
            conflict.file1_size,
            conflict.file2_size,
            &conflict.file1_last_modified,
            &conflict.file2_last_modified,
        );

        let rationale = Self::generate_rationale(
            conflict,
            &authoritative_version,
            strategy,
        );

        ConflictResolution {
            file1: conflict.file1.clone(),
            file2: conflict.file2.clone(),
            strategy,
            authoritative_version,
            rationale,
            merge_notes: None,
        }
    }

    /// Resolve multiple conflicts
    pub fn resolve_conflicts(
        conflicts: &[FileConflict],
    ) -> ConflictResolutionResult {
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

        ConflictResolutionResult {
            conflicts: conflicts.to_vec(),
            resolutions,
            unresolved_conflicts: unresolved,
        }
    }

    /// Calculate similarity between two texts (0.0 to 1.0)
    fn calculate_similarity(text1: &str, text2: &str) -> f64 {
        if text1 == text2 {
            return 1.0;
        }

        // Simple similarity based on common words
        let words1: std::collections::HashSet<_> = text1
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .collect();
        let words2: std::collections::HashSet<_> = text2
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

    /// Check if two texts are contradictory
    fn is_contradictory(text1: &str, text2: &str) -> bool {
        let contradictory_pairs = vec![
            ("must", "must not"),
            ("should", "should not"),
            ("always", "never"),
            ("required", "optional"),
            ("mandatory", "optional"),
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

    /// Determine which version is authoritative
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

    /// Check if file is in canonical folder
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

    /// Generate rationale for resolution
    fn generate_rationale(
        conflict: &FileConflict,
        authoritative: &str,
        strategy: ResolutionStrategy,
    ) -> String {
        match strategy {
            ResolutionStrategy::KeepPrimary => {
                format!(
                    "Keeping {} as authoritative version ({}% similarity, {} bytes vs {} bytes)",
                    authoritative,
                    (conflict.similarity_score * 100.0) as u32,
                    conflict.file1_size,
                    conflict.file2_size
                )
            }
            ResolutionStrategy::MergeBoth => {
                format!(
                    "Merging both versions - {} is primary, {} provides additional content",
                    authoritative,
                    if authoritative == &conflict.file1 {
                        &conflict.file2
                    } else {
                        &conflict.file1
                    }
                )
            }
            ResolutionStrategy::CombineUnique => {
                format!(
                    "Combining unique content from both versions, using {} as base",
                    authoritative
                )
            }
            ResolutionStrategy::ManualReview => {
                format!(
                    "Requires manual review - {} and {} have contradictory content",
                    conflict.file1, conflict.file2
                )
            }
        }
    }

    /// Validate that conflicts are properly resolved
    pub fn validate_resolutions(
        resolutions: &[ConflictResolution],
    ) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        for resolution in resolutions {
            // Check that authoritative version is one of the conflicting files
            if resolution.authoritative_version != resolution.file1
                && resolution.authoritative_version != resolution.file2
            {
                errors.push(format!(
                    "Invalid authoritative version for conflict between {} and {}",
                    resolution.file1, resolution.file2
                ));
            }

            // Check that rationale is not empty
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_duplicate_files() {
        let files = vec![
            (
                "file1.md".to_string(),
                "This is the same content".to_string(),
                25,
                "2024-01-01".to_string(),
            ),
            (
                "file2.md".to_string(),
                "This is the same content".to_string(),
                25,
                "2024-01-02".to_string(),
            ),
        ];

        let conflicts = ConflictResolver::detect_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflict_type, ConflictType::Duplicate);
    }

    #[test]
    fn test_detect_similar_files() {
        let files = vec![
            (
                "file1.md".to_string(),
                "This is content about testing strategies".to_string(),
                40,
                "2024-01-01".to_string(),
            ),
            (
                "file2.md".to_string(),
                "This is content about testing approaches".to_string(),
                40,
                "2024-01-02".to_string(),
            ),
        ];

        let conflicts = ConflictResolver::detect_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
        assert!(conflicts[0].similarity_score > 0.7);
    }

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
        let files = vec![
            (
                "architecture-patterns/rust/trait.md".to_string(),
                "Content about traits".to_string(),
                50,
                "2024-01-01".to_string(),
            ),
            (
                "best-practices/rust/trait-patterns.md".to_string(),
                "Content about traits".to_string(),
                50,
                "2024-01-01".to_string(),
            ),
        ];

        let conflicts = ConflictResolver::detect_conflicts(&files);
        assert_eq!(conflicts.len(), 1);

        let resolution = ConflictResolver::resolve_conflict(&conflicts[0]);
        assert_eq!(
            resolution.authoritative_version,
            "best-practices/rust/trait-patterns.md"
        );
    }

    #[test]
    fn test_validate_resolutions() {
        let resolutions = vec![ConflictResolution {
            file1: "file1.md".to_string(),
            file2: "file2.md".to_string(),
            strategy: ResolutionStrategy::KeepPrimary,
            authoritative_version: "file1.md".to_string(),
            rationale: "File1 is more recent".to_string(),
            merge_notes: None,
        }];

        let result = ConflictResolver::validate_resolutions(&resolutions);
        assert!(result.is_ok());
    }
}
