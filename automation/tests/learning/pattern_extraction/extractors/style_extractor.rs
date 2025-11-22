#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_indentation_spaces() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "    fn main() {\n        println!(\"Hello\");\n    }";
        let (uses_tabs, width) = extractor.analyze_indentation(code);
        assert!(!uses_tabs);
        assert_eq!(width, 4);
    }

    #[test]
    fn test_analyze_indentation_tabs() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "\tfn main() {\n\t\tprintln!(\"Hello\");\n\t}";
        let (uses_tabs, _width) = extractor.analyze_indentation(code);
        assert!(uses_tabs);
    }

    #[test]
    fn test_analyze_line_length() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "short\nthis is a much longer line\nmedium line";
        let (average, max) = extractor.analyze_line_length(code);
        assert!(average > 0);
        assert!(max > average);
    }

    #[test]
    fn test_analyze_comment_style_typescript() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "// single line\n/* multi line */";
        let style = extractor.analyze_comment_style(code, "typescript");
        assert!(style.contains("single_line_comment"));
        assert!(style.contains("multi_line_comment"));
    }

    #[test]
    fn test_analyze_comment_style_python() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "# single line\n\"\"\"multi line\"\"\"";
        let style = extractor.analyze_comment_style(code, "python");
        assert!(style.contains("single_line_comment"));
        assert!(style.contains("multi_line_comment"));
    }

    #[test]
    fn test_analyze_import_organization_typescript() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "import { User } from './models';\nimport { Service } from './services';";
        let org = extractor.analyze_import_organization(code, "typescript");
        assert_eq!(org, "sequential_imports");
    }

    #[test]
    fn test_get_style_guide_reference() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        assert_eq!(
            extractor.get_style_guide_reference("typescript"),
            Some("style-guides/typescript.md".to_string())
        );
        assert_eq!(
            extractor.get_style_guide_reference("python"),
            Some("style-guides/python.md".to_string())
        );
        assert_eq!(extractor.get_style_guide_reference("unknown"), None);
    }

    #[tokio::test]
    async fn test_extract_typescript() {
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
    }

    #[tokio::test]
    async fn test_extract_python() {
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
    }

    #[test]
    fn test_analyze_formatting() {
        let extractor = DefaultCodeStylePatternExtractor::new();
        let code = "    fn main() {\n        println!(\"Hello\");\n    }";
        let result = extractor.analyze_formatting(code);
        assert!(result.is_ok());

        let metrics = result.unwrap();
        assert!(!metrics.uses_tabs);
        assert_eq!(metrics.indentation_width, 4);
    }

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
    }
}

