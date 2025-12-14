//! Property-based tests for crate metadata collection
//!
//! **Feature: f20-dependency-security, Property 3: Crate Metadata Collection**
//! **Validates: Requirements F20-3.1**
//!
//! Property: For any third-party crate added to the project, the assessment system
//! SHALL collect and record maintainer information, repository URL, and publication history.

use proptest::prelude::*;
use workspace_tools::infrastructure::dependency_updates::prelude::*;

/// Strategy for generating valid crate names
fn crate_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_-]{0,20}".prop_map(|s| s.to_string())
}

proptest! {
    /// Property: Metadata collection includes maintainer information
    ///
    /// For any crate name, the metadata collection system SHALL include
    /// maintainer information in the collected metadata.
    #[test]
    fn prop_metadata_includes_maintainer(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Verify maintainer is present and not empty
        assert!(
            !metadata.maintainer.is_empty(),
            "Maintainer should not be empty for crate: {}",
            crate_name
        );
    }

    /// Property: Metadata collection includes repository URL
    ///
    /// For any crate name, the metadata collection system SHALL include
    /// repository URL in the collected metadata.
    #[test]
    fn prop_metadata_includes_repository_url(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Verify repository URL is present and not empty
        assert!(
            !metadata.repository_url.is_empty(),
            "Repository URL should not be empty for crate: {}",
            crate_name
        );

        // Verify it looks like a URL
        assert!(
            metadata.repository_url.contains("://") || metadata.repository_url.contains("github"),
            "Repository URL should be a valid URL for crate: {}",
            crate_name
        );
    }

    /// Property: Metadata collection includes last update date
    ///
    /// For any crate name, the metadata collection system SHALL include
    /// the last update date in the collected metadata.
    #[test]
    fn prop_metadata_includes_last_updated(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Verify last_updated is set to a reasonable time
        let now = chrono::Utc::now();
        let duration = now.signed_duration_since(metadata.last_updated);

        // Last update should be in the past (within 100 years)
        assert!(
            duration.num_days() >= 0 && duration.num_days() < 36500,
            "Last updated date should be in the past for crate: {}",
            crate_name
        );
    }

    /// Property: Metadata collection includes publication history
    ///
    /// For any crate name, the metadata collection system SHALL include
    /// publication history in the collected metadata.
    #[test]
    fn prop_metadata_includes_publication_history(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Verify publication history is present
        assert!(
            !metadata.publication_history.is_empty(),
            "Publication history should not be empty for crate: {}",
            crate_name
        );

        // Verify each publication record has valid data
        for record in &metadata.publication_history {
            assert!(
                !record.version.is_empty(),
                "Version should not be empty in publication history for crate: {}",
                crate_name
            );

            // Verify version looks like a semantic version
            assert!(
                record.version.contains('.'),
                "Version should be semantic version for crate: {}",
                crate_name
            );
        }
    }

    /// Property: Metadata collection is consistent across calls
    ///
    /// For any crate name, calling metadata collection multiple times
    /// SHALL return consistent results (due to caching).
    #[test]
    fn prop_metadata_collection_consistent(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let metadata1 = client
            .fetch_metadata(&crate_name)
            .expect("First fetch should succeed");

        let metadata2 = client
            .fetch_metadata(&crate_name)
            .expect("Second fetch should succeed");

        // Verify consistency
        assert_eq!(
            metadata1.maintainer, metadata2.maintainer,
            "Maintainer should be consistent for crate: {}",
            crate_name
        );
        assert_eq!(
            metadata1.repository_url, metadata2.repository_url,
            "Repository URL should be consistent for crate: {}",
            crate_name
        );
        assert_eq!(
            metadata1.publication_history.len(),
            metadata2.publication_history.len(),
            "Publication history length should be consistent for crate: {}",
            crate_name
        );
    }

    /// Property: Metadata serialization roundtrips
    ///
    /// For any collected metadata, serializing and deserializing
    /// SHALL produce equivalent metadata.
    #[test]
    fn prop_metadata_serialization_roundtrip(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        let original_metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Serialize to JSON
        let json = serde_json::to_string(&original_metadata)
            .expect("Serialization should succeed");

        // Deserialize back
        let deserialized_metadata: CrateMetadata = serde_json::from_str(&json)
            .expect("Deserialization should succeed");

        // Verify equivalence
        assert_eq!(
            original_metadata.maintainer, deserialized_metadata.maintainer,
            "Maintainer should match after roundtrip for crate: {}",
            crate_name
        );
        assert_eq!(
            original_metadata.repository_url, deserialized_metadata.repository_url,
            "Repository URL should match after roundtrip for crate: {}",
            crate_name
        );
        assert_eq!(
            original_metadata.publication_history.len(),
            deserialized_metadata.publication_history.len(),
            "Publication history should match after roundtrip for crate: {}",
            crate_name
        );
    }

    /// Property: Metadata can be used for assessment
    ///
    /// For any collected metadata, the security assessor SHALL be able
    /// to assess the crate without errors.
    #[test]
    fn prop_metadata_usable_for_assessment(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();
        let assessor = DefaultSecurityAssessor::new();

        let metadata = client
            .fetch_metadata(&crate_name)
            .expect("Metadata fetch should succeed");

        // Verify assessment can be performed
        let assessment = assessor
            .assess(&crate_name, &metadata)
            .expect("Assessment should succeed");

        // Verify assessment has valid data
        assert!(
            assessment.reputation_score <= 100,
            "Reputation score should be <= 100 for crate: {}",
            crate_name
        );

        // Verify maintenance status is valid
        match assessment.maintenance_status {
            MaintenanceStatus::Active
            | MaintenanceStatus::Maintained
            | MaintenanceStatus::Dormant
            | MaintenanceStatus::Abandoned => {
                // Valid status
            }
        }
    }

    /// Property: Metadata collection handles edge cases
    ///
    /// For any crate name (including edge cases), the metadata collection
    /// system SHALL handle them gracefully without panicking.
    #[test]
    fn prop_metadata_collection_handles_edge_cases(
        crate_name in r"[a-z0-9_-]{1,50}",
    ) {
        let client = DefaultCratesIoClient::new();

        // Should not panic, even for unusual crate names
        let result = client.fetch_metadata(&crate_name);

        // Result should be either Ok or Err, but not panic
        match result {
            Ok(metadata) => {
                // Verify basic invariants
                assert!(!metadata.maintainer.is_empty());
                assert!(!metadata.repository_url.is_empty());
            }
            Err(_) => {
                // Error is acceptable for invalid crate names
            }
        }
    }

    /// Property: Metadata collection cache works correctly
    ///
    /// For any crate name, the metadata collection cache SHALL return
    /// the same instance on subsequent calls.
    #[test]
    fn prop_metadata_cache_consistency(
        crate_name in crate_name_strategy(),
    ) {
        let client = DefaultCratesIoClient::new();

        // First fetch
        let metadata1 = client
            .fetch_metadata(&crate_name)
            .expect("First fetch should succeed");

        // Second fetch (should come from cache)
        let metadata2 = client
            .fetch_metadata(&crate_name)
            .expect("Second fetch should succeed");

        // Verify they are identical
        assert_eq!(
            metadata1.maintainer, metadata2.maintainer,
            "Cached metadata should be identical"
        );
        assert_eq!(
            metadata1.repository_url, metadata2.repository_url,
            "Cached metadata should be identical"
        );
    }
}
