//! Code parsers for different programming languages
//!
//! This module contains concrete implementations of code parsers.
//! The CodeParser trait is defined in the traits module.

pub mod code_parser;
pub mod error_handler;
pub mod language_parsers;

pub use code_parser::GenericCodeParser;
pub use error_handler::{ParsingError, ParsingErrorHandler, RecoveryStrategy};

/// Represents the structure of parsed code
#[derive(Debug, Clone)]
pub struct CodeStructure {
    pub language: String,
    pub identifiers: Vec<Identifier>,
    pub functions: Vec<Function>,
    pub classes: Vec<Class>,
    pub imports: Vec<Import>,
}

/// Represents an identifier in code
#[derive(Debug, Clone)]
pub struct Identifier {
    pub name: String,
    pub identifier_type: String,
    pub line: usize,
    pub column: usize,
}

/// Represents a function definition
#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub return_type: Option<String>,
    pub line: usize,
}

/// Represents a class definition
#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    pub methods: Vec<String>,
    pub properties: Vec<String>,
    pub line: usize,
}

/// Represents an import statement
#[derive(Debug, Clone)]
pub struct Import {
    pub module: String,
    pub items: Vec<String>,
    pub line: usize,
}

/// Represents an abstract syntax tree node
#[derive(Debug, Clone)]
pub struct AstNode {
    pub node_type: String,
    pub value: Option<String>,
    pub children: Vec<AstNode>,
}
