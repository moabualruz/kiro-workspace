//! Unit tests for naming pattern extraction
//!
//! Tests cover:
//! - Identifier classification accuracy
//! - Naming convention detection
//! - Pattern extraction accuracy (≥ 80%)
//! - Edge cases (empty code, single identifier)
//!
//! **Feature: pattern-extraction, Property 1: Naming Pattern Extraction Completeness**
//! **Validates: Requirements F3-1-1.1, F3-1-1.2**

use workspace_tools::learning::pattern_extraction::traits::NamingPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::naming_extractor::DefaultNamingPatternExtractor;
use workspace_tools::learning::pattern_extraction::models::{IdentifierType, NamingConvention};

// ============================================================================
// Naming Convention Detection Tests
// ============================================================================

#[test]
fn test_detect_pascal_case_simple() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("User"),
        NamingConvention::PascalCase
    );
}

#[test]
fn test_detect_pascal_case_multiple_words() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("UserService"),
        NamingConvention::PascalCase
    );
    assert_eq!(
        extractor.detect_convention_for_name("HttpClientFactory"),
        NamingConvention::PascalCase
    );
}

#[test]
fn test_detect_camel_case_simple() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("userName"),
        NamingConvention::CamelCase
    );
}

#[test]
fn test_detect_camel_case_multiple_words() {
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
fn test_detect_snake_case_simple() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("user_name"),
        NamingConvention::SnakeCase
    );
}

#[test]
fn test_detect_snake_case_multiple_words() {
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
fn test_detect_kebab_case_simple() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("user-name"),
        NamingConvention::KebabCase
    );
}

#[test]
fn test_detect_kebab_case_multiple_words() {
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
fn test_detect_upper_case_simple() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("MAX_SIZE"),
        NamingConvention::UpperCase
    );
}

#[test]
fn test_detect_upper_case_multiple_words() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.detect_convention_for_name("API_KEY"),
        NamingConvention::UpperCase
    );
    assert_eq!(
        extractor.detect_convention_for_name("HTTP_STATUS_CODE"),
        NamingConvention::UpperCase
    );
}

// ============================================================================
// Identifier Classification Tests
// ============================================================================

#[test]
fn test_classify_class_identifier() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.classify_identifier("User", "class definition"),
        IdentifierType::Class
    );
    assert_eq!(
        extractor.classify_identifier("UserService", "class definition at line 5"),
        IdentifierType::Class
    );
}

#[test]
fn test_classify_function_identifier() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.classify_identifier("getUserName", "function definition"),
        IdentifierType::Function
    );
    assert_eq!(
        extractor.classify_identifier("createUser", "method definition"),
        IdentifierType::Function
    );
}

#[test]
fn test_classify_variable_identifier() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.classify_identifier("userName", "variable"),
        IdentifierType::Variable
    );
    assert_eq!(
        extractor.classify_identifier("count", "identifier at line 10"),
        IdentifierType::Variable
    );
}

#[test]
fn test_classify_file_identifier() {
    let extractor = DefaultNamingPatternExtractor::new();
    assert_eq!(
        extractor.classify_identifier("user.ts", "file"),
        IdentifierType::File
    );
}

// ============================================================================
// Convention Detection from List Tests
// ============================================================================

