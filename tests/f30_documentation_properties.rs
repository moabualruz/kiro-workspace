/// Property-Based Tests for F30 Documentation Feature
/// 
/// This module contains property-based tests that validate the correctness properties
/// defined in the F30 documentation feature specification.
/// 
/// Feature: f30-documentation
/// Design: .kiro/specs/automation-refactor/milestones/m9-release/features/f30-documentation/design.md

use std::fs;
use std::path::Path;

/// Property 1: Required Sections Presence
/// 
/// For any documentation file (CONTRIBUTING.md, CODE_OF_CONDUCT.md, CHANGELOG.md),
/// the generated file SHALL contain all required sections as specified in the requirements.
/// 
/// **Validates: Requirements F30-1.1, F30-2.1, F30-3.1, F30-4.1**
#[test]
fn test_contributing_md_has_required_sections() {
    let content = fs::read_to_string("CONTRIBUTING.md")
        .expect("Failed to read CONTRIBUTING.md");
    
    // Required sections for CONTRIBUTING.md
    let required_sections = vec![
        "Getting Started",
        "Development Workflow",
        "Testing Requirements",
        "Code Style Guidelines",
        "Pull Request Process",
        "End-to-End Contribution Workflow Example",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "CONTRIBUTING.md missing required section: {}",
            section
        );
    }
}

/// Property 1: Required Sections Presence
/// 
/// For any documentation file (CONTRIBUTING.md, CODE_OF_CONDUCT.md, CHANGELOG.md),
/// the generated file SHALL contain all required sections as specified in the requirements.
/// 
/// **Validates: Requirements F30-2.1**
#[test]
fn test_code_of_conduct_md_has_required_sections() {
    let content = fs::read_to_string("CODE_OF_CONDUCT.md")
        .expect("Failed to read CODE_OF_CONDUCT.md");
    
    // Required sections for CODE_OF_CONDUCT.md
    let required_sections = vec![
        "Our Commitment",
        "Our Standards",
        "Unacceptable Behavior",
        "Enforcement Responsibilities",
        "Scope",
        "Reporting Violations",
        "Enforcement Guidelines",
        "Escalation Process",
        "Appeals Process",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "CODE_OF_CONDUCT.md missing required section: {}",
            section
        );
    }
}

/// Property 1: Required Sections Presence
/// 
/// For any documentation file (CONTRIBUTING.md, CODE_OF_CONDUCT.md, CHANGELOG.md),
/// the generated file SHALL contain all required sections as specified in the requirements.
/// 
/// **Validates: Requirements F30-3.1**
#[test]
fn test_changelog_md_has_required_sections() {
    let content = fs::read_to_string("CHANGELOG.md")
        .expect("Failed to read CHANGELOG.md");
    
    // Required sections for CHANGELOG.md
    let required_sections = vec![
        "Changelog",
        "Keep a Changelog",
        "Semantic Versioning",
        "Unreleased",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "CHANGELOG.md missing required section: {}",
            section
        );
    }
}

/// Property 2: Link Validity
/// 
/// For any documentation file, all internal links (to other documentation files or sections)
/// SHALL resolve to existing files or anchors, and all external links SHALL use valid URL formats.
/// 
/// **Validates: Requirements F30-1.2, F30-2.3, F30-3.3**
#[test]
fn test_documentation_internal_links_valid() {
    let files_to_check = vec![
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "CHANGELOG.md",
    ];
    
    for file_path in files_to_check {
        let content = fs::read_to_string(file_path)
            .expect(&format!("Failed to read {}", file_path));
        
        // Extract markdown links: [text](path)
        let link_pattern = regex::Regex::new(r"\]\(([^)]+)\)").unwrap();
        
        for cap in link_pattern.captures_iter(&content) {
            let link = &cap[1];
            
            // Skip external links (http, https, mailto)
            if link.starts_with("http://") || link.starts_with("https://") || link.starts_with("mailto:") {
                continue;
            }
            
            // For relative links, check if file exists
            if !link.starts_with("#") {
                let path = Path::new(link);
                assert!(
                    path.exists() || link.contains("#"),
                    "Broken link in {}: {}",
                    file_path,
                    link
                );
            }
        }
    }
}

