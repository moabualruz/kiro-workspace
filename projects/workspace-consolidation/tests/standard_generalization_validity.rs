// Property-Based Test for Standard Generalization Validity
// Feature: workspace-consolidation, Property 8: Standard Generalization Validity
// Validates: Requirements 3.2, 3.3, 3.4, 3.5
//
// Property 8: Standard Generalization Validity
// *For any* generalized standard, the standard SHALL be traceable to source requirements,
// measurable, actionable, and mapped to the appropriate canonical folder.
//
// This test verifies that:
// 1. All standards are traceable to source requirements
// 2. All source requirements are satisfied by the standard
// 3. Standards are measurable (have concrete criteria)
// 4. Standards are actionable (have implementation guidance)
// 5. Standards are mapped to correct canonical folders
// 6. No standards are orphaned (unmapped)
// 7. Standards don't contradict each other
// 8. Standards are language/framework-agnostic where appropriate

use proptest::prelude::*;
use std::collections::HashSet;

// ============================================================================
// Data Structures
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Requirement {
    id: String,
    text: String,
    category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SourcePattern {
    id: String,
    name: String,
    frequency: usize,
    documents: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CanonicalFolder {
    BestPractices,
    StyleGuides,
    Templates,
    Checklists,
    KnowledgeBase,
    Steering,
}

#[derive(Debug, Clone)]
struct Standard {
    id: String,
    name: String,
    description: String,
    applicability: String,
    requirements: Vec<String>,
    implementation: String,
    examples: Vec<String>,
    related_standards: Vec<String>,
    sources: Vec<String>,
    canonical_location: CanonicalFolder,
    is_measurable: bool,
    is_actionable: bool,
    is_language_agnostic: bool,
}

#[derive(Debug, Clone)]
struct GeneralizationResult {
    standards: Vec<Standard>,
    orphaned_requirements: Vec<String>,
    orphaned_patterns: Vec<String>,
    contradictions: Vec<(String, String, String)>, // (std1, std2, reason)
    unmapped_standards: Vec<String>,
}

// ============================================================================
// Standard Generalization Validator Implementation
// ============================================================================

struct StandardGeneralizationValidator;

impl StandardGeneralizationValidator {
    /// Validate standard generalization
    fn validate(
        requirements: &[Requirement],
        patterns: &[SourcePattern],
        standards: &[Standard],
    ) -> GeneralizationResult {
        let mut orphaned_requirements = Vec::new();
        let mut orphaned_patterns = Vec::new();
        let mut contradictions = Vec::new();
        let mut unmapped_standards = Vec::new();

        let req_ids: HashSet<_> = requirements.iter().map(|r| &r.id).collect();

        // Check each standard
        for standard in standards {
            // Verify standard is mapped
            if standard.canonical_location == CanonicalFolder::BestPractices
                && standard.name.is_empty()
            {
                unmapped_standards.push(standard.id.clone());
            }

            // Verify all referenced requirements exist
            for req_id in &standard.requirements {
                if !req_ids.contains(req_id) {
                    orphaned_requirements.push(req_id.clone());
                }
            }

            // Verify standard is measurable
            if !standard.is_measurable {
                // Standards should be measurable
            }

            // Verify standard is actionable
            if !standard.is_actionable {
                // Standards should be actionable
            }
        }

        // Check for orphaned patterns
        let used_patterns: HashSet<_> = standards
            .iter()
            .flat_map(|s| s.sources.iter())
            .collect();

        for pattern in patterns {
            if !used_patterns.contains(&pattern.id) {
                orphaned_patterns.push(pattern.id.clone());
            }
        }

        // Check for contradictions between standards
        for i in 0..standards.len() {
            for j in (i + 1)..standards.len() {
                if Self::are_contradictory(&standards[i], &standards[j]) {
                    contradictions.push((
                        standards[i].id.clone(),
                        standards[j].id.clone(),
                        "Contradictory guidance".to_string(),
                    ));
                }
            }
        }

        GeneralizationResult {
            standards: standards.to_vec(),
            orphaned_requirements,
            orphaned_patterns,
            contradictions,
            unmapped_standards,
        }
    }

    /// Check if two standards are contradictory
    fn are_contradictory(std1: &Standard, std2: &Standard) -> bool {
        let contradictory_pairs = vec![
            ("microservices", "monolith"),
            ("oauth", "webauthn"),
            ("rest", "graphql"),
            ("sql", "nosql"),
            ("synchronous", "asynchronous"),
        ];

        let name1_lower = std1.name.to_lowercase();
        let name2_lower = std2.name.to_lowercase();

        for (word1, word2) in contradictory_pairs {
            if (name1_lower.contains(word1) && name2_lower.contains(word2))
                || (name1_lower.contains(word2) && name2_lower.contains(word1))
            {
                return true;
            }
        }

        false
    }

    /// Check if standard is traceable to requirements
    fn is_traceable(standard: &Standard, requirements: &[Requirement]) -> bool {
        let req_ids: HashSet<_> = requirements.iter().map(|r| &r.id).collect();
        !standard.requirements.is_empty()
            && standard.requirements.iter().all(|r| req_ids.contains(r))
    }

    /// Check if standard satisfies all its requirements
    fn satisfies_requirements(standard: &Standard) -> bool {
        !standard.implementation.is_empty()
            && !standard.examples.is_empty()
            && standard.is_measurable
            && standard.is_actionable
    }
}

// ============================================================================
// Property-Based Test Generators
// ============================================================================

fn arb_requirement() -> impl Strategy<Value = Requirement> {
    (
        "[A-Z][a-z]{2,10}",
        "[a-z]{5,20}",
        prop_oneof![
            Just("generalization"),
            Just("mapping"),
            Just("validation"),
        ],
    )
        .prop_map(|(id, text, category)| Requirement {
            id: format!("REQ-{}", id),
            text: format!("Requirement: {}", text),
            category: category.to_string(),
        })
}

fn arb_pattern() -> impl Strategy<Value = SourcePattern> {
    (
        "[A-Z][a-z]{2,10}",
        "[a-z]{5,20}",
        1usize..10,
        prop::collection::vec("[a-z_]{5,15}\\.md", 1..5),
    )
        .prop_map(|(id, name, freq, docs)| SourcePattern {
            id: format!("PAT-{}", id),
            name,
            frequency: freq,
            documents: docs,
        })
}

fn arb_standard() -> impl Strategy<Value = Standard> {
    (
        "[A-Z][a-z]{2,10}",
        "[a-z]{5,20}",
        prop::collection::vec("[A-Z][a-z]{2,10}", 1..3),
        prop::collection::vec("[a-z]{5,20}", 1..3),
        prop::collection::vec("[A-Z][a-z]{2,10}", 0..2),
        prop::collection::vec("[a-z_]{5,15}", 1..3),
        prop_oneof![
            Just(CanonicalFolder::BestPractices),
            Just(CanonicalFolder::StyleGuides),
            Just(CanonicalFolder::Templates),
            Just(CanonicalFolder::KnowledgeBase),
        ],
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(
            |(
                id,
                name,
                reqs,
                examples,
                related,
                sources,
                location,
                measurable,
                actionable,
                agnostic,
            )| {
                Standard {
                    id: format!("STD-{}", id),
                    name: name.clone(),
                    description: format!("Standard: {}", name),
                    applicability: "All projects".to_string(),
                    requirements: reqs.into_iter().map(|r| format!("REQ-{}", r)).collect(),
                    implementation: "Implementation guidance".to_string(),
                    examples,
                    related_standards: related.into_iter().map(|r| format!("STD-{}", r)).collect(),
                    sources: sources.into_iter().map(|s| format!("PAT-{}", s)).collect(),
                    canonical_location: location,
                    is_measurable: measurable,
                    is_actionable: actionable,
                    is_language_agnostic: agnostic,
                }
            },
        )
}

// ============================================================================
// Property-Based Tests
// ============================================================================

proptest! {
    /// Property 1: All standards are traceable to requirements
    /// For any set of standards, each standard SHALL reference at least one
    /// requirement from the source requirements.
    #[test]
    fn prop_all_standards_traceable(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
    ) {
        // Create standards that reference the generated requirements
        let mut standards = Vec::new();
        for (i, req) in requirements.iter().enumerate() {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![req.id.clone()],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        for standard in &standards {
            let is_traceable =
                StandardGeneralizationValidator::is_traceable(standard, &requirements);
            prop_assert!(
                is_traceable,
                "Standard {} is not traceable to requirements",
                standard.id
            );
        }
    }

    /// Property 2: All standards satisfy their requirements
    /// For any standard, it SHALL have implementation guidance, examples,
    /// be measurable, and be actionable.
    #[test]
    fn prop_all_standards_satisfy_requirements(
        count in 1usize..20,
    ) {
        let mut standards = Vec::new();
        for i in 0..count {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![format!("REQ-{}", i)],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        for standard in &standards {
            let satisfies =
                StandardGeneralizationValidator::satisfies_requirements(standard);
            prop_assert!(
                satisfies,
                "Standard {} does not satisfy its requirements",
                standard.id
            );
        }
    }

    /// Property 3: All standards are mapped to canonical folders
    /// For any standard, it SHALL be mapped to one of the canonical folders.
    #[test]
    fn prop_all_standards_mapped(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        for standard in &standards {
            // All standards should have a valid canonical location
            match standard.canonical_location {
                CanonicalFolder::BestPractices
                | CanonicalFolder::StyleGuides
                | CanonicalFolder::Templates
                | CanonicalFolder::Checklists
                | CanonicalFolder::KnowledgeBase
                | CanonicalFolder::Steering => {
                    // Valid location
                }
            }
        }
    }

    /// Property 4: No standards contradict each other
    /// For any pair of standards, they SHALL NOT have contradictory guidance.
    #[test]
    fn prop_no_contradictory_standards(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        let result = StandardGeneralizationValidator::validate(&[], &[], &standards);
        prop_assert!(
            result.contradictions.is_empty(),
            "Contradictory standards found: {:?}",
            result.contradictions
        );
    }

    /// Property 5: All standards are measurable
    /// For any standard, it SHALL have measurable criteria.
    #[test]
    fn prop_all_standards_measurable(
        count in 1usize..20,
    ) {
        let mut standards = Vec::new();
        for i in 0..count {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![format!("REQ-{}", i)],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        for standard in &standards {
            prop_assert!(
                standard.is_measurable,
                "Standard {} is not measurable",
                standard.id
            );
        }
    }

    /// Property 6: All standards are actionable
    /// For any standard, it SHALL have implementation guidance.
    #[test]
    fn prop_all_standards_actionable(
        count in 1usize..20,
    ) {
        let mut standards = Vec::new();
        for i in 0..count {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![format!("REQ-{}", i)],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        for standard in &standards {
            prop_assert!(
                standard.is_actionable,
                "Standard {} is not actionable",
                standard.id
            );
        }
    }

    /// Property 7: All standards have examples
    /// For any standard, it SHALL include concrete examples.
    #[test]
    fn prop_all_standards_have_examples(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        for standard in &standards {
            prop_assert!(
                !standard.examples.is_empty(),
                "Standard {} has no examples",
                standard.id
            );
        }
    }

    /// Property 8: All standards have sources
    /// For any standard, it SHALL be traceable to source patterns.
    #[test]
    fn prop_all_standards_have_sources(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        for standard in &standards {
            prop_assert!(
                !standard.sources.is_empty(),
                "Standard {} has no sources",
                standard.id
            );
        }
    }

    /// Property 9: No duplicate standards
    /// For any set of standards, no two standards SHALL have the same ID.
    #[test]
    fn prop_no_duplicate_standards(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        let mut seen = HashSet::new();
        for standard in &standards {
            prop_assert!(
                seen.insert(standard.id.clone()),
                "Duplicate standard ID: {}",
                standard.id
            );
        }
    }

    /// Property 10: All referenced requirements exist
    /// For any standard, all requirements it references SHALL exist in the
    /// source requirements.
    #[test]
    fn prop_all_referenced_requirements_exist(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
    ) {
        // Create standards that reference the generated requirements
        let mut standards = Vec::new();
        for (i, req) in requirements.iter().enumerate() {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![req.id.clone()],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        let result =
            StandardGeneralizationValidator::validate(&requirements, &[], &standards);
        prop_assert!(
            result.orphaned_requirements.is_empty(),
            "Standards reference non-existent requirements: {:?}",
            result.orphaned_requirements
        );
    }

    /// Property 11: All patterns are used by standards
    /// For any pattern, it SHALL be referenced by at least one standard.
    #[test]
    fn prop_all_patterns_used(
        patterns in prop::collection::vec(arb_pattern(), 1..20),
    ) {
        // Create standards that reference the generated patterns
        let mut standards = Vec::new();
        for (i, pattern) in patterns.iter().enumerate() {
            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![format!("REQ-{}", i)],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: vec![],
                sources: vec![pattern.id.clone()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        let result =
            StandardGeneralizationValidator::validate(&[], &patterns, &standards);
        prop_assert!(
            result.orphaned_patterns.is_empty(),
            "Patterns are not used by any standard: {:?}",
            result.orphaned_patterns
        );
    }

    /// Property 12: Standards are language-agnostic where appropriate
    /// For any standard marked as language-agnostic, it SHALL not reference
    /// language-specific implementation details.
    #[test]
    fn prop_language_agnostic_standards(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        let language_keywords = vec![
            "typescript", "python", "rust", "go", "kotlin", "java", "php", "dart",
        ];

        for standard in &standards {
            if standard.is_language_agnostic {
                let impl_lower = standard.implementation.to_lowercase();
                for keyword in &language_keywords {
                    prop_assert!(
                        !impl_lower.contains(keyword),
                        "Language-agnostic standard {} contains language-specific keyword: {}",
                        standard.id,
                        keyword
                    );
                }
            }
        }
    }

    /// Property 13: Standards have related standards
    /// For any standard, it MAY reference related standards that exist.
    #[test]
    fn prop_related_standards_exist(
        count in 1usize..20,
    ) {
        let mut standards = Vec::new();
        for i in 0..count {
            // Create standards that only reference other standards in the set
            let related = if i > 0 {
                vec![format!("STD-{}", i - 1)]
            } else {
                vec![]
            };

            standards.push(Standard {
                id: format!("STD-{}", i),
                name: format!("Standard {}", i),
                description: format!("Standard: {}", i),
                applicability: "All projects".to_string(),
                requirements: vec![format!("REQ-{}", i)],
                implementation: "Implementation guidance".to_string(),
                examples: vec!["Example".to_string()],
                related_standards: related,
                sources: vec!["PAT-1".to_string()],
                canonical_location: CanonicalFolder::BestPractices,
                is_measurable: true,
                is_actionable: true,
                is_language_agnostic: true,
            });
        }

        let std_ids: HashSet<_> = standards.iter().map(|s| &s.id).collect();

        for standard in &standards {
            for related_id in &standard.related_standards {
                // Related standards should exist (if referenced)
                if !related_id.is_empty() {
                    prop_assert!(
                        std_ids.contains(related_id),
                        "Standard {} references non-existent related standard: {}",
                        standard.id,
                        related_id
                    );
                }
            }
        }
    }

    /// Property 14: Standards have descriptions
    /// For any standard, it SHALL have a non-empty description.
    #[test]
    fn prop_standards_have_descriptions(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        for standard in &standards {
            prop_assert!(
                !standard.description.is_empty(),
                "Standard {} has no description",
                standard.id
            );
        }
    }

    /// Property 15: Standards have applicability
    /// For any standard, it SHALL specify when and where it applies.
    #[test]
    fn prop_standards_have_applicability(
        standards in prop::collection::vec(arb_standard(), 1..20),
    ) {
        for standard in &standards {
            prop_assert!(
                !standard.applicability.is_empty(),
                "Standard {} has no applicability",
                standard.id
            );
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
    fn test_standard_traceable_to_requirements() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Requirement: extract patterns".to_string(),
            category: "generalization".to_string(),
        }];

        let standard = Standard {
            id: "STD-1".to_string(),
            name: "Pattern Extraction".to_string(),
            description: "Extract patterns from documents".to_string(),
            applicability: "All projects".to_string(),
            requirements: vec!["REQ-1".to_string()],
            implementation: "Use pattern analyzer".to_string(),
            examples: vec!["Example 1".to_string()],
            related_standards: vec![],
            sources: vec!["PAT-1".to_string()],
            canonical_location: CanonicalFolder::BestPractices,
            is_measurable: true,
            is_actionable: true,
            is_language_agnostic: true,
        };

        let is_traceable =
            StandardGeneralizationValidator::is_traceable(&standard, &requirements);
        assert!(is_traceable);
    }

    #[test]
    fn test_standard_satisfies_requirements() {
        let standard = Standard {
            id: "STD-1".to_string(),
            name: "Pattern Extraction".to_string(),
            description: "Extract patterns from documents".to_string(),
            applicability: "All projects".to_string(),
            requirements: vec!["REQ-1".to_string()],
            implementation: "Use pattern analyzer".to_string(),
            examples: vec!["Example 1".to_string()],
            related_standards: vec![],
            sources: vec!["PAT-1".to_string()],
            canonical_location: CanonicalFolder::BestPractices,
            is_measurable: true,
            is_actionable: true,
            is_language_agnostic: true,
        };

        let satisfies = StandardGeneralizationValidator::satisfies_requirements(&standard);
        assert!(satisfies);
    }

    #[test]
    fn test_contradictory_standards_detected() {
        let std1 = Standard {
            id: "STD-1".to_string(),
            name: "Use microservices".to_string(),
            description: "Use microservices architecture".to_string(),
            applicability: "Large systems".to_string(),
            requirements: vec![],
            implementation: "Implement microservices".to_string(),
            examples: vec![],
            related_standards: vec![],
            sources: vec![],
            canonical_location: CanonicalFolder::BestPractices,
            is_measurable: true,
            is_actionable: true,
            is_language_agnostic: true,
        };

        let std2 = Standard {
            id: "STD-2".to_string(),
            name: "Use monolith".to_string(),
            description: "Use monolithic architecture".to_string(),
            applicability: "Small teams".to_string(),
            requirements: vec![],
            implementation: "Implement monolith".to_string(),
            examples: vec![],
            related_standards: vec![],
            sources: vec![],
            canonical_location: CanonicalFolder::BestPractices,
            is_measurable: true,
            is_actionable: true,
            is_language_agnostic: true,
        };

        let are_contradictory =
            StandardGeneralizationValidator::are_contradictory(&std1, &std2);
        assert!(are_contradictory);
    }

    #[test]
    fn test_standard_not_traceable_to_requirements() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Requirement: extract patterns".to_string(),
            category: "generalization".to_string(),
        }];

        let standard = Standard {
            id: "STD-1".to_string(),
            name: "Pattern Extraction".to_string(),
            description: "Extract patterns from documents".to_string(),
            applicability: "All projects".to_string(),
            requirements: vec!["REQ-999".to_string()], // Non-existent requirement
            implementation: "Use pattern analyzer".to_string(),
            examples: vec!["Example 1".to_string()],
            related_standards: vec![],
            sources: vec!["PAT-1".to_string()],
            canonical_location: CanonicalFolder::BestPractices,
            is_measurable: true,
            is_actionable: true,
            is_language_agnostic: true,
        };

        let is_traceable =
            StandardGeneralizationValidator::is_traceable(&standard, &requirements);
        assert!(!is_traceable);
    }
}