#[test]
fn test_detect_convention_camel_case_list() {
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
fn test_detect_convention_pascal_case_list() {
    let extractor = DefaultNamingPatternExtractor::new();
    let names = vec![
        "UserService".to_string(),
        "HttpClient".to_string(),
        "DatabaseConnection".to_string(),
    ];
    assert_eq!(
        extractor.detect_convention(&names),
        NamingConvention::PascalCase
    );
}

#[test]
fn test_detect_convention_snake_case_list() {
    let extractor = DefaultNamingPatternExtractor::new();
    let names = vec![
        "get_user_name".to_string(),
        "create_user".to_string(),
        "delete_user".to_string(),
    ];
    assert_eq!(
        extractor.detect_convention(&names),
        NamingConvention::SnakeCase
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

#[test]
fn test_detect_convention_single_name() {
    let extractor = DefaultNamingPatternExtractor::new();
    let names = vec!["getUserName".to_string()];
    assert_eq!(
        extractor.detect_convention(&names),
        NamingConvention::CamelCase
    );
}

#[test]
fn test_detect_convention_mixed_list() {
    let extractor = DefaultNamingPatternExtractor::new();
    let names = vec![
        "getUserName".to_string(),
        "createUser".to_string(),
        "UserService".to_string(), // One PascalCase
    ];
    // Should return the most common convention (camelCase appears 2 times)
    assert_eq!(
        extractor.detect_convention(&names),
        NamingConvention::CamelCase
    );
}

// ============================================================================
// Pattern Extraction Tests
// ============================================================================

#[tokio::test]
async fn test_extract_typescript_class_names() {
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
    assert_eq!(
        class_pattern.unwrap().naming_convention,
        NamingConvention::PascalCase
    );
}

#[tokio::test]
async fn test_extract_typescript_function_names() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        function getUserName() {
            return "John";
        }
        
        function createUser(name) {
            return { name };
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    let function_patterns: Vec<_> = patterns
        .iter()
        .filter(|p| p.identifier_type == IdentifierType::Function)
        .collect();

    assert!(!function_patterns.is_empty());
    // All functions should use camelCase
    for pattern in function_patterns {
        assert_eq!(
            pattern.naming_convention,
            NamingConvention::CamelCase,
            "Function {} should be camelCase",
            pattern.identifier_name
        );
    }
}

#[tokio::test]
async fn test_extract_python_snake_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService:
            def get_user_name(self):
                user_name = "John"
                return user_name
    "#;

    let result = extractor.extract(code, "python").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());

    // Check that we extracted patterns
    let class_pattern = patterns
        .iter()
        .find(|p| p.identifier_type == IdentifierType::Class);
    assert!(class_pattern.is_some());
}

#[tokio::test]
async fn test_extract_rust_snake_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        pub struct UserService {
            user_name: String,
        }
        
        impl UserService {
            pub fn get_user_name(&self) -> String {
                self.user_name.clone()
            }
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_go_pascal_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        type UserService struct {
            UserName string
        }
        
        func (u *UserService) GetUserName() string {
            return u.UserName
        }
    "#;

    let result = extractor.extract(code, "go").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_kotlin_camel_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService {
            fun getUserName(): String {
                val userName = "John"
                return userName
            }
        }
    "#;

    let result = extractor.extract(code, "kotlin").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_java_pascal_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        public class UserService {
            public String getUserName() {
                String userName = "John";
                return userName;
            }
        }
    "#;

    let result = extractor.extract(code, "java").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_php_camel_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        <?php
        class UserService {
            public function getUserName() {
                $userName = "John";
                return $userName;
            }
        }
    "#;

    let result = extractor.extract(code, "php").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_dart_camel_case() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService {
            String getUserName() {
                String userName = "John";
                return userName;
            }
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

#[tokio::test]
async fn test_extract_empty_code() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = "";

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    // Empty code should result in empty patterns
    assert!(patterns.is_empty());
}

#[tokio::test]
async fn test_extract_single_identifier() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = "class User { }";

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
    assert_eq!(patterns.len(), 1);
    assert_eq!(patterns[0].identifier_name, "User");
}

#[tokio::test]
async fn test_extract_multiple_identifiers() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService {
            getUserName() { }
            createUser() { }
            deleteUser() { }
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(patterns.len() >= 4); // At least class + 3 functions
}

#[tokio::test]
async fn test_extract_with_comments() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        // This is a comment
        class UserService {
            // Get user name
            getUserName() {
                return "John";
            }
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    assert!(!patterns.is_empty());
}

#[tokio::test]
async fn test_extract_with_special_characters() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class User$Service {
            get_user_name$() { }
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());
}

