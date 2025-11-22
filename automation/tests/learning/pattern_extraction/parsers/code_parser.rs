#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_parse_typescript() {
        let parser = GenericCodeParser::new();
        let code = r#"
            class User {
                name: string;
                email: string;
            }
            
            function createUser(name: string) {
                return new User();
            }
        "#;

        let result = parser.parse(code, "typescript").await;
        assert!(result.is_ok());
        
        let structure = result.unwrap();
        assert_eq!(structure.language, "typescript");
        assert!(!structure.classes.is_empty());
        assert!(!structure.functions.is_empty());
    }

    #[tokio::test]
    async fn test_parse_python() {
        let parser = GenericCodeParser::new();
        let code = r#"
            class User:
                def __init__(self, name):
                    self.name = name
            
            def create_user(name):
                return User(name)
        "#;

        let result = parser.parse(code, "python").await;
        assert!(result.is_ok());
        
        let structure = result.unwrap();
        assert_eq!(structure.language, "python");
        assert!(!structure.classes.is_empty());
        assert!(!structure.functions.is_empty());
    }

    #[tokio::test]
    async fn test_validate_syntax_valid() {
        let parser = GenericCodeParser::new();
        let code = "{ let x = [1, 2, 3]; }";
        
        let result = parser.validate_syntax(code, "typescript").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_validate_syntax_invalid() {
        let parser = GenericCodeParser::new();
        let code = "{ let x = [1, 2, 3; }";
        
        let result = parser.validate_syntax(code, "typescript").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_extract_ast() {
        let parser = GenericCodeParser::new();
        let code = "let x = 1;\nlet y = 2;";
        
        let result = parser.extract_ast(code, "typescript").await;
        assert!(result.is_ok());
        
        let ast = result.unwrap();
        assert_eq!(ast.node_type, "Program");
        assert!(!ast.children.is_empty());
    }

    #[tokio::test]
    async fn test_unsupported_language() {
        let parser = GenericCodeParser::new();
        let code = "some code";
        
        let result = parser.parse(code, "cobol").await;
        assert!(result.is_err());
    }
}

