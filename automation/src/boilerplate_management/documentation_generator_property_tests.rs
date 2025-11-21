//! Property-based tests for documentation generator
//!
//! These tests verify correctness properties for documentation generation.

#[cfg(test)]
mod tests {
    use crate::boilerplate_management::{
        DocumentationGenerator, GeneratedProject, ProjectStructure,
    };
    use proptest::prelude::*;

    /// Strategy for generating boilerplate names
    fn boilerplate_name_strategy() -> impl Strategy<Value = String> {
        r"[A-Z][a-z]{2,20}"
            .prop_map(|s| format!("Boilerplate {}", s))
    }

    /// Strategy for generating feature lists
    fn feature_list_strategy() -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec(
            prop_oneof![
                Just("security".to_string()),
                Just("compliance".to_string()),
                Just("monitoring".to_string()),
                Just("multi-tenancy".to_string()),
            ],
            0..4,
        )
    }

    /// Strategy for generating generated projects
    fn generated_project_strategy() -> impl Strategy<Value = GeneratedProject> {
        (feature_list_strategy(), 0..10u32)
            .prop_map(|(features, seed)| GeneratedProject {
                root_path: format!("./project-{}", seed),
                structure: ProjectStructure {
                    root: format!("project-{}", seed),
                    directories: vec!["src".to_string(), "config".to_string()],
                },
                configuration_files: vec![],
                source_files: vec![],
                documentation_files: vec![],
                cicd_files: vec![],
                applied_standards: features,
                compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
            })
    }

    /// Property 4: Documentation Presence
    ///
    /// For any generated enterprise project, comprehensive documentation SHALL be
    /// present covering architecture, features, security, compliance, and deployment guidance.
    ///
    /// **Validates: Requirements F7-2-4.1, F7-2-4.2, F7-2-4.3**
    proptest! {
        #[test]
        fn prop_documentation_presence(
            project in generated_project_strategy(),
            boilerplate_name in boilerplate_name_strategy(),
        ) {
            let docs = DocumentationGenerator::generate_documentation(&project, &boilerplate_name)
                .unwrap();

            // Verify that all required documentation files are present
            let required_docs = vec![
                "docs/ARCHITECTURE.md",
                "docs/FEATURES.md",
                "docs/SECURITY.md",
                "docs/COMPLIANCE.md",
                "docs/DEPLOYMENT.md",
                "docs/OPERATIONS.md",
                "docs/TROUBLESHOOTING.md",
                "docs/CODE_DOCUMENTATION.md",
                "README.md",
            ];

            for required_doc in &required_docs {
                prop_assert!(
                    docs.iter().any(|d| d.path == *required_doc),
                    "Missing required documentation: {}",
                    required_doc
                );
            }

            // Verify that all documentation files have content
            for doc in &docs {
                prop_assert!(
                    !doc.content.is_empty(),
                    "Documentation file {} has no content",
                    doc.path
                );
            }

            // Verify that documentation count is correct
            prop_assert_eq!(
                docs.len(),
                required_docs.len(),
                "Documentation count should match required docs"
            );
        }
    }

    /// Property: Documentation Content Consistency
    ///
    /// For any boilerplate, generating documentation multiple times should produce
    /// identical content.
    ///
    /// **Validates: Requirements F7-2-4.1, F7-2-4.2, F7-2-4.3**
    proptest! {
        #[test]
        fn prop_documentation_consistency(
            project in generated_project_strategy(),
            boilerplate_name in boilerplate_name_strategy(),
        ) {
            // Generate documentation first time
            let docs1 = DocumentationGenerator::generate_documentation(&project, &boilerplate_name)
                .unwrap();

            // Generate documentation second time
            let docs2 = DocumentationGenerator::generate_documentation(&project, &boilerplate_name)
                .unwrap();

            // Verify that both generations produce identical results
            prop_assert_eq!(
                docs1.len(),
                docs2.len(),
                "Documentation count should be identical"
            );

            // Verify that all documentation files are identical
            for (doc1, doc2) in docs1.iter().zip(docs2.iter()) {
                prop_assert_eq!(
                    &doc1.path, &doc2.path,
                    "Documentation file paths should be identical"
                );
                prop_assert_eq!(
                    &doc1.content, &doc2.content,
                    "Documentation content should be identical for {}",
                    doc1.path
                );
            }
        }
    }

    /// Property: Documentation Completeness
    ///
    /// For any generated project, all documentation files should contain relevant
    /// information about the project's features and configuration.
    ///
    /// **Validates: Requirements F7-2-4.1, F7-2-4.2, F7-2-4.3**
    proptest! {
        #[test]
        fn prop_documentation_completeness(
            project in generated_project_strategy(),
            boilerplate_name in boilerplate_name_strategy(),
        ) {
            let docs = DocumentationGenerator::generate_documentation(&project, &boilerplate_name)
                .unwrap();

            // Verify that README contains boilerplate name
            let readme = docs.iter().find(|d| d.path == "README.md").unwrap();
            prop_assert!(
                readme.content.contains(&boilerplate_name),
                "README should contain boilerplate name"
            );

            // Verify that FEATURES documentation mentions applied standards
            let features_doc = docs.iter().find(|d| d.path == "docs/FEATURES.md").unwrap();
            for feature in &project.applied_standards {
                prop_assert!(
                    features_doc.content.contains(feature),
                    "Features documentation should mention {}",
                    feature
                );
            }

            // Verify that all documentation files have meaningful content
            for doc in &docs {
                prop_assert!(
                    doc.content.len() > 50,
                    "Documentation file {} should have meaningful content",
                    doc.path
                );
            }
        }
    }
}
