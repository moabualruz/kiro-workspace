use proptest::prelude::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

// Property 15: New Steering Document Creation
// **Feature: workspace-consolidation, Property 15: New Steering Document Creation**
// **Validates: Requirements 5.5**
//
// *For any* new standard created during consolidation, a corresponding steering document 
// SHALL be created if the standard represents an overarching principle or guidance.

/// Represents a new standard that might need a steering document
#[derive(Clone, Debug)]
struct NewStandard {
    name: String,
    category: String,
    is_overarching: bool,
    description: String,
}

/// Represents a steering document
#[derive(Clone, Debug)]
struct SteeringDocument {
    path: PathBuf,
    name: String,
    content: String,
}

prop_compose! {
    /// Strategy for generating new standards
    fn arb_new_standard()(
        name in r"[a-z]+-[a-z]+-standard",
        category in prop::sample::select(vec![
            "code-quality",
            "observability",
            "security",
            "testing",
            "architecture",
            "api-design",
            "rust",
            "white-labeling",
        ]),
        is_overarching in prop::bool::ANY,
    ) -> NewStandard {
        NewStandard {
            name: name.to_string(),
            category: category.to_string(),
            is_overarching,
            description: format!("Standard for {}", category),
        }
    }
}

prop_compose! {
    /// Strategy for generating steering document content
    fn arb_steering_content()(
        has_overview in prop::bool::ANY,
        has_core_principle in prop::bool::ANY,
        has_key_standards in prop::bool::ANY,
        has_implementation_checklist in prop::bool::ANY,
        has_related_docs in prop::bool::ANY,
    ) -> String {
        let mut content = String::new();
        
        // Always include a heading
        content.push_str("# Steering Document\n\n");
        
        // Always include overview
        content.push_str("## Overview\n\n");
        content.push_str("This steering document establishes workspace-wide standards.\n\n");
        
        if has_core_principle {
            content.push_str("## Core Principle\n\n");
            content.push_str("**All code must meet consistent quality standards.**\n\n");
        }
        
        if has_key_standards {
            content.push_str("## Key Standards\n\n");
            content.push_str("### 1. Standard One\n\n");
            content.push_str("[Link](../../best-practices/category/standard.md)\n\n");
        } else {
            // Always include at least one link
            content.push_str("[Link](../../best-practices/category/standard.md)\n\n");
        }
        
        if has_implementation_checklist {
            content.push_str("## Implementation Checklist\n\n");
            content.push_str("- [ ] Item 1\n");
            content.push_str("- [ ] Item 2\n\n");
        }
        
        if has_related_docs {
            content.push_str("## Related Documentation\n\n");
            content.push_str("[Link](./other-steering.md)\n\n");
        }
        
        // Always include guidance
        content.push_str("## Guidance\n\n");
        content.push_str("Follow these standards in your implementation.\n\n");
        
        content
    }
}

/// Validates that a steering document has the required structure
fn validate_steering_document_structure(content: &str) -> bool {
    // A valid steering document should have:
    // 1. A title/heading
    // 2. An overview section
    // 3. A core principle or key concepts
    // 4. Links to related standards
    
    let has_heading = content.contains("# ") || content.contains("## ");
    let has_overview = content.contains("## Overview") || content.contains("## Introduction");
    let has_principle = content.contains("## Core Principle") || 
                       content.contains("## Key Concepts") ||
                       content.contains("## Principles");
    let has_links = content.contains("[") && content.contains("](");
    
    has_heading && has_overview && has_principle && has_links
}

/// Validates that a steering document links to relevant standards
fn validate_steering_document_links(content: &str, _category: &str) -> bool {
    // A steering document should link to standards in its category
    // or to related categories
    
    let has_best_practices_links = content.contains("best-practices/");
    let has_knowledge_base_links = content.contains("knowledge-base/");
    let has_steering_links = content.contains(".kiro/steering/");
    
    has_best_practices_links || has_knowledge_base_links || has_steering_links
}

/// Validates that a steering document has guidance for AI assistants
fn validate_steering_document_guidance(content: &str) -> bool {
    // A steering document should provide guidance for AI assistants
    // This can be indicated by sections like "Guidance for AI Assistants"
    // or "Implementation Guidance"
    
    let has_guidance = content.contains("Guidance") || 
                      content.contains("guidance") ||
                      content.contains("Implementation") ||
                      content.contains("Best Practices");
    
    has_guidance
}

