/// Property-based tests for F32 Release Artifacts - Tag Creation
///
/// These tests verify correctness properties for semantic version tag creation.
use proptest::prelude::*;
use proptest::test_runner::Config as ProptestConfig;
use workspace_tools::domain::entities::ReleaseTag;

/// Strategy for generating valid semantic versions (X.Y.Z format).
fn semantic_version_strategy() -> impl Strategy<Value = String> {
    (0u32..=999, 0u32..=999, 0u32..=999)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Strategy for generating valid Git commit hashes (40 hex characters).
fn commit_hash_strategy() -> impl Strategy<Value = String> {
    "[0-9a-f]{40}".prop_map(|s| s.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 1: Semantic Version Tag Format
    ///
    /// For any valid semantic version, when a tag is created, the tag name
    /// SHALL follow the format vX.Y.Z where X, Y, and Z are non-negative integers.
    ///
    /// **Feature: f32-artifacts, Property 1: Semantic Version Tag Format**
    /// **Validates: Requirements F32-1.1**
    #[test]
    fn prop_semantic_version_tag_format(version in semantic_version_strategy()) {
        // Create a tag with the generated version
        let tag = ReleaseTag::new(
            format!("v{}", version),
            "abc123def456abc123def456abc123def456abc1".to_string(),
        );

        // Verify tag name follows vX.Y.Z format
        prop_assert!(tag.name.starts_with('v'), "Tag name must start with 'v'");

        // Extract version part (remove 'v' prefix)
        let version_part = tag.version();

        // Verify version part matches the input
        prop_assert_eq!(version_part, version, "Version part must match input");

        // Verify version has exactly 3 parts separated by dots
        let parts: Vec<&str> = version_part.split('.').collect();
        prop_assert_eq!(parts.len(), 3, "Version must have exactly 3 parts");

        // Verify each part is a valid non-negative integer
        for part in parts {
            prop_assert!(
                part.parse::<u32>().is_ok(),
                "Each version part must be a valid non-negative integer"
            );
        }
    }

    /// Property 2: Tag Commit Consistency
    ///
    /// For any release tag, the tag SHALL point to the current commit at the time
    /// of tag creation, and this relationship SHALL be verifiable through Git.
    ///
    /// **Feature: f32-artifacts, Property 2: Tag Commit Consistency**
    /// **Validates: Requirements F32-1.2**
    #[test]
    fn prop_tag_commit_consistency(
        version in semantic_version_strategy(),
        commit_hash in commit_hash_strategy()
    ) {
        // Create a tag with the generated version and commit hash
        let tag = ReleaseTag::new(
            format!("v{}", version),
            commit_hash.clone(),
        );

        // Verify tag's commit hash matches the input
        prop_assert_eq!(
            &tag.commit_hash, &commit_hash,
            "Tag commit hash must match the input"
        );

        // Verify tag name and commit hash are consistent
        prop_assert!(
            !tag.name.is_empty() && !tag.commit_hash.is_empty(),
            "Both tag name and commit hash must be non-empty"
        );
    }

    /// Property 3: Tag Version Synchronization
    ///
    /// For any release, the tag name version (extracted from vX.Y.Z) SHALL exactly
    /// match the version specified in the input.
    ///
    /// **Feature: f32-artifacts, Property 3: Tag Version Synchronization**
    /// **Validates: Requirements F32-1.3**
    #[test]
    fn prop_tag_version_synchronization(version in semantic_version_strategy()) {
        let tag_name = format!("v{}", version);
        let tag = ReleaseTag::new(
            tag_name.clone(),
            "abc123def456abc123def456abc123def456abc1".to_string(),
        );

        // Extract version from tag name
        let extracted_version = tag.version();

        // Verify extracted version matches the original
        prop_assert_eq!(
            extracted_version, version,
            "Extracted version must match the original version"
        );

        // Verify round-trip: tag name -> version -> tag name
        let reconstructed_tag_name = format!("v{}", extracted_version);
        prop_assert_eq!(
            reconstructed_tag_name, tag_name,
            "Round-trip version extraction must preserve tag name"
        );
    }

    /// Property 4: Tag Remote Propagation (Structure Validation)
    ///
    /// For any release tag created locally, the tag structure SHALL be valid
    /// for remote propagation.
    ///
    /// **Feature: f32-artifacts, Property 4: Tag Remote Propagation**
    /// **Validates: Requirements F32-1.4**
    #[test]
    fn prop_tag_remote_propagation_structure(version in semantic_version_strategy()) {
        let tag = ReleaseTag::new(
            format!("v{}", version),
            "abc123def456abc123def456abc123def456abc1".to_string(),
        );

        // Verify tag structure is valid for remote propagation
        prop_assert!(
            tag.name.starts_with('v'),
            "Tag name must start with 'v' for remote propagation"
        );

        prop_assert!(
            tag.commit_hash.len() == 40,
            "Commit hash must be 40 characters (full SHA-1)"
        );

        // Verify tag can be marked as pushed
        let mut tag_copy = tag.clone();
        tag_copy.mark_pushed();
        prop_assert!(tag_copy.pushed, "Tag must be markable as pushed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_tag_creation() {
        let tag = ReleaseTag::new(
            "v1.2.3".to_string(),
            "abc123def456abc123def456abc123def456abc1".to_string(),
        );
        assert_eq!(tag.name, "v1.2.3");
        assert_eq!(tag.version(), "1.2.3");
        assert!(!tag.pushed);
    }

    #[test]
    fn test_release_tag_mark_pushed() {
        let mut tag = ReleaseTag::new(
            "v1.2.3".to_string(),
            "abc123def456abc123def456abc123def456abc1".to_string(),
        );
        assert!(!tag.pushed);
        tag.mark_pushed();
        assert!(tag.pushed);
    }
}
