//! Concrete implementation of the CodeParser trait
//!
//! This module provides language-agnostic code parsing using regex-based analysis.
//! For production use, language-specific parsers (tree-sitter, syn, etc.) should be integrated.

use crate::learning::pattern_extraction::traits::CodeParser;
use crate::learning::pattern_extraction::parsers::{AstNode, CodeStructure, Class, Function, Identifier, Import};
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use regex::Regex;

/// Generic code parser implementation
pub struct GenericCodeParser;

impl GenericCodeParser {
    /// Create a new generic code parser
    pub fn new() -> Self {
        GenericCodeParser
    }

    /// Parse identifiers from code
    fn parse_identifiers(&self, code: &str, language: &str) -> Vec<Identifier> {
        let mut identifiers = Vec::new();
        
        // Simple regex-based identifier extraction
        // This is a basic implementation; production code should use language-specific parsers
        let identifier_pattern = match language {
            "typescript" | "javascript" => r"(?:const|let|var|function|class|interface|type)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)",
            "python" => r"(?:def|class)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "rust" => r"(?:fn|struct|enum|trait|impl|pub fn|pub struct)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "go" => r"(?:func|type|const|var)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "kotlin" => r"(?:fun|class|interface|object|data class)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "java" => r"(?:public|private|protected)?\s*(?:static)?\s*(?:class|interface|enum)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "php" => r"(?:function|class|interface)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "dart" => r"(?:class|void|int|String|bool|dynamic)\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            _ => r"([a-zA-Z_][a-zA-Z0-9_]*)",
        };

        if let Ok(re) = Regex::new(identifier_pattern) {
            for (line_num, line) in code.lines().enumerate() {
                for cap in re.captures_iter(line) {
                    if let Some(name_match) = cap.get(1) {
                        identifiers.push(Identifier {
                            name: name_match.as_str().to_string(),
                            identifier_type: "identifier".to_string(),
                            line: line_num + 1,
                            column: name_match.start(),
                        });
                    }
                }
            }
        }

        identifiers
    }

    /// Parse function definitions from code
    fn parse_functions(&self, code: &str, language: &str) -> Vec<Function> {
        let mut functions = Vec::new();

        let function_pattern = match language {
            "typescript" | "javascript" => r"(?:async\s+)?(?:function\s+)?([a-zA-Z_$][a-zA-Z0-9_$]*)\s*\(",
            "python" => r"def\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "rust" => r"(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "go" => r"func\s+(?:\([^)]*\)\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "kotlin" => r"(?:fun|suspend fun)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "java" => r"(?:public|private|protected)?\s*(?:static)?\s*(?:void|int|String|boolean|[A-Z][a-zA-Z0-9_]*)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "php" => r"function\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            "dart" => r"(?:void|int|String|bool|dynamic|Future)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            _ => r"(?:function|fn|def)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
        };

        if let Ok(re) = Regex::new(function_pattern) {
            for (line_num, line) in code.lines().enumerate() {
                for cap in re.captures_iter(line) {
                    if let Some(name_match) = cap.get(1) {
                        functions.push(Function {
                            name: name_match.as_str().to_string(),
                            parameters: Vec::new(),
                            return_type: None,
                            line: line_num + 1,
                        });
                    }
                }
            }
        }

        functions
    }

    /// Parse class definitions from code
    fn parse_classes(&self, code: &str, language: &str) -> Vec<Class> {
        let mut classes = Vec::new();

        let class_pattern = match language {
            "typescript" | "javascript" => r"(?:export\s+)?(?:abstract\s+)?class\s+([a-zA-Z_$][a-zA-Z0-9_$]*)",
            "python" => r"class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "rust" => r"(?:pub\s+)?struct\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "go" => r"type\s+([a-zA-Z_][a-zA-Z0-9_]*)\s+struct",
            "kotlin" => r"(?:data\s+)?class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "java" => r"(?:public|private|protected)?\s*(?:abstract)?\s*class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "php" => r"class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            "dart" => r"class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            _ => r"class\s+([a-zA-Z_][a-zA-Z0-9_]*)",
        };

        if let Ok(re) = Regex::new(class_pattern) {
            for (line_num, line) in code.lines().enumerate() {
                for cap in re.captures_iter(line) {
                    if let Some(name_match) = cap.get(1) {
                        classes.push(Class {
                            name: name_match.as_str().to_string(),
                            methods: Vec::new(),
                            properties: Vec::new(),
                            line: line_num + 1,
                        });
                    }
                }
            }
        }

        classes
    }

    /// Parse import statements from code
    fn parse_imports(&self, code: &str, language: &str) -> Vec<Import> {
        let mut imports = Vec::new();

        let import_pattern = match language {
            "typescript" | "javascript" => r#"(?:import|require)\s+(?:\{[^}]*\}|[a-zA-Z_$][a-zA-Z0-9_$]*)\s+from\s+['"]([^'"]+)['"]"#,
            "python" => r"(?:import|from)\s+([a-zA-Z0-9_.]+)",
            "rust" => r"use\s+([a-zA-Z0-9_:]+)",
            "go" => r#"import\s+(?:\(|")?([a-zA-Z0-9_/]+)"#,
            "kotlin" => r"import\s+([a-zA-Z0-9_.]+)",
            "java" => r"import\s+(?:static\s+)?([a-zA-Z0-9_.]+)",
            "php" => r#"(?:require|include|use)\s+['"]?([a-zA-Z0-9_/\.]+)['"]?"#,
            "dart" => r#"(?:import|export)\s+['"]([a-zA-Z0-9_/\.]+)['"]"#,
            _ => r#"(?:import|require|use)\s+['"]?([a-zA-Z0-9_/\.]+)['"]?"#,
        };

        if let Ok(re) = Regex::new(import_pattern) {
            for (line_num, line) in code.lines().enumerate() {
                for cap in re.captures_iter(line) {
                    if let Some(module_match) = cap.get(1) {
                        imports.push(Import {
                            module: module_match.as_str().to_string(),
                            items: Vec::new(),
                            line: line_num + 1,
                        });
                    }
                }
            }
        }

        imports
    }

    /// Build a simple AST from code
    fn build_ast(&self, code: &str) -> AstNode {
        let mut root = AstNode {
            node_type: "Program".to_string(),
            value: None,
            children: Vec::new(),
        };

        // Create nodes for each line
        for (_line_num, line) in code.lines().enumerate() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with("#") {
                root.children.push(AstNode {
                    node_type: "Statement".to_string(),
                    value: Some(trimmed.to_string()),
                    children: Vec::new(),
                });
            }
        }

        root
    }
}