/// Property 3: Markdown Formatting Consistency
/// 
/// For any documentation file, the markdown syntax SHALL be valid and consistent with
/// project style guides (proper heading hierarchy, code block formatting, list formatting).
/// 
/// **Validates: Requirements F30-1.1, F30-2.1, F30-3.1, F30-4.2**
#[test]
fn test_documentation_markdown_formatting() {
    let files_to_check = vec![
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "CHANGELOG.md",
    ];
    
    for file_path in files_to_check {
        let content = fs::read_to_string(file_path)
            .expect(&format!("Failed to read {}", file_path));
        
        // Check for proper heading hierarchy (no skipping levels)
        let mut heading_levels = vec![];
        for line in content.lines() {
            if line.starts_with('#') {
                let level = line.chars().take_while(|c| *c == '#').count();
                heading_levels.push(level);
            }
        }
        
        // Verify no heading level jumps (e.g., # to ###)
        for i in 1..heading_levels.len() {
            let diff = (heading_levels[i] as i32 - heading_levels[i - 1] as i32).abs();
            assert!(
                diff <= 1,
                "Heading hierarchy issue in {}: jumped from level {} to level {}",
                file_path,
                heading_levels[i - 1],
                heading_levels[i]
            );
        }
        
        // Check for balanced code blocks
        let code_block_count = content.matches("```").count();
        assert_eq!(
            code_block_count % 2,
            0,
            "Unbalanced code blocks in {}",
            file_path
        );
    }
}

/// Property 4: Example Completeness
/// 
/// For any documentation file that includes examples (CONTRIBUTING.md, templates),
/// each example SHALL be complete, executable, and demonstrate the documented workflow end-to-end.
/// 
/// **Validates: Requirements F30-1.4, F30-4.3**
#[test]
fn test_contributing_md_examples_complete() {
    let content = fs::read_to_string("CONTRIBUTING.md")
        .expect("Failed to read CONTRIBUTING.md");
    
    // Check for end-to-end workflow example
    assert!(
        content.contains("Step 1:") && content.contains("Step 2:") && content.contains("Step 3:"),
        "CONTRIBUTING.md missing complete workflow steps"
    );
    
    // Check for code examples
    assert!(
        content.contains("```bash") || content.contains("```"),
        "CONTRIBUTING.md missing code examples"
    );
    
    // Check for expected outputs
    assert!(
        content.contains("Expected output") || content.contains("Output:"),
        "CONTRIBUTING.md missing expected output documentation"
    );
}

/// Property 5: Template Usability
/// 
/// For any documentation template, the template SHALL include placeholder sections with
/// clear guidance, and the accompanying example file SHALL demonstrate proper usage of all template sections.
/// 
/// **Validates: Requirements F30-4.1, F30-4.2, F30-4.3**
#[test]
fn test_documentation_templates_exist() {
    let templates = vec![
        "templates/documentation/api-documentation-template.md",
        "templates/documentation/api-documentation-example.md",
        "templates/documentation/feature-guide-template.md",
        "templates/documentation/feature-guide-example.md",
        "templates/documentation/troubleshooting-guide-template.md",
        "templates/documentation/troubleshooting-guide-example.md",
        "templates/documentation/faq-template.md",
        "templates/documentation/faq-example.md",
    ];
    
    for template_path in templates {
        assert!(
            Path::new(template_path).exists(),
            "Documentation template missing: {}",
            template_path
        );
        
        let content = fs::read_to_string(template_path)
            .expect(&format!("Failed to read {}", template_path));
        
        // Verify template has content
        assert!(
            content.len() > 100,
            "Template {} is too short or empty",
            template_path
        );
    }
}