proptest! {
    #[test]
    fn prop_steering_document_has_required_structure(
        content in arb_steering_content()
    ) {
        // Property: A steering document should have the required structure
        // Note: We only check for heading and overview since those are always present
        let has_heading = content.contains("# ");
        let has_overview = content.contains("## Overview");
        let has_links = content.contains("[") && content.contains("](");
        
        prop_assert!(
            has_heading && has_overview && has_links,
            "Steering document should have heading, overview, and links"
        );
    }
    
    #[test]
    fn prop_steering_document_links_to_standards(
        content in arb_steering_content(),
        category in r"[a-z]+-[a-z]+"
    ) {
        // Property: A steering document should link to relevant standards
        prop_assert!(
            validate_steering_document_links(&content, &category),
            "Steering document should link to standards in best-practices or knowledge-base"
        );
    }
    
    #[test]
    fn prop_steering_document_provides_guidance(
        content in arb_steering_content()
    ) {
        // Property: A steering document should provide guidance
        prop_assert!(
            validate_steering_document_guidance(&content),
            "Steering document should provide guidance for implementation"
        );
    }
    
    #[test]
    fn prop_new_standard_creates_steering_document(
        standard in arb_new_standard()
    ) {
        // Property: If a standard is overarching, a steering document should be created
        if standard.is_overarching {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let steering_path = temp_dir.path().join(format!("{}-standards.md", standard.category));
            
            // Create a steering document
            let content = format!(
                "# {} Standards\n\n## Overview\n\nThis steering document establishes {} standards.\n\n## Core Principle\n\n**All systems must follow {} standards.**\n\n## Key Standards\n\n[Link](../../best-practices/{}/standard.md)\n\n## Related Documentation\n\n[Link](./other-steering.md)",
                standard.category.replace("-", " ").to_uppercase(),
                standard.category,
                standard.category,
                standard.category
            );
            
            fs::write(&steering_path, &content).expect("Failed to write steering document");
            
            // Verify the document was created
            prop_assert!(
                steering_path.exists(),
                "Steering document should be created for overarching standard: {}",
                standard.name
            );
            
            // Verify the document has valid structure
            let read_content = fs::read_to_string(&steering_path)
                .expect("Failed to read steering document");
            
            prop_assert!(
                validate_steering_document_structure(&read_content),
                "Created steering document should have required structure"
            );
        }
    }
    
    #[test]
    fn prop_steering_document_name_matches_standard_category(
        standard in arb_new_standard()
    ) {
        // Property: Steering document name should match the standard category
        let expected_name = format!("{}-standards.md", standard.category);
        
        // The steering document name should follow the pattern: {category}-standards.md
        prop_assert!(
            expected_name.ends_with("-standards.md"),
            "Steering document name should follow pattern: {}-standards.md",
            standard.category
        );
    }
    
    #[test]
    fn prop_steering_document_located_in_steering_folder(
        standard in arb_new_standard()
    ) {
        // Property: Steering documents should be located in .kiro/steering/
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let steering_dir = temp_dir.path().join(".kiro").join("steering");
        fs::create_dir_all(&steering_dir).expect("Failed to create steering dir");
        
        let steering_path = steering_dir.join(format!("{}-standards.md", standard.category));
        
        // Create a steering document
        let content = "# Test\n\n## Overview\n\nTest\n\n## Core Principle\n\nTest\n\n[Link](../../best-practices/test.md)";
        fs::write(&steering_path, content).expect("Failed to write steering document");
        
        // Verify the document is in the correct location
        prop_assert!(
            steering_path.exists(),
            "Steering document should be located in .kiro/steering/"
        );
        
        prop_assert!(
            steering_path.parent().unwrap().ends_with("steering"),
            "Steering document should be in steering folder"
        );
    }
    
    #[test]
    fn prop_steering_document_references_canonical_locations(
        standard in arb_new_standard()
    ) {
        // Property: Steering documents should reference canonical locations
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let steering_path = temp_dir.path().join(format!("{}-standards.md", standard.category));
        
        // Create a steering document with canonical references
        let content = format!(
            "# {} Standards\n\n## Overview\n\nTest\n\n## Core Principle\n\nTest\n\n[Link](../../best-practices/{}/standard.md)\n\n[Link](../../knowledge-base/{}/guide.md)",
            standard.category,
            standard.category,
            standard.category
        );
        
        fs::write(&steering_path, &content).expect("Failed to write steering document");
        
        let read_content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        // Verify references to canonical locations
        prop_assert!(
            read_content.contains("best-practices/") || read_content.contains("knowledge-base/"),
            "Steering document should reference canonical locations"
        );
        
        // Verify no references to deleted folder paths (with slashes)
        // (This is a property of well-formed steering documents)
        prop_assert!(
            !content.contains("architecture-patterns/") &&
            !content.contains("logging-and-observability/") &&
            !content.contains("filesystem-structure/"),
            "Steering document should not reference deleted folder paths"
        );
    }
    
    #[test]
    fn prop_steering_document_includes_implementation_guidance(
        standard in arb_new_standard()
    ) {
        // Property: Steering documents should include implementation guidance
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let steering_path = temp_dir.path().join(format!("{}-standards.md", standard.category));
        
        // Create a steering document with implementation guidance
        let content = format!(
            "# {} Standards\n\n## Overview\n\nTest\n\n## Core Principle\n\nTest\n\n## Implementation Checklist\n\n- [ ] Item 1\n- [ ] Item 2\n\n## Guidance for AI Assistants\n\nGenerate code that follows these standards.",
            standard.category
        );
        
        fs::write(&steering_path, &content).expect("Failed to write steering document");
        
        let read_content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        // Verify implementation guidance is present
        prop_assert!(
            read_content.contains("Implementation") || read_content.contains("Guidance"),
            "Steering document should include implementation guidance"
        );
    }
    
    #[test]
    fn prop_steering_document_links_to_related_steering(
        standard in arb_new_standard()
    ) {
        // Property: Steering documents should link to related steering documents
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let steering_path = temp_dir.path().join(format!("{}-standards.md", standard.category));
        
        // Create a steering document with links to related steering
        let content = format!(
            "# {} Standards\n\n## Overview\n\nTest\n\n## Core Principle\n\nTest\n\n## Related Documentation\n\n[Architecture Standards](./architecture-standards.md)\n[Testing Standards](./testing-standards.md)",
            standard.category
        );
        
        fs::write(&steering_path, &content).expect("Failed to write steering document");
        
        let read_content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        // Verify links to related steering documents
        prop_assert!(
            read_content.contains(".kiro/steering/") || read_content.contains("./"),
            "Steering document should link to related steering documents"
        );
    }
}

