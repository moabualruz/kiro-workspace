#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_pascal_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("UserService"),
            NamingConvention::PascalCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("HttpClient"),
            NamingConvention::PascalCase
        );
    }

    #[test]
    fn test_detect_camel_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("getUserName"),
            NamingConvention::CamelCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("createHttpClient"),
            NamingConvention::CamelCase
        );
    }

    #[test]
    fn test_detect_snake_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("get_user_name"),
            NamingConvention::SnakeCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("create_http_client"),
            NamingConvention::SnakeCase
        );
    }

    #[test]
    fn test_detect_kebab_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("get-user-name"),
            NamingConvention::KebabCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("create-http-client"),
            NamingConvention::KebabCase
        );
    }

    #[test]
    fn test_detect_upper_case() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.detect_convention_for_name("MAX_SIZE"),
            NamingConvention::UpperCase
        );
        assert_eq!(
            extractor.detect_convention_for_name("API_KEY"),
            NamingConvention::UpperCase
        );
    }

    #[test]
    fn test_classify_identifier() {
        let extractor = DefaultNamingPatternExtractor::new();
        assert_eq!(
            extractor.classify_identifier("User", "class definition"),
            IdentifierType::Class
        );
        assert_eq!(
            extractor.classify_identifier("getUserName", "function definition"),
            IdentifierType::Function
        );
        assert_eq!(
            extractor.classify_identifier("userName", "variable"),
            IdentifierType::Variable
        );
    }

    #[test]
    fn test_detect_convention_from_list() {
        let extractor = DefaultNamingPatternExtractor::new();
        let names = vec![
            "getUserName".to_string(),
            "createUser".to_string(),
            "deleteUser".to_string(),
        ];
        assert_eq!(
            extractor.detect_convention(&names),
            NamingConvention::CamelCase
        );
    }

    #[test]
    fn test_detect_convention_empty_list() {
        let extractor = DefaultNamingPatternExtractor::new();
        let names = vec![];
        assert_eq!(
            extractor.detect_convention(&names),
            NamingConvention::CamelCase
        );
    }

    #[tokio::test]
    async fn test_extract_typescript() {
        let extractor = DefaultNamingPatternExtractor::new();
        let code = r#"
            class UserService {
                getUserName() {
                    let userName = "John";
                }
            }
        "#;

        let result = extractor.extract(code, "typescript").await;
        assert!(result.is_ok());

        let patterns = result.unwrap();
        assert!(!patterns.is_empty());

        // Check that we extracted class name
        let class_pattern = patterns
            .iter()
            .find(|p| p.identifier_type == IdentifierType::Class);
        assert!(class_pattern.is_some());
    }

    #[tokio::test]
    async fn test_extract_python() {
        let extractor = DefaultNamingPatternExtractor::new();
        let code = r#"
            class UserService:
                def get_user_name(self):
                    user_name = "John"
        "#;

        let result = extractor.extract(code, "python").await;
        assert!(result.is_ok());

        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
    }
}

