//! Unit tests for code parsing infrastructure
//!
//! Tests cover:
//! - Parsing for each supported language
//! - Syntax validation
//! - AST generation
//! - Error handling for invalid code

use workspace_tools::learning::pattern_extraction::parsers::error_handler::ParsingErrorHandler;
use workspace_tools::learning::pattern_extraction::parsers::error_handler::RecoveryStrategy;
use workspace_tools::learning::pattern_extraction::parsers::GenericCodeParser;
use workspace_tools::learning::pattern_extraction::traits::CodeParser;

// ============================================================================
// TypeScript Parser Tests
// ============================================================================

#[tokio::test]
async fn test_typescript_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        export class User {
            name: string;
            email: string;
            
            constructor(name: string, email: string) {
                this.name = name;
                this.email = email;
            }
        }
    "#;

    let result = parser.parse(code, "typescript").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "typescript");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

#[tokio::test]
async fn test_typescript_parser_functions() {
    let parser = GenericCodeParser::new();
    let code = r#"
        async function fetchUser(id: string) {
            return await api.get(`/users/${id}`);
        }
        
        export function createUser(name: string) {
            return new User(name);
        }
    "#;

    let result = parser.parse(code, "typescript").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.functions.is_empty());
    assert!(structure.functions.iter().any(|f| f.name == "fetchUser"));
    assert!(structure.functions.iter().any(|f| f.name == "createUser"));
}

#[tokio::test]
async fn test_typescript_parser_imports() {
    let parser = GenericCodeParser::new();
    let code = r#"
        import { User } from './models/user';
        import { UserService } from './services/user-service';
        import * as utils from './utils';
    "#;

    let result = parser.parse(code, "typescript").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.imports.is_empty());
    assert!(structure.imports.iter().any(|i| i.module.contains("user")));
}

// ============================================================================
// Python Parser Tests
// ============================================================================

#[tokio::test]
async fn test_python_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        class User:
            def __init__(self, name, email):
                self.name = name
                self.email = email
            
            def get_name(self):
                return self.name
    "#;

    let result = parser.parse(code, "python").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "python");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

#[tokio::test]
async fn test_python_parser_functions() {
    let parser = GenericCodeParser::new();
    let code = r#"
        def create_user(name, email):
            return User(name, email)
        
        def fetch_user(user_id):
            return db.query(User).filter_by(id=user_id).first()
    "#;

    let result = parser.parse(code, "python").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.functions.is_empty());
    assert!(structure.functions.iter().any(|f| f.name == "create_user"));
    assert!(structure.functions.iter().any(|f| f.name == "fetch_user"));
}

#[tokio::test]
async fn test_python_parser_imports() {
    let parser = GenericCodeParser::new();
    let code = r#"
        from models import User
        import services.user_service as user_service
        from utils import *
    "#;

    let result = parser.parse(code, "python").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.imports.is_empty());
}

// ============================================================================
// Rust Parser Tests
// ============================================================================

#[tokio::test]
async fn test_rust_parser_basic_struct() {
    let parser = GenericCodeParser::new();
    let code = r#"
        pub struct User {
            name: String,
            email: String,
        }
        
        impl User {
            pub fn new(name: String, email: String) -> Self {
                User { name, email }
            }
        }
    "#;

    let result = parser.parse(code, "rust").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "rust");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

#[tokio::test]
async fn test_rust_parser_functions() {
    let parser = GenericCodeParser::new();
    let code = r#"
        pub fn create_user(name: String, email: String) -> User {
            User::new(name, email)
        }
        
        async fn fetch_user(id: &str) -> Result<User> {
            Ok(User::default())
        }
    "#;

    let result = parser.parse(code, "rust").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.functions.is_empty());
    assert!(structure.functions.iter().any(|f| f.name == "create_user"));
    assert!(structure.functions.iter().any(|f| f.name == "fetch_user"));
}

#[tokio::test]
async fn test_rust_parser_imports() {
    let parser = GenericCodeParser::new();
    let code = r#"
        use crate::models::User;
        use crate::services::user_service::UserService;
        use std::collections::HashMap;
    "#;

    let result = parser.parse(code, "rust").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.imports.is_empty());
}

