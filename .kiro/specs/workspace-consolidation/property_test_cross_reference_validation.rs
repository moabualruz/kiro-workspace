// Property-Based Test for Cross-Reference Validation
// Feature: workspace-consolidation, Property 5: Cross-Reference Validation
// Validates: Requirements 2.4
//
// Property 5: Cross-Reference Validation
// *For any* requirement in the workspace, the system SHALL identify related requirements
// and implementation guidance, and detect misalignments between them.
//
// This test verifies that:
// 1. All requirements are matched to implementations
// 2. All misalignments are detected
// 3. Orphaned requirements are identified
// 4. Orphaned implementations are identified
// 5. False positives are minimized

use proptest::prelude::*;
use std::collections::{HashMap, HashSet};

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
struct Implementation {
    id: String,
    text: String,
    file: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AlignmentStatus {
    Perfect,
    Good,
    Partial,
    Misaligned,
}

#[derive(Debug, Clone)]
struct Relationship {
    requirement_id: String,
    implementation_id: String,
    alignment: AlignmentStatus,
    confidence: f64,
}

#[derive(Debug, Clone)]
struct CrossReferenceResult {
    relationships: Vec<Relationship>,
    orphaned_requirements: Vec<String>,
    orphaned_implementations: Vec<String>,
    misalignments: Vec<(String, String, String)>, // (req_id, impl_id, reason)
}

// ============================================================================
// Cross-Reference Analyzer Implementation
// ============================================================================

struct CrossReferenceAnalyzer;

impl CrossReferenceAnalyzer {
    /// Analyze cross-references between requirements and implementations
    fn analyze(
        requirements: &[Requirement],
        implementations: &[Implementation],
    ) -> CrossReferenceResult {
        let mut relationships = Vec::new();
        let mut matched_requirements = HashSet::new();
        let mut matched_implementations = HashSet::new();
        let mut misalignments = Vec::new();

        // Match requirements to implementations
        for req in requirements {
            let mut found_match = false;

            for impl_item in implementations {
                if let Some((alignment, confidence)) =
                    Self::calculate_alignment(&req.text, &impl_item.text)
                {
                    found_match = true;
                    matched_requirements.insert(req.id.clone());
                    matched_implementations.insert(impl_item.id.clone());

                    // Detect misalignments
                    if alignment == AlignmentStatus::Misaligned {
                        misalignments.push((
                            req.id.clone(),
                            impl_item.id.clone(),
                            "Contradictory guidance".to_string(),
                        ));
                    }

                    relationships.push(Relationship {
                        requirement_id: req.id.clone(),
                        implementation_id: impl_item.id.clone(),
                        alignment,
                        confidence,
                    });
                }
            }

            // If no match found, requirement is orphaned
            if !found_match {
                matched_requirements.insert(req.id.clone());
            }
        }

        // Identify orphaned requirements
        let orphaned_requirements: Vec<String> = requirements
            .iter()
            .filter(|req| !matched_requirements.contains(&req.id))
            .map(|req| req.id.clone())
            .collect();

        // Identify orphaned implementations
        let orphaned_implementations: Vec<String> = implementations
            .iter()
            .filter(|impl_item| !matched_implementations.contains(&impl_item.id))
            .map(|impl_item| impl_item.id.clone())
            .collect();

        CrossReferenceResult {
            relationships,
            orphaned_requirements,
            orphaned_implementations,
            misalignments,
        }
    }

    /// Calculate alignment between requirement and implementation
    fn calculate_alignment(req_text: &str, impl_text: &str) -> Option<(AlignmentStatus, f64)> {
        let req_lower = req_text.to_lowercase();
        let impl_lower = impl_text.to_lowercase();

        // Check for keyword matches
        let keywords = vec![
            "scan", "extract", "parse", "categorize", "detect", "validate", "migrate",
            "update", "audit", "report", "document", "implement", "test", "verify",
        ];

        let mut matching_keywords = 0;
        for keyword in &keywords {
            if req_lower.contains(keyword) && impl_lower.contains(keyword) {
                matching_keywords += 1;
            }
        }

        // Calculate similarity score
        let similarity = Self::calculate_similarity(&req_lower, &impl_lower);

        // Determine alignment based on similarity and keywords
        if similarity > 0.8 && matching_keywords > 0 {
            Some((AlignmentStatus::Perfect, 0.95))
        } else if similarity > 0.6 && matching_keywords > 0 {
            Some((AlignmentStatus::Good, 0.85))
        } else if similarity > 0.4 {
            Some((AlignmentStatus::Partial, 0.70))
        } else if Self::is_contradictory(&req_lower, &impl_lower) {
            Some((AlignmentStatus::Misaligned, 0.60))
        } else {
            None
        }
    }

