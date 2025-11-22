#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typescript_parser() {
        let code = "class User { }";
        let result = TypeScriptParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_python_parser() {
        let code = "class User: pass";
        let result = PythonParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_rust_parser() {
        let code = "struct User { }";
        let result = RustParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_go_parser() {
        let code = "type User struct { }";
        let result = GoParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_kotlin_parser() {
        let code = "class User { }";
        let result = KotlinParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_java_parser() {
        let code = "public class User { }";
        let result = JavaParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_php_parser() {
        let code = "class User { }";
        let result = PhpParser::parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_dart_parser() {
        let code = "class User { }";
        let result = DartParser::parse(code);
        assert!(result.is_ok());
    }
}