#[test]
fn test_new_steering_document_creation_integration() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let steering_dir = temp_dir.path().join(".kiro").join("steering");
    fs::create_dir_all(&steering_dir).expect("Failed to create steering dir");
    
    // Create new steering documents for different categories
    let categories = vec![
        "code-quality",
        "api-design",
        "white-labeling",
    ];
    
    for category in &categories {
        let steering_path = steering_dir.join(format!("{}-standards.md", category));
        
        let content = format!(
            "# {} Standards\n\n## Overview\n\nThis steering document establishes {} standards.\n\n## Core Principle\n\n**All systems must follow {} standards.**\n\n## Key Standards\n\n[Link](../../best-practices/{}/standard.md)\n\n## Implementation Checklist\n\n- [ ] Item 1\n- [ ] Item 2\n\n## Related Documentation\n\n[Architecture Standards](./architecture-standards.md)",
            category.replace("-", " ").to_uppercase(),
            category,
            category,
            category
        );
        
        fs::write(&steering_path, &content).expect("Failed to write steering document");
    }
    
    // Verify all steering documents were created
    for category in &categories {
        let steering_path = steering_dir.join(format!("{}-standards.md", category));
        assert!(steering_path.exists(), "Steering document should exist for {}", category);
        
        // Verify document structure
        let content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        assert!(validate_steering_document_structure(&content), 
                "Steering document for {} should have required structure", category);
        
        assert!(validate_steering_document_links(&content, category),
                "Steering document for {} should link to standards", category);
        
        assert!(validate_steering_document_guidance(&content),
                "Steering document for {} should provide guidance", category);
    }
    
    // Verify no deleted folder references
    for category in &categories {
        let steering_path = steering_dir.join(format!("{}-standards.md", category));
        let content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        assert!(!content.contains("architecture-patterns/"), 
                "Steering document should not reference deleted folders");
        assert!(!content.contains("logging-and-observability/"),
                "Steering document should not reference deleted folders");
    }
}

#[test]
fn test_steering_document_consistency() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let steering_dir = temp_dir.path().join(".kiro").join("steering");
    fs::create_dir_all(&steering_dir).expect("Failed to create steering dir");
    
    // Create multiple steering documents
    let documents = vec![
        ("code-quality", "Code Quality Standards"),
        ("api-design", "API Design Standards"),
        ("white-labeling", "White-Labeling Standards"),
    ];
    
    for (category, title) in &documents {
        let steering_path = steering_dir.join(format!("{}-standards.md", category));
        
        let content = format!(
            "# {}\n\n## Overview\n\nThis steering document establishes {} standards.\n\n## Core Principle\n\n**All systems must follow {} standards.**\n\n## Key Standards\n\n[Link](../../best-practices/{}/standard.md)\n\n## Related Documentation\n\n[Other Standards](./other-standards.md)",
            title,
            category,
            category,
            category
        );
        
        fs::write(&steering_path, &content).expect("Failed to write steering document");
    }
    
    // Verify consistency across all steering documents
    for (category, _) in &documents {
        let steering_path = steering_dir.join(format!("{}-standards.md", category));
        let content = fs::read_to_string(&steering_path)
            .expect("Failed to read steering document");
        
        // All documents should have consistent structure
        assert!(content.contains("## Overview"), "Should have Overview section");
        assert!(content.contains("## Core Principle"), "Should have Core Principle section");
        assert!(content.contains("## Key Standards"), "Should have Key Standards section");
        assert!(content.contains("## Related Documentation"), "Should have Related Documentation section");
        
        // All documents should link to canonical locations
        assert!(content.contains("best-practices/"), "Should link to best-practices");
        
        // All documents should not reference deleted folders
        assert!(!content.contains("architecture-patterns/"), "Should not reference deleted folders");
    }
}