// ============================================================================
// Go Parser Tests
// ============================================================================

#[tokio::test]
async fn test_go_parser_basic_struct() {
    let parser = GenericCodeParser::new();
    let code = r#"
        type User struct {
            Name  string
            Email string
        }
        
        func (u *User) GetName() string {
            return u.Name
        }
    "#;

    let result = parser.parse(code, "go").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "go");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

#[tokio::test]
async fn test_go_parser_functions() {
    let parser = GenericCodeParser::new();
    let code = r#"
        func CreateUser(name, email string) *User {
            return &User{Name: name, Email: email}
        }
        
        func FetchUser(id string) (*User, error) {
            return db.GetUser(id)
        }
    "#;

    let result = parser.parse(code, "go").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.functions.is_empty());
    assert!(structure.functions.iter().any(|f| f.name == "CreateUser"));
    assert!(structure.functions.iter().any(|f| f.name == "FetchUser"));
}

// ============================================================================
// Kotlin Parser Tests
// ============================================================================

#[tokio::test]
async fn test_kotlin_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        data class User(
            val name: String,
            val email: String
        )
        
        class UserService {
            fun createUser(name: String, email: String): User {
                return User(name, email)
            }
        }
    "#;

    let result = parser.parse(code, "kotlin").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "kotlin");
    assert!(!structure.classes.is_empty());
}

// ============================================================================
// Java Parser Tests
// ============================================================================

#[tokio::test]
async fn test_java_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        public class User {
            private String name;
            private String email;
            
            public User(String name, String email) {
                this.name = name;
                this.email = email;
            }
            
            public String getName() {
                return name;
            }
        }
    "#;

    let result = parser.parse(code, "java").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "java");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

// ============================================================================
// PHP Parser Tests
// ============================================================================

#[tokio::test]
async fn test_php_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        <?php
        class User {
            private $name;
            private $email;
            
            public function __construct($name, $email) {
                $this->name = $name;
                $this->email = $email;
            }
            
            public function getName() {
                return $this->name;
            }
        }
    "#;

    let result = parser.parse(code, "php").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "php");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

// ============================================================================
// Dart Parser Tests
// ============================================================================

#[tokio::test]
async fn test_dart_parser_basic_class() {
    let parser = GenericCodeParser::new();
    let code = r#"
        class User {
            final String name;
            final String email;
            
            User(this.name, this.email);
            
            String getName() {
                return name;
            }
        }
    "#;

    let result = parser.parse(code, "dart").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "dart");
    assert!(!structure.classes.is_empty());
    assert_eq!(structure.classes[0].name, "User");
}

// ============================================================================
// Syntax Validation Tests
// ============================================================================

