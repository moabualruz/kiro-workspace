//! Property-based tests for domain entities
//!
//! **Feature: M3.F9 - Modular Layered Architecture**
//! **Property 2: Single Layer Classification**
//! **Validates: Requirements F9-1, F9-3**
//!
//! These tests verify that domain entities maintain invariants across operations
//! and that invalid states are unrepresentable.

use proptest::prelude::*;
use workspace_tools::domain::prelude::*;

// Strategy for generating valid workspace IDs
fn valid_id_strategy() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9_-]{1,50}".prop_map(|s| s.to_string())
}

// Strategy for generating valid names
fn valid_name_strategy() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9 _-]{1,100}".prop_map(|s| s.to_string())
}



proptest! {
    /// Property 2.1: Workspace entities maintain identity invariant
    ///
    /// For any valid workspace, the ID should always be retrievable and non-empty.
    #[test]
    fn prop_workspace_identity_invariant(
        id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let workspace = Workspace::new(id.clone(), name).expect("Valid workspace creation");
        
        // Identity should be preserved
        prop_assert_eq!(workspace.id(), id);
        
        // Identity should never be empty
        prop_assert!(!workspace.id().is_empty());
    }

    /// Property 2.2: Workspace validation succeeds for valid entities
    ///
    /// For any valid workspace, validation should always succeed.
    #[test]
    fn prop_workspace_validation_succeeds(
        id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let workspace = Workspace::new(id, name).expect("Valid workspace creation");
        
        // Validation should succeed for valid entities
        prop_assert!(workspace.validate().is_ok());
    }

    /// Property 2.3: Workspace rejects empty IDs
    ///
    /// For any workspace creation with empty ID, it should fail.
    #[test]
    fn prop_workspace_rejects_empty_id(name in valid_name_strategy()) {
        let result = Workspace::new(String::new(), name);
        
        // Empty ID should be rejected
        prop_assert!(result.is_err());
    }

    /// Property 2.4: Workspace rejects empty names
    ///
    /// For any workspace creation with empty name, it should fail.
    #[test]
    fn prop_workspace_rejects_empty_name(id in valid_id_strategy()) {
        let result = Workspace::new(id, String::new());
        
        // Empty name should be rejected
        prop_assert!(result.is_err());
    }

    /// Property 2.5: Workspace rejects names exceeding 255 characters
    ///
    /// For any workspace creation with name exceeding 255 characters, it should fail.
    #[test]
    fn prop_workspace_rejects_long_names(id in valid_id_strategy()) {
        let long_name = "a".repeat(256);
        let result = Workspace::new(id, long_name);
        
        // Long names should be rejected
        prop_assert!(result.is_err());
    }

    /// Property 2.6: Project entities maintain identity and parent invariants
    ///
    /// For any valid project, both ID and workspace ID should be retrievable and non-empty.
    #[test]
    fn prop_project_identity_invariant(
        id in valid_id_strategy(),
        workspace_id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let project = Project::new(id.clone(), workspace_id.clone(), name)
            .expect("Valid project creation");
        
        // Identity should be preserved
        prop_assert_eq!(project.id(), id);
        prop_assert_eq!(project.workspace_id(), workspace_id);
        
        // Identities should never be empty
        prop_assert!(!project.id().is_empty());
        prop_assert!(!project.workspace_id().is_empty());
    }

    /// Property 2.7: Project validation succeeds for valid entities
    ///
    /// For any valid project, validation should always succeed.
    #[test]
    fn prop_project_validation_succeeds(
        id in valid_id_strategy(),
        workspace_id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let project = Project::new(id, workspace_id, name)
            .expect("Valid project creation");
        
        // Validation should succeed for valid entities
        prop_assert!(project.validate().is_ok());
    }

    /// Property 2.8: Project rejects empty workspace ID
    ///
    /// For any project creation with empty workspace ID, it should fail.
    #[test]
    fn prop_project_rejects_empty_workspace_id(
        id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let result = Project::new(id, String::new(), name);
        
        // Empty workspace ID should be rejected
        prop_assert!(result.is_err());
    }

    /// Property 2.9: Template entities maintain identity and parent invariants
    ///
    /// For any valid template, ID, project ID should be retrievable and non-empty.
    #[test]
    fn prop_template_identity_invariant(
        id in valid_id_strategy(),
        project_id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let template = Template::new(id.clone(), project_id.clone(), name)
            .expect("Valid template creation");
        
        // Identity should be preserved
        prop_assert_eq!(template.id(), id);
        prop_assert_eq!(template.project_id(), project_id);
        
        // Identities should never be empty
        prop_assert!(!template.id().is_empty());
        prop_assert!(!template.project_id().is_empty());
    }

    /// Property 2.10: Template validation succeeds for valid entities
    ///
    /// For any valid template, validation should always succeed.
    #[test]
    fn prop_template_validation_succeeds(
        id in valid_id_strategy(),
        project_id in valid_id_strategy(),
        name in valid_name_strategy()
    ) {
        let template = Template::new(id, project_id, name)
            .expect("Valid template creation");
        
        // Validation should succeed for valid entities
        prop_assert!(template.validate().is_ok());
    }

    /// Property 2.11: Value objects maintain immutability
    ///
    /// For any valid Identity value object, it should be comparable and hashable.
    #[test]
    fn prop_identity_value_object_immutability(value in valid_id_strategy()) {
        let id1 = Identity::new(value.clone()).expect("Valid identity");
        let id2 = Identity::new(value.clone()).expect("Valid identity");
        
        // Value objects should be equal if values are equal
        prop_assert_eq!(&id1, &id2);
        
        // Value objects should be hashable
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(id1);
        set.insert(id2);
        
        // Both should hash to the same value
        prop_assert_eq!(set.len(), 1);
    }

    /// Property 2.12: Namespace value objects validate format
    ///
    /// For any valid namespace, it should only contain alphanumeric, hyphens, and underscores.
    #[test]
    fn prop_namespace_format_validation(value in r"[a-zA-Z0-9_-]{1,50}") {
        let namespace = Namespace::new(value.clone()).expect("Valid namespace");
        
        // Namespace should be retrievable
        prop_assert_eq!(namespace.as_str(), &value);
        
        // All characters should be valid
        for c in value.chars() {
            prop_assert!(c.is_alphanumeric() || c == '-' || c == '_');
        }
    }

    /// Property 2.13: Version value objects maintain semantic versioning
    ///
    /// For any valid version, it should be parseable and comparable.
    #[test]
    fn prop_version_semantic_versioning(major in 0u32..100, minor in 0u32..100, patch in 0u32..100) {
        let version = Version::new(major, minor, patch);
        
        // Version should be retrievable
        prop_assert_eq!(version.major(), major);
        prop_assert_eq!(version.minor(), minor);
        prop_assert_eq!(version.patch(), patch);
        
        // Version should be comparable
        let version2 = Version::new(major, minor, patch);
        prop_assert_eq!(version, version2);
    }

    /// Property 2.14: Version parsing round-trip
    ///
    /// For any valid version, parsing its string representation should produce the same version.
    #[test]
    fn prop_version_parsing_round_trip(major in 0u32..100, minor in 0u32..100, patch in 0u32..100) {
        let version = Version::new(major, minor, patch);
        let version_str = version.to_string();
        let parsed = Version::parse(&version_str).expect("Valid version string");
        
        // Round-trip should preserve version
        prop_assert_eq!(version, parsed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_creation_success() {
        let workspace = Workspace::new("ws-1".to_string(), "My Workspace".to_string())
            .expect("Valid workspace");
        
        assert_eq!(workspace.id(), "ws-1");
        assert_eq!(workspace.name(), "My Workspace");
        assert!(workspace.validate().is_ok());
    }

    #[test]
    fn test_workspace_creation_empty_id() {
        let result = Workspace::new(String::new(), "My Workspace".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_workspace_creation_empty_name() {
        let result = Workspace::new("ws-1".to_string(), String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_project_creation_success() {
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "My Project".to_string(),
        )
        .expect("Valid project");
        
        assert_eq!(project.id(), "proj-1");
        assert_eq!(project.workspace_id(), "ws-1");
        assert_eq!(project.name(), "My Project");
        assert!(project.validate().is_ok());
    }

    #[test]
    fn test_template_creation_success() {
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "My Template".to_string(),
        )
        .expect("Valid template");
        
        assert_eq!(template.id(), "tmpl-1");
        assert_eq!(template.project_id(), "proj-1");
        assert_eq!(template.name(), "My Template");
        assert!(template.validate().is_ok());
    }

    #[test]
    fn test_identity_value_object() {
        let id = Identity::new("test-id".to_string()).expect("Valid identity");
        assert_eq!(id.as_str(), "test-id");
    }

    #[test]
    fn test_identity_rejects_empty() {
        let result = Identity::new(String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_namespace_value_object() {
        let ns = Namespace::new("my-namespace".to_string()).expect("Valid namespace");
        assert_eq!(ns.as_str(), "my-namespace");
    }

    #[test]
    fn test_namespace_rejects_invalid_chars() {
        let result = Namespace::new("my namespace!".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_version_creation() {
        let version = Version::new(1, 2, 3);
        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 2);
        assert_eq!(version.patch(), 3);
        assert_eq!(version.to_string(), "1.2.3");
    }

    #[test]
    fn test_version_parsing() {
        let version = Version::parse("1.2.3").expect("Valid version");
        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 2);
        assert_eq!(version.patch(), 3);
    }

    #[test]
    fn test_version_parsing_invalid() {
        let result = Version::parse("1.2");
        assert!(result.is_err());
    }
}
