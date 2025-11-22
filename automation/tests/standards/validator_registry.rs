#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_registry_creation() {
        let registry = ValidatorRegistry::new();
        assert_eq!(registry.get_languages().len(), 0);
    }

    #[test]
    fn test_validator_registry_has_validators() {
        let registry = ValidatorRegistry::new();
        assert!(!registry.has_validators("typescript"));
    }

    #[test]
    fn test_pattern_matcher_compile() {
        let pattern = PatternMatcher::compile_pattern(r"^[a-z]+$");
        assert!(pattern.is_ok());
    }

    #[test]
    fn test_pattern_matcher_compile_invalid() {
        let pattern = PatternMatcher::compile_pattern(r"[invalid(");
        assert!(pattern.is_err());
    }

    #[test]
    fn test_pattern_matcher_matches() {
        let pattern = PatternMatcher::compile_pattern(r"^[a-z]+$").unwrap();
        assert!(PatternMatcher::matches(&pattern, "hello"));
        assert!(!PatternMatcher::matches(&pattern, "Hello"));
    }

    #[test]
    fn test_pattern_matcher_find_all() {
        let pattern = PatternMatcher::compile_pattern(r"\d+").unwrap();
        let matches = PatternMatcher::find_all(&pattern, "abc123def456");
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_pattern_matcher_replace_all() {
        let pattern = PatternMatcher::compile_pattern(r"\d+").unwrap();
        let result = PatternMatcher::replace_all(&pattern, "abc123def456", "X");
        assert_eq!(result, "abcXdefX");
    }

    #[test]
    fn test_validator_utils_parse_severity() {
        assert_eq!(
            ValidatorUtils::parse_severity("info").unwrap(),
            ViolationSeverity::Info
        );
        assert_eq!(
            ValidatorUtils::parse_severity("warning").unwrap(),
            ViolationSeverity::Warning
        );
        assert_eq!(
            ValidatorUtils::parse_severity("error").unwrap(),
            ViolationSeverity::Error
        );
        assert_eq!(
            ValidatorUtils::parse_severity("critical").unwrap(),
            ViolationSeverity::Critical
        );
    }

    #[test]
    fn test_validator_utils_parse_severity_invalid() {
        assert!(ValidatorUtils::parse_severity("invalid").is_err());
    }

    #[test]
    fn test_ast_parser_extract_identifiers() {
        let code = "let myVar = 5;\nconst MyClass = class {};\nfunction doSomething() {}";
        let identifiers = AstParser::extract_identifiers(code);

        assert!(identifiers.iter().any(|(name, _, _)| name == "myVar"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "MyClass"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "doSomething"));
    }

    #[test]
    fn test_ast_parser_extract_functions() {
        let code = "function foo() {}\nasync function bar() {}";
        let functions = AstParser::extract_functions(code);

        assert_eq!(functions.len(), 2);
        assert!(functions.iter().any(|(name, _)| name == "foo"));
        assert!(functions.iter().any(|(name, _)| name == "bar"));
    }

    #[test]
    fn test_ast_parser_extract_classes() {
        let code = "class Foo {}\nclass Bar {}";
        let classes = AstParser::extract_classes(code);

        assert_eq!(classes.len(), 2);
        assert!(classes.iter().any(|(name, _)| name == "Foo"));
        assert!(classes.iter().any(|(name, _)| name == "Bar"));
    }

    #[test]
    fn test_ast_parser_count_complexity() {
        let code = "if (x) { if (y) { } }";
        let complexity = AstParser::count_complexity(code);
        assert!(complexity > 1);
    }

    #[test]
    fn test_validator_utils_extract_snippet() {
        let code = "line 1\nline 2\nline 3";
        let snippet = ValidatorUtils::extract_snippet(code, 2);
        assert_eq!(snippet, "line 2");
    }

    #[test]
    fn test_validator_utils_extract_lines() {
        let code = "line 1\nline 2\nline 3";
        let lines = ValidatorUtils::extract_lines(code);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line 1");
        assert_eq!(lines[1], "line 2");
        assert_eq!(lines[2], "line 3");
    }
}

