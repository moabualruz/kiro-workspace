//! Unit tests for code style pattern extraction
//!
//! Tests cover:
//! - Formatting analysis accuracy
//! - Convention detection
//! - Language-specific pattern detection
//! - Style guide reference mapping
//!
//! **Feature: pattern-extraction, Property 4: Code Style Pattern Extraction Completeness**
//! **Validates: Requirements F3-1-4.1, F3-1-4.2**

use workspace_tools::learning::pattern_extraction::extractors::style_extractor::DefaultCodeStylePatternExtractor;
use workspace_tools::learning::pattern_extraction::models::StylePatternType;
use workspace_tools::learning::pattern_extraction::traits::{
    CodeStylePatternExtractor, FormattingMetrics,
};

// ============================================================================
// Indentation Analysis Tests
// ============================================================================

#[test]
fn test_analyze_indentation_spaces_4() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "    fn main() {\n        println!(\"Hello\");\n    }";
    let (uses_tabs, width) = extractor.analyze_indentation(code);
    assert!(!uses_tabs);
    assert_eq!(width, 4);
}

#[test]
fn test_analyze_indentation_spaces_2() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "  def main():\n    print(\"Hello\")\n  end";
    let (uses_tabs, width) = extractor.analyze_indentation(code);
    assert!(!uses_tabs);
    assert_eq!(width, 2);
}

#[test]
fn test_analyze_indentation_tabs() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "\tfn main() {\n\t\tprintln!(\"Hello\");\n\t}";
    let (uses_tabs, _width) = extractor.analyze_indentation(code);
    assert!(uses_tabs);
}

#[test]
fn test_analyze_indentation_mixed() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "    fn main() {\n\t\tprintln!(\"Hello\");\n    }";
    let (uses_tabs, _width) = extractor.analyze_indentation(code);
    // Should detect tabs since they're present
    assert!(uses_tabs);
}

#[test]
fn test_analyze_indentation_empty_lines() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "    fn main() {\n\n        println!(\"Hello\");\n    }";
    let (uses_tabs, width) = extractor.analyze_indentation(code);
    assert!(!uses_tabs);
    assert_eq!(width, 4);
}

// ============================================================================
// Line Length Analysis Tests
// ============================================================================

#[test]
fn test_analyze_line_length_short() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "short\nline\nhere";
    let (average, max) = extractor.analyze_line_length(code);
    assert!(average > 0);
    assert!(max >= average);
}

#[test]
fn test_analyze_line_length_long() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "short\nthis is a much longer line that exceeds typical line length limits\nmedium";
    let (average, max) = extractor.analyze_line_length(code);
    assert!(average > 0);
    assert!(max > average);
}

#[test]
fn test_analyze_line_length_empty() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "";
    let (average, max) = extractor.analyze_line_length(code);
    assert_eq!(average, 0);
    assert_eq!(max, 0);
}

#[test]
fn test_analyze_line_length_single_line() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "single line";
    let (average, max) = extractor.analyze_line_length(code);
    assert_eq!(average, 11);
    assert_eq!(max, 11);
}

// ============================================================================
// Comment Style Analysis Tests
// ============================================================================

#[test]
fn test_analyze_comment_style_typescript_single() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "// single line comment";
    let style = extractor.analyze_comment_style(code, "typescript");
    assert!(style.contains("single_line_comment"));
}

#[test]
fn test_analyze_comment_style_typescript_multi() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "/* multi line\ncomment */";
    let style = extractor.analyze_comment_style(code, "typescript");
    assert!(style.contains("multi_line_comment"));
}

#[test]
fn test_analyze_comment_style_typescript_both() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "// single line\n/* multi line */";
    let style = extractor.analyze_comment_style(code, "typescript");
    assert!(style.contains("single_line_comment"));
    assert!(style.contains("multi_line_comment"));
}

#[test]
fn test_analyze_comment_style_python_single() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "# single line comment";
    let style = extractor.analyze_comment_style(code, "python");
    assert!(style.contains("single_line_comment"));
}

#[test]
fn test_analyze_comment_style_python_multi() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "\"\"\"multi line\ncomment\"\"\"";
    let style = extractor.analyze_comment_style(code, "python");
    assert!(style.contains("multi_line_comment"));
}

#[test]
fn test_analyze_comment_style_rust() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "// single line\n/* multi line */";
    let style = extractor.analyze_comment_style(code, "rust");
    assert!(style.contains("single_line_comment"));
    assert!(style.contains("multi_line_comment"));
}

// ============================================================================
// Import Organization Analysis Tests
// ============================================================================

#[test]
fn test_analyze_import_organization_typescript_sequential() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "import { User } from './models';\nimport { Service } from './services';";
    let org = extractor.analyze_import_organization(code, "typescript");
    assert_eq!(org, "sequential_imports");
}

#[test]
fn test_analyze_import_organization_typescript_grouped() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "import { User } from './models';\nimport { Service } from './services';\n\nimport React from 'react';";
    let org = extractor.analyze_import_organization(code, "typescript");
    assert_eq!(org, "grouped_imports");
}

#[test]
fn test_analyze_import_organization_python() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "import os\nimport sys\nfrom typing import List";
    let org = extractor.analyze_import_organization(code, "python");
    assert_eq!(org, "sequential_imports");
}

#[test]
fn test_analyze_import_organization_rust() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "use std::fs;\nuse std::io;";
    let org = extractor.analyze_import_organization(code, "rust");
    assert_eq!(org, "sequential_imports");
}

#[test]
fn test_analyze_import_organization_no_imports() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "fn main() {\n    println!(\"Hello\");\n}";
    let org = extractor.analyze_import_organization(code, "typescript");
    assert_eq!(org, "no_imports");
}