impl Default for GenericCodeParser {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CodeParser for GenericCodeParser {
    async fn parse(&self, code: &str, language: &str) -> Result<CodeStructure> {
        // Validate language is supported
        let supported_languages = vec![
            "typescript", "javascript", "python", "rust", "go", "kotlin", "java", "php", "dart",
        ];
        
        if !supported_languages.contains(&language) {
            return Err(anyhow!(
                "Unsupported language: {}. Supported languages: {}",
                language,
                supported_languages.join(", ")
            ));
        }

        // Parse code structure
        let identifiers = self.parse_identifiers(code, language);
        let functions = self.parse_functions(code, language);
        let classes = self.parse_classes(code, language);
        let imports = self.parse_imports(code, language);

        Ok(CodeStructure {
            language: language.to_string(),
            identifiers,
            functions,
            classes,
            imports,
        })
    }

    async fn validate_syntax(&self, code: &str, language: &str) -> Result<()> {
        // Basic validation: check for balanced braces/brackets
        let mut brace_count = 0;
        let mut bracket_count = 0;
        let mut paren_count = 0;
        let mut in_string = false;
        let mut string_char = ' ';

        for ch in code.chars() {
            match ch {
                '"' | '\'' if !in_string => {
                    in_string = true;
                    string_char = ch;
                }
                c if in_string && c == string_char => {
                    in_string = false;
                }
                '{' if !in_string => brace_count += 1,
                '}' if !in_string => brace_count -= 1,
                '[' if !in_string => bracket_count += 1,
                ']' if !in_string => bracket_count -= 1,
                '(' if !in_string => paren_count += 1,
                ')' if !in_string => paren_count -= 1,
                _ => {}
            }
        }

        if brace_count != 0 || bracket_count != 0 || paren_count != 0 {
            return Err(anyhow!(
                "Syntax error: unbalanced braces/brackets/parentheses in {} code",
                language
            ));
        }

        Ok(())
    }

    async fn extract_ast(&self, code: &str, language: &str) -> Result<AstNode> {
        // Validate syntax first
        self.validate_syntax(code, language).await?;

        // Build and return AST
        Ok(self.build_ast(code))
    }
}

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