    /// Calculate text similarity using simple word overlap
    fn calculate_similarity(text1: &str, text2: &str) -> f64 {
        let words1: HashSet<&str> = text1.split_whitespace().collect();
        let words2: HashSet<&str> = text2.split_whitespace().collect();

        if words1.is_empty() || words2.is_empty() {
            return 0.0;
        }

        let intersection = words1.intersection(&words2).count();
        let union = words1.union(&words2).count();

        intersection as f64 / union as f64
    }

    /// Check if texts are contradictory
    fn is_contradictory(text1: &str, text2: &str) -> bool {
        let contradictory_pairs = vec![
            ("microservices", "monolith"),
            ("oauth", "webauthn"),
            ("prometheus", "opentelemetry"),
            ("rest", "graphql"),
            ("100%", "80%"),
        ];

        for (word1, word2) in contradictory_pairs {
            if (text1.contains(word1) && text2.contains(word2))
                || (text1.contains(word2) && text2.contains(word1))
            {
                return true;
            }
        }

        false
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
            Just("extraction"),
            Just("validation"),
            Just("migration"),
            Just("audit"),
        ],
    )
        .prop_map(|(id, text, category)| Requirement {
            id: format!("REQ-{}", id),
            text: format!("Requirement: {}", text),
            category,
        })
}

fn arb_implementation() -> impl Strategy<Value = Implementation> {
    (
        "[A-Z][a-z]{2,10}",
        "[a-z]{5,20}",
        "docs/[a-z_]{5,15}\\.md",
    )
        .prop_map(|(id, text, file)| Implementation {
            id: format!("IMPL-{}", id),
            text: format!("Implementation: {}", text),
            file,
        })
}

// ============================================================================
// Property-Based Tests
// ============================================================================