#[tokio::test]
async fn test_validate_syntax_valid_code() {
    let parser = GenericCodeParser::new();
    let code = r#"
        {
            let x = [1, 2, 3];
            let y = { a: 1, b: 2 };
        }
    "#;

    let result = parser.validate_syntax(code, "typescript").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_validate_syntax_unbalanced_braces() {
    let parser = GenericCodeParser::new();
    let code = r#"
        {
            let x = [1, 2, 3];
    "#;

    let result = parser.validate_syntax(code, "typescript").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_validate_syntax_unbalanced_brackets() {
    let parser = GenericCodeParser::new();
    let code = r#"
        {
            let x = [1, 2, 3;
        }
    "#;

    let result = parser.validate_syntax(code, "typescript").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_validate_syntax_unbalanced_parentheses() {
    let parser = GenericCodeParser::new();
    let code = r#"
        function test(a, b {
            return a + b;
        }
    "#;

    let result = parser.validate_syntax(code, "typescript").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_validate_syntax_with_strings() {
    let parser = GenericCodeParser::new();
    let code = r#"
        let msg = "This has { and [ and ( in it";
        let obj = { key: "value" };
    "#;

    let result = parser.validate_syntax(code, "typescript").await;
    assert!(result.is_ok());
}

// ============================================================================
// AST Generation Tests
// ============================================================================

#[tokio::test]
async fn test_extract_ast_basic() {
    let parser = GenericCodeParser::new();
    let code = r#"
        let x = 1;
        let y = 2;
    "#;

    let result = parser.extract_ast(code, "typescript").await;
    assert!(result.is_ok());

    let ast = result.unwrap();
    assert_eq!(ast.node_type, "Program");
    assert!(!ast.children.is_empty());
}

#[tokio::test]
async fn test_extract_ast_complex() {
    let parser = GenericCodeParser::new();
    let code = r#"
        class User {
            constructor(name) {
                this.name = name;
            }
        }
        
        function createUser(name) {
            return new User(name);
        }
    "#;

    let result = parser.extract_ast(code, "typescript").await;
    assert!(result.is_ok());

    let ast = result.unwrap();
    assert_eq!(ast.node_type, "Program");
    assert!(!ast.children.is_empty());
}

// ============================================================================
// Error Handling Tests
// ============================================================================

#[tokio::test]
async fn test_unsupported_language() {
    let parser = GenericCodeParser::new();
    let code = "some code";

    let result = parser.parse(code, "cobol").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_empty_code() {
    let parser = GenericCodeParser::new();
    let code = "";

    let result = parser.parse(code, "typescript").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert_eq!(structure.language, "typescript");
}

#[tokio::test]
async fn test_code_with_comments() {
    let parser = GenericCodeParser::new();
    let code = r#"
        // This is a comment
        class User {
            // Constructor
            constructor(name) {
                this.name = name;
            }
        }
    "#;

    let result = parser.parse(code, "typescript").await;
    assert!(result.is_ok());

    let structure = result.unwrap();
    assert!(!structure.classes.is_empty());
}

// ============================================================================
// Error Handler Tests
// ============================================================================

#[test]
fn test_error_handler_validate_syntax() {
    let handler = ParsingErrorHandler::default();
    let code = "{ let x = [1, 2, 3]; }";

    let result = handler.validate_syntax(code, "typescript");
    assert!(result.is_ok());
}

#[test]
fn test_error_handler_validate_syntax_error() {
    let handler = ParsingErrorHandler::default();
    let code = "{ let x = [1, 2, 3; }";

    let result = handler.validate_syntax(code, "typescript");
    assert!(result.is_err());
}

#[test]
fn test_error_handler_validate_language() {
    let handler = ParsingErrorHandler::default();

    let result = handler.validate_language("typescript");
    assert!(result.is_ok());

    let result = handler.validate_language("cobol");
    assert!(result.is_err());
}

#[test]
fn test_error_handler_recovery_strategy_skip() {
    let handler = ParsingErrorHandler::new(RecoveryStrategy::Skip, false);
    assert!(handler.should_continue_on_error());
}

#[test]
fn test_error_handler_recovery_strategy_fail() {
    let handler = ParsingErrorHandler::new(RecoveryStrategy::Fail, false);
    assert!(!handler.should_continue_on_error());
}

// ============================================================================
// Integration Tests
// ============================================================================

#[tokio::test]
async fn test_parse_multiple_languages() {
    let parser = GenericCodeParser::new();

    let languages = vec![
        "typescript",
        "python",
        "rust",
        "go",
        "kotlin",
        "java",
        "php",
        "dart",
    ];

    for lang in languages {
        let code = "class Test { }";
        let result = parser.parse(code, lang).await;
        assert!(result.is_ok(), "Failed to parse {}", lang);
    }
}

#[tokio::test]
async fn test_parse_and_validate_syntax() {
    let parser = GenericCodeParser::new();
    let code = r#"
        class User {
            constructor(name) {
                this.name = name;
            }
        }
    "#;

    // First validate syntax
    let syntax_result = parser.validate_syntax(code, "typescript").await;
    assert!(syntax_result.is_ok());

    // Then parse
    let parse_result = parser.parse(code, "typescript").await;
    assert!(parse_result.is_ok());
}

#[tokio::test]
async fn test_parse_extract_ast_consistency() {
    let parser = GenericCodeParser::new();
    let code = "let x = 1;";

    let parse_result = parser.parse(code, "typescript").await;
    assert!(parse_result.is_ok());

    let ast_result = parser.extract_ast(code, "typescript").await;
    assert!(ast_result.is_ok());

    let ast = ast_result.unwrap();
    assert_eq!(ast.node_type, "Program");
}