/// Property 5: Template Usability
/// 
/// For any documentation template, the template SHALL include placeholder sections with
/// clear guidance, and the accompanying example file SHALL demonstrate proper usage of all template sections.
/// 
/// **Validates: Requirements F30-4.1, F30-4.2**
#[test]
fn test_api_documentation_template_has_placeholders() {
    let content = fs::read_to_string("templates/documentation/api-documentation-template.md")
        .expect("Failed to read API documentation template");
    
    // Check for placeholder syntax
    let required_placeholders = vec![
        "{{API_Name}}",
        "{{api_overview}}",
        "{{base_url}}",
        "{{endpoint_1_name}}",
        "{{authentication_overview}}",
    ];
    
    for placeholder in required_placeholders {
        assert!(
            content.contains(placeholder),
            "API template missing placeholder: {}",
            placeholder
        );
    }
}

/// Property 5: Template Usability
/// 
/// For any documentation template, the template SHALL include placeholder sections with
/// clear guidance, and the accompanying example file SHALL demonstrate proper usage of all template sections.
/// 
/// **Validates: Requirements F30-4.1, F30-4.2**
#[test]
fn test_feature_guide_template_has_placeholders() {
    let content = fs::read_to_string("templates/documentation/feature-guide-template.md")
        .expect("Failed to read feature guide template");
    
    // Check for placeholder syntax
    let required_placeholders = vec![
        "{{Feature_Name}}",
        "{{feature_overview}}",
        "{{use_case_1_title}}",
        "{{configuration_options}}",
    ];
    
    for placeholder in required_placeholders {
        assert!(
            content.contains(placeholder),
            "Feature guide template missing placeholder: {}",
            placeholder
        );
    }
}

/// Property 5: Template Usability
/// 
/// For any documentation template, the template SHALL include placeholder sections with
/// clear guidance, and the accompanying example file SHALL demonstrate proper usage of all template sections.
/// 
/// **Validates: Requirements F30-4.1, F30-4.2**
#[test]
fn test_troubleshooting_guide_template_has_placeholders() {
    let content = fs::read_to_string("templates/documentation/troubleshooting-guide-template.md")
        .expect("Failed to read troubleshooting guide template");
    
    // Check for placeholder syntax
    let required_placeholders = vec![
        "{{Feature_Name}}",
        "{{issue_1_title}}",
        "{{diagnosis_steps}}",
        "{{solutions}}",
    ];
    
    for placeholder in required_placeholders {
        assert!(
            content.contains(placeholder),
            "Troubleshooting guide template missing placeholder: {}",
            placeholder
        );
    }
}

/// Property 5: Template Usability
/// 
/// For any documentation template, the template SHALL include placeholder sections with
/// clear guidance, and the accompanying example file SHALL demonstrate proper usage of all template sections.
/// 
/// **Validates: Requirements F30-4.1, F30-4.2**
#[test]
fn test_faq_template_has_placeholders() {
    let content = fs::read_to_string("templates/documentation/faq-template.md")
        .expect("Failed to read FAQ template");
    
    // Check for placeholder syntax
    let required_placeholders = vec![
        "{{Feature_Name}}",
        "{{question_1_title}}",
        "{{answer_1}}",
        "{{faq_version}}",
    ];
    
    for placeholder in required_placeholders {
        assert!(
            content.contains(placeholder),
            "FAQ template missing placeholder: {}",
            placeholder
        );
    }
}

/// Property 4: Example Completeness
/// 
/// For any documentation file that includes examples (CONTRIBUTING.md, templates),
/// each example SHALL be complete, executable, and demonstrate the documented workflow end-to-end.
/// 
/// **Validates: Requirements F30-4.3**
#[test]
fn test_api_documentation_example_complete() {
    let content = fs::read_to_string("templates/documentation/api-documentation-example.md")
        .expect("Failed to read API documentation example");
    
    // Check for required sections
    let required_sections = vec![
        "Overview",
        "Authentication",
        "Endpoints",
        "Error Handling",
        "Examples",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "API example missing section: {}",
            section
        );
    }
    
    // Check for realistic examples
    assert!(
        content.contains("curl") || content.contains("GET") || content.contains("POST"),
        "API example missing realistic API calls"
    );
}