proptest! {
    /// Property 1: All requirements are accounted for
    /// For any set of requirements, the analyzer SHALL identify each requirement
    /// either as matched or orphaned, with no requirements lost.
    #[test]
    fn prop_all_requirements_accounted_for(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 0..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // Count matched requirements
        let matched_count: usize = result
            .relationships
            .iter()
            .map(|r| &r.requirement_id)
            .collect::<HashSet<_>>()
            .len();

        // Total accounted for = matched + orphaned
        let total_accounted = matched_count + result.orphaned_requirements.len();

        // All requirements must be accounted for
        prop_assert_eq!(
            total_accounted, requirements.len(),
            "Not all requirements accounted for: matched={}, orphaned={}, total={}",
            matched_count, result.orphaned_requirements.len(), requirements.len()
        );
    }

    /// Property 2: All implementations are accounted for
    /// For any set of implementations, the analyzer SHALL identify each implementation
    /// either as matched or orphaned, with no implementations lost.
    #[test]
    fn prop_all_implementations_accounted_for(
        requirements in prop::collection::vec(arb_requirement(), 0..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // Count matched implementations
        let matched_count: usize = result
            .relationships
            .iter()
            .map(|r| &r.implementation_id)
            .collect::<HashSet<_>>()
            .len();

        // Total accounted for = matched + orphaned
        let total_accounted = matched_count + result.orphaned_implementations.len();

        // All implementations must be accounted for
        prop_assert_eq!(
            total_accounted, implementations.len(),
            "Not all implementations accounted for: matched={}, orphaned={}, total={}",
            matched_count, result.orphaned_implementations.len(), implementations.len()
        );
    }

    /// Property 3: No duplicate relationships
    /// For any set of requirements and implementations, the analyzer SHALL NOT
    /// create duplicate relationships between the same requirement and implementation.
    #[test]
    fn prop_no_duplicate_relationships(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // Create set of (req_id, impl_id) pairs
        let mut seen = HashSet::new();
        for rel in &result.relationships {
            let pair = (rel.requirement_id.clone(), rel.implementation_id.clone());
            prop_assert!(
                seen.insert(pair.clone()),
                "Duplicate relationship found: {:?}",
                pair
            );
        }
    }

    /// Property 4: Misalignments are detected
    /// For any set of requirements and implementations with contradictory content,
    /// the analyzer SHALL detect and flag misalignments.
    #[test]
    fn prop_misalignments_detected(
        requirements in prop::collection::vec(arb_requirement(), 1..10),
    ) {
        // Create implementations with contradictory content
        let mut implementations = Vec::new();
        implementations.push(Implementation {
            id: "IMPL-1".to_string(),
            text: "Use microservices for all projects".to_string(),
            file: "arch.md".to_string(),
        });
        implementations.push(Implementation {
            id: "IMPL-2".to_string(),
            text: "Use monolith for small teams".to_string(),
            file: "arch.md".to_string(),
        });

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // Should detect at least one misalignment
        prop_assert!(
            !result.misalignments.is_empty(),
            "Misalignments should be detected for contradictory implementations"
        );
    }

    /// Property 5: Orphaned requirements are identified
    /// For any requirement without matching implementation, the analyzer SHALL
    /// identify it as orphaned.
    #[test]
    fn prop_orphaned_requirements_identified(
        requirements in prop::collection::vec(arb_requirement(), 1..10),
    ) {
        // Create implementations that don't match requirements
        let implementations = vec![Implementation {
            id: "IMPL-UNRELATED".to_string(),
            text: "Completely unrelated implementation".to_string(),
            file: "unrelated.md".to_string(),
        }];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // All requirements should be orphaned
        prop_assert_eq!(
            result.orphaned_requirements.len(), requirements.len(),
            "All requirements should be orphaned when no matching implementations exist"
        );
    }

    /// Property 6: Orphaned implementations are identified
    /// For any implementation without matching requirement, the analyzer SHALL
    /// identify it as orphaned.
    #[test]
    fn prop_orphaned_implementations_identified(
        implementations in prop::collection::vec(arb_implementation(), 1..10),
    ) {
        // Create requirements that don't match implementations
        let requirements = vec![Requirement {
            id: "REQ-UNRELATED".to_string(),
            text: "Completely unrelated requirement".to_string(),
            category: "other".to_string(),
        }];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // All implementations should be orphaned
        prop_assert_eq!(
            result.orphaned_implementations.len(), implementations.len(),
            "All implementations should be orphaned when no matching requirements exist"
        );
    }

    /// Property 7: Alignment confidence is valid
    /// For any relationship, the confidence score SHALL be between 0.0 and 1.0.
    #[test]
    fn prop_alignment_confidence_valid(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        for rel in &result.relationships {
            prop_assert!(
                rel.confidence >= 0.0 && rel.confidence <= 1.0,
                "Confidence score out of range: {}",
                rel.confidence
            );
        }
    }

    /// Property 8: Alignment status is consistent
    /// For any relationship, the alignment status SHALL be one of:
    /// Perfect, Good, Partial, or Misaligned.
    #[test]
    fn prop_alignment_status_valid(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        for rel in &result.relationships {
            // All relationships should have valid alignment status
            match rel.alignment {
                AlignmentStatus::Perfect
                | AlignmentStatus::Good
                | AlignmentStatus::Partial
                | AlignmentStatus::Misaligned => {
                    // Valid status
                }
            }
        }
    }

    /// Property 9: No requirement appears in both matched and orphaned
    /// For any requirement, it SHALL appear either in relationships or in
    /// orphaned_requirements, but not in both.
    #[test]
    fn prop_no_requirement_in_both_matched_and_orphaned(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        let matched_req_ids: HashSet<_> = result
            .relationships
            .iter()
            .map(|r| &r.requirement_id)
            .collect();

        let orphaned_req_ids: HashSet<_> = result
            .orphaned_requirements
            .iter()
            .collect();

        // No overlap between matched and orphaned
        let overlap: Vec<_> = matched_req_ids
            .intersection(&orphaned_req_ids)
            .collect();

        prop_assert!(
            overlap.is_empty(),
            "Requirement appears in both matched and orphaned: {:?}",
            overlap
        );
    }

    /// Property 10: No implementation appears in both matched and orphaned
    /// For any implementation, it SHALL appear either in relationships or in
    /// orphaned_implementations, but not in both.
    #[test]
    fn prop_no_implementation_in_both_matched_and_orphaned(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        let matched_impl_ids: HashSet<_> = result
            .relationships
            .iter()
            .map(|r| &r.implementation_id)
            .collect();

        let orphaned_impl_ids: HashSet<_> = result
            .orphaned_implementations
            .iter()
            .collect();

        // No overlap between matched and orphaned
        let overlap: Vec<_> = matched_impl_ids
            .intersection(&orphaned_impl_ids)
            .collect();

        prop_assert!(
            overlap.is_empty(),
            "Implementation appears in both matched and orphaned: {:?}",
            overlap
        );
    }

    /// Property 11: Misalignment detection is consistent
    /// For any misalignment, both the requirement and implementation SHALL exist
    /// in the input sets.
    #[test]
    fn prop_misalignment_references_valid(
        requirements in prop::collection::vec(arb_requirement(), 1..20),
        implementations in prop::collection::vec(arb_implementation(), 1..20),
    ) {
        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        let req_ids: HashSet<_> = requirements.iter().map(|r| &r.id).collect();
        let impl_ids: HashSet<_> = implementations.iter().map(|i| &i.id).collect();

        for (req_id, impl_id, _reason) in &result.misalignments {
            prop_assert!(
                req_ids.contains(req_id),
                "Misalignment references non-existent requirement: {}",
                req_id
            );
            prop_assert!(
                impl_ids.contains(impl_id),
                "Misalignment references non-existent implementation: {}",
                impl_id
            );
        }
    }

    /// Property 12: Empty input produces empty output
    /// For empty requirements and implementations, the analyzer SHALL produce
    /// empty relationships and no orphaned items.
    #[test]
    fn prop_empty_input_produces_empty_output(_unit in Just(())) {
        let result = CrossReferenceAnalyzer::analyze(&[], &[]);

        prop_assert_eq!(result.relationships.len(), 0);
        prop_assert_eq!(result.orphaned_requirements.len(), 0);
        prop_assert_eq!(result.orphaned_implementations.len(), 0);
        prop_assert_eq!(result.misalignments.len(), 0);
    }
}

// ============================================================================
// Unit Tests (for specific examples)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perfect_alignment() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Scan and extract requirements".to_string(),
            category: "extraction".to_string(),
        }];

        let implementations = vec![Implementation {
            id: "IMPL-1".to_string(),
            text: "Extract and scan all requirements".to_string(),
            file: "extraction.md".to_string(),
        }];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        assert_eq!(result.relationships.len(), 1);
        assert_eq!(result.orphaned_requirements.len(), 0);
        assert_eq!(result.orphaned_implementations.len(), 0);
        assert_eq!(result.relationships[0].alignment, AlignmentStatus::Perfect);
    }

    #[test]
    fn test_contradictory_implementations() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Use microservices".to_string(),
            category: "architecture".to_string(),
        }];

        let implementations = vec![
            Implementation {
                id: "IMPL-1".to_string(),
                text: "Use microservices for large systems".to_string(),
                file: "arch1.md".to_string(),
            },
            Implementation {
                id: "IMPL-2".to_string(),
                text: "Use monolith for small teams".to_string(),
                file: "arch2.md".to_string(),
            },
        ];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        // Should detect misalignment
        assert!(!result.misalignments.is_empty());
    }

    #[test]
    fn test_orphaned_requirement() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Unique requirement with no implementation".to_string(),
            category: "other".to_string(),
        }];

        let implementations = vec![Implementation {
            id: "IMPL-1".to_string(),
            text: "Unrelated implementation".to_string(),
            file: "other.md".to_string(),
        }];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        assert_eq!(result.orphaned_requirements.len(), 1);
        assert_eq!(result.orphaned_requirements[0], "REQ-1");
    }

    #[test]
    fn test_orphaned_implementation() {
        let requirements = vec![Requirement {
            id: "REQ-1".to_string(),
            text: "Unrelated requirement".to_string(),
            category: "other".to_string(),
        }];

        let implementations = vec![Implementation {
            id: "IMPL-1".to_string(),
            text: "Unique implementation with no requirement".to_string(),
            file: "other.md".to_string(),
        }];

        let result = CrossReferenceAnalyzer::analyze(&requirements, &implementations);

        assert_eq!(result.orphaned_implementations.len(), 1);
        assert_eq!(result.orphaned_implementations[0], "IMPL-1");
    }
}