// ============================================================================
// Accuracy Tests
// ============================================================================

#[tokio::test]
async fn test_extraction_accuracy_typescript() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService {
            getUserName() { }
            createUser() { }
            deleteUser() { }
            updateUser() { }
        }
        
        class ProductService {
            getProductName() { }
            createProduct() { }
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();

    // Count patterns by type
    let classes: Vec<_> = patterns
        .iter()
        .filter(|p| p.identifier_type == IdentifierType::Class)
        .collect();
    let functions: Vec<_> = patterns
        .iter()
        .filter(|p| p.identifier_type == IdentifierType::Function)
        .collect();

    // Should have 2 classes
    assert_eq!(classes.len(), 2);

    // Should have 6 functions
    assert_eq!(functions.len(), 6);

    // All classes should be PascalCase
    for class in classes {
        assert_eq!(class.naming_convention, NamingConvention::PascalCase);
    }

    // All functions should be camelCase
    for func in functions {
        assert_eq!(func.naming_convention, NamingConvention::CamelCase);
    }
}

#[tokio::test]
async fn test_extraction_accuracy_python() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService:
            def get_user_name(self):
                pass
            
            def create_user(self):
                pass
            
            def delete_user(self):
                pass
        
        class ProductService:
            def get_product_name(self):
                pass
    "#;

    let result = extractor.extract(code, "python").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();

    // Count patterns by type
    let classes: Vec<_> = patterns
        .iter()
        .filter(|p| p.identifier_type == IdentifierType::Class)
        .collect();
    let functions: Vec<_> = patterns
        .iter()
        .filter(|p| p.identifier_type == IdentifierType::Function)
        .collect();

    // Should have 2 classes
    assert_eq!(classes.len(), 2);

    // Should have 4 functions
    assert_eq!(functions.len(), 4);

    // All classes should be PascalCase
    for class in classes {
        assert_eq!(class.naming_convention, NamingConvention::PascalCase);
    }

    // All functions should be snake_case
    for func in functions {
        assert_eq!(func.naming_convention, NamingConvention::SnakeCase);
    }
}

// ============================================================================
// Integration Tests
// ============================================================================

#[tokio::test]
async fn test_extract_all_languages() {
    let extractor = DefaultNamingPatternExtractor::new();

    let test_cases = vec![
        ("typescript", "class User { }"),
        ("python", "class User: pass"),
        ("rust", "struct User { }"),
        ("go", "type User struct { }"),
        ("kotlin", "class User { }"),
        ("java", "class User { }"),
        ("php", "class User { }"),
        ("dart", "class User { }"),
    ];

    for (language, code) in test_cases {
        let result = extractor.extract(code, language).await;
        assert!(result.is_ok(), "Failed to extract from {}", language);

        let patterns = result.unwrap();
        assert!(
            !patterns.is_empty(),
            "No patterns extracted from {}",
            language
        );
    }
}

#[tokio::test]
async fn test_extract_consistency() {
    let extractor = DefaultNamingPatternExtractor::new();
    let code = r#"
        class UserService {
            getUserName() { }
        }
    "#;

    // Extract twice and verify consistency
    let result1 = extractor.extract(code, "typescript").await;
    let result2 = extractor.extract(code, "typescript").await;

    assert!(result1.is_ok());
    assert!(result2.is_ok());

    let patterns1 = result1.unwrap();
    let patterns2 = result2.unwrap();

    // Should have same number of patterns
    assert_eq!(patterns1.len(), patterns2.len());

    // Patterns should be identical
    for (p1, p2) in patterns1.iter().zip(patterns2.iter()) {
        assert_eq!(p1.identifier_name, p2.identifier_name);
        assert_eq!(p1.identifier_type, p2.identifier_type);
        assert_eq!(p1.naming_convention, p2.naming_convention);
    }
}