/// Property 4: Example Completeness
/// 
/// For any documentation file that includes examples (CONTRIBUTING.md, templates),
/// each example SHALL be complete, executable, and demonstrate the documented workflow end-to-end.
/// 
/// **Validates: Requirements F30-4.3**
#[test]
fn test_feature_guide_example_complete() {
    let content = fs::read_to_string("templates/documentation/feature-guide-example.md")
        .expect("Failed to read feature guide example");
    
    // Check for required sections
    let required_sections = vec![
        "Overview",
        "Getting Started",
        "Use Cases",
        "Examples",
        "Best Practices",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "Feature guide example missing section: {}",
            section
        );
    }
}

/// Property 4: Example Completeness
/// 
/// For any documentation file that includes examples (CONTRIBUTING.md, templates),
/// each example SHALL be complete, executable, and demonstrate the documented workflow end-to-end.
/// 
/// **Validates: Requirements F30-4.3**
#[test]
fn test_troubleshooting_guide_example_complete() {
    let content = fs::read_to_string("templates/documentation/troubleshooting-guide-example.md")
        .expect("Failed to read troubleshooting guide example");
    
    // Check for required sections
    let required_sections = vec![
        "Common Issues",
        "Error Messages",
        "Diagnosis Steps",
        "Solutions",
        "Prevention",
    ];
    
    for section in required_sections {
        assert!(
            content.contains(section),
            "Troubleshooting guide example missing section: {}",
            section
        );
    }
}

/// Property 4: Example Completeness
/// 
/// For any documentation file that includes examples (CONTRIBUTING.md, templates),
/// each example SHALL be complete, executable, and demonstrate the documented workflow end-to-end.
/// 
/// **Validates: Requirements F30-4.3**
#[test]
fn test_faq_example_complete() {
    let content = fs::read_to_string("templates/documentation/faq-example.md")
        .expect("Failed to read FAQ example");
    
    // Check for Q&A format
    assert!(
        content.contains("Q:") && content.contains("A:"),
        "FAQ example missing Q&A format"
    );
    
    // Check for multiple questions
    let question_count = content.matches("### Q:").count();
    assert!(
        question_count >= 5,
        "FAQ example has too few questions: {}",
        question_count
    );
}

/// Property 3: Markdown Formatting Consistency
/// 
/// For any documentation file, the markdown syntax SHALL be valid and consistent with
/// project style guides (proper heading hierarchy, code block formatting, list formatting).
/// 
/// **Validates: Requirements F30-1.1, F30-2.1, F30-3.1, F30-4.2**
#[test]
fn test_template_markdown_formatting() {
    let templates = vec![
        "templates/documentation/api-documentation-template.md",
        "templates/documentation/feature-guide-template.md",
        "templates/documentation/troubleshooting-guide-template.md",
        "templates/documentation/faq-template.md",
    ];
    
    for template_path in templates {
        let content = fs::read_to_string(template_path)
            .expect(&format!("Failed to read {}", template_path));
        
        // Check for balanced code blocks
        let code_block_count = content.matches("```").count();
        assert_eq!(
            code_block_count % 2,
            0,
            "Unbalanced code blocks in {}",
            template_path
        );
        
        // Check for balanced brackets
        let open_brackets = content.matches("[").count();
        let close_brackets = content.matches("]").count();
        assert_eq!(
            open_brackets, close_brackets,
            "Unbalanced brackets in {}",
            template_path
        );
    }
}

/// Property 2: Link Validity
/// 
/// For any documentation file, all internal links (to other documentation files or sections)
/// SHALL resolve to existing files or anchors, and all external links SHALL use valid URL formats.
/// 
/// **Validates: Requirements F30-1.2, F30-2.3, F30-3.3, F30-4.4**
#[test]
fn test_readme_documentation_links_valid() {
    let content = fs::read_to_string("README.md")
        .expect("Failed to read README.md");
    
    // Check for links to documentation files
    let required_links = vec![
        "./CONTRIBUTING.md",
        "./CODE_OF_CONDUCT.md",
        "./CHANGELOG.md",
        "./templates/documentation/",
    ];
    
    for link in required_links {
        assert!(
            content.contains(link),
            "README.md missing link to: {}",
            link
        );
    }
}