// ============================================================================
// Style Guide Reference Tests
// ============================================================================

#[test]
fn test_get_style_guide_reference_typescript() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("typescript");
    assert_eq!(reference, Some("style-guides/typescript.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_python() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("python");
    assert_eq!(reference, Some("style-guides/python.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_rust() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("rust");
    assert_eq!(reference, Some("style-guides/rust.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_go() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("go");
    assert_eq!(reference, Some("style-guides/go.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_kotlin() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("kotlin");
    assert_eq!(reference, Some("style-guides/kotlin.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_java() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("java");
    assert_eq!(reference, Some("style-guides/java.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_php() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("php");
    assert_eq!(reference, Some("style-guides/php.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_dart() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("dart");
    assert_eq!(reference, Some("style-guides/dart.md".to_string()));
}

#[test]
fn test_get_style_guide_reference_unknown() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let reference = extractor.get_style_guide_reference("unknown");
    assert_eq!(reference, None);
}

// ============================================================================
// Formatting Metrics Analysis Tests
// ============================================================================

#[test]
fn test_analyze_formatting_typescript() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "    function main() {\n        console.log('Hello');\n    }";
    let result = extractor.analyze_formatting(code);
    assert!(result.is_ok());

    let metrics = result.unwrap();
    assert!(!metrics.uses_tabs);
    assert_eq!(metrics.indentation_width, 4);
    assert!(metrics.average_line_length > 0);
}

#[test]
fn test_analyze_formatting_python() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "def main():\n    print('Hello')\n    return True";
    let result = extractor.analyze_formatting(code);
    assert!(result.is_ok());

    let metrics = result.unwrap();
    assert!(!metrics.uses_tabs);
    assert_eq!(metrics.indentation_width, 4);
}

#[test]
fn test_analyze_formatting_rust() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "fn main() {\n    println!(\"Hello\");\n}";
    let result = extractor.analyze_formatting(code);
    assert!(result.is_ok());

    let metrics = result.unwrap();
    assert!(!metrics.uses_tabs);
}

// ============================================================================
// Convention Detection Tests
// ============================================================================

#[test]
fn test_detect_conventions() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let metrics = FormattingMetrics {
        indentation_width: 4,
        uses_tabs: false,
        average_line_length: 80,
        max_line_length: 120,
        comment_style: "standard".to_string(),
    };

    let conventions = extractor.detect_conventions(&metrics);
    assert!(!conventions.is_empty());
    assert!(conventions.contains(&StylePatternType::IndentationStyle));
    assert!(conventions.contains(&StylePatternType::SpacingConvention));
    assert!(conventions.contains(&StylePatternType::CommentStyle));
    assert!(conventions.contains(&StylePatternType::LineLength));
    assert!(conventions.contains(&StylePatternType::ImportOrganization));
}

// ============================================================================
// Integration Tests
// ============================================================================

#[tokio::test]
async fn test_extract_typescript_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // TypeScript code
        function getUserName() {
            const name = "John";
            return name;
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());

    // Check that we have indentation pattern
    let indentation_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == StylePatternType::IndentationStyle);
    assert!(indentation_pattern.is_some());

    // Check that style guide reference is set
    let pattern = indentation_pattern.unwrap();
    assert_eq!(
        pattern.style_guide_reference,
        Some("style-guides/typescript.md".to_string())
    );
}

#[tokio::test]
async fn test_extract_python_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        # Python code
        def get_user_name():
            name = "John"
            return name
    "#;

    let result = extractor.extract(code, "python").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());

    // Check that style guide reference is set
    let pattern = patterns.first().unwrap();
    assert_eq!(
        pattern.style_guide_reference,
        Some("style-guides/python.md".to_string())
    );
}

#[tokio::test]
async fn test_extract_rust_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // Rust code
        fn get_user_name() -> String {
            let name = "John".to_string();
            name
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_go_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // Go code
        func getUserName() string {
            name := "John"
            return name
        }
    "#;

    let result = extractor.extract(code, "go").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_kotlin_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // Kotlin code
        fun getUserName(): String {
            val name = "John"
            return name
        }
    "#;

    let result = extractor.extract(code, "kotlin").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_java_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // Java code
        public String getUserName() {
            String name = "John";
            return name;
        }
    "#;

    let result = extractor.extract(code, "java").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_php_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // PHP code
        function getUserName() {
            $name = "John";
            return $name;
        }
    "#;

    let result = extractor.extract(code, "php").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_dart_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = r#"
        // Dart code
        String getUserName() {
            String name = "John";
            return name;
        }
    "#;

    let result = extractor.extract(code, "dart").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_analyze_indentation_no_indentation() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "fn main() {\nprintln!(\"Hello\");\n}";
    let (uses_tabs, width) = extractor.analyze_indentation(code);
    assert!(!uses_tabs);
    assert_eq!(width, 4); // Default
}

#[test]
fn test_analyze_line_length_very_long_line() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "this is a very long line that exceeds typical line length limits and should be detected as a long line";
    let (average, max) = extractor.analyze_line_length(code);
    assert_eq!(average, max);
    assert!(max > 80);
}

#[tokio::test]
async fn test_extract_empty_code() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "";

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    // Should still return patterns even for empty code
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_code_with_only_comments() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "// This is a comment\n// Another comment";

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());

    // Should detect comment style
    let comment_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == StylePatternType::CommentStyle);
    assert!(comment_pattern.is_some());
}

#[tokio::test]
async fn test_extract_code_with_mixed_indentation() {
    let extractor = DefaultCodeStylePatternExtractor::new();
    let code = "    fn main() {\n\t\tprintln!(\"Hello\");\n    }";

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}
