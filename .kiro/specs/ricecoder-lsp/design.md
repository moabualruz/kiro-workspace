# Ricecoder LSP Integration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: MVP

---

## Overview

The LSP module provides Language Server Protocol integration for semantic code understanding, diagnostics, and codebase-wide search capabilities.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    LSP Manager                               │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    LSP      │  │   Symbol    │  │    Diagnostics      │ │
│  │   Client    │  │   Index     │  │    Collector        │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Semantic   │  │   Code      │  │    Hover            │ │
│  │   Search    │  │   Actions   │  │    Provider         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### LspManager
- Central coordinator for LSP
- Manages language server connections
- Handles server lifecycle

### LspClient
- Communicates with language servers
- Handles LSP protocol
- Manages requests/responses

### SymbolIndex
- Indexes symbols from LSP
- Provides fast symbol lookup
- Handles incremental updates

### DiagnosticsCollector
- Collects diagnostics from LSP
- Aggregates across files
- Provides diagnostic queries

### SemanticSearch
- Semantic code search
- Symbol-aware search
- Reference finding

### CodeActions
- Provides code actions
- Handles quick fixes
- Supports refactoring

### HoverProvider
- Provides hover information
- Shows type information
- Shows documentation

## Data Models

```rust
pub struct LspConfig {
    pub servers: HashMap<String, ServerConfig>,
    pub auto_start: bool,
    pub timeout: Duration,
}

pub struct ServerConfig {
    pub command: String,
    pub args: Vec<String>,
    pub languages: Vec<String>,
    pub root_patterns: Vec<String>,
}

pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub location: Location,
    pub container: Option<String>,
    pub detail: Option<String>,
}

pub enum SymbolKind {
    File,
    Module,
    Namespace,
    Package,
    Class,
    Method,
    Property,
    Field,
    Constructor,
    Enum,
    Interface,
    Function,
    Variable,
    Constant,
    String,
    Number,
    Boolean,
    Array,
    Object,
    Key,
    Null,
    EnumMember,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

pub struct Location {
    pub uri: String,
    pub range: Range,
}

pub struct Range {
    pub start: Position,
    pub end: Position,
}

pub struct Position {
    pub line: u32,
    pub character: u32,
}

pub struct Diagnostic {
    pub range: Range,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,
    pub source: Option<String>,
    pub message: String,
    pub related: Vec<RelatedInformation>,
}

pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

pub struct CodeAction {
    pub title: String,
    pub kind: CodeActionKind,
    pub diagnostics: Vec<Diagnostic>,
    pub edit: Option<WorkspaceEdit>,
    pub command: Option<Command>,
}

pub enum CodeActionKind {
    QuickFix,
    Refactor,
    RefactorExtract,
    RefactorInline,
    RefactorRewrite,
    Source,
    SourceOrganizeImports,
}

pub struct HoverInfo {
    pub contents: String,
    pub range: Option<Range>,
}
```

## LSP Communication

```rust
impl LspClient {
    pub async fn initialize(&mut self, root: &Path) -> Result<InitializeResult, LspError> {
        let params = InitializeParams {
            root_uri: Some(Url::from_file_path(root).unwrap()),
            capabilities: self.client_capabilities(),
            ..Default::default()
        };
        self.request("initialize", params).await
    }
    
    pub async fn document_symbols(&self, uri: &str) -> Result<Vec<Symbol>, LspError> {
        let params = DocumentSymbolParams {
            text_document: TextDocumentIdentifier { uri: uri.to_string() },
        };
        self.request("textDocument/documentSymbol", params).await
    }
    
    pub async fn references(&self, uri: &str, position: Position) -> Result<Vec<Location>, LspError> {
        let params = ReferenceParams {
            text_document_position: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri: uri.to_string() },
                position,
            },
            context: ReferenceContext { include_declaration: true },
        };
        self.request("textDocument/references", params).await
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Symbol Index Consistency
*For any* file change, the symbol index SHALL be updated to reflect the current state.
**Validates: Requirements 1.1, 1.2**

### Property 2: Diagnostic Accuracy
*For any* file, diagnostics SHALL match the language server's reported diagnostics.
**Validates: Requirements 2.1, 2.2**

### Property 3: Reference Completeness
*For any* symbol, finding references SHALL return all references in the workspace.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum LspError {
    #[error("Server not found: {0}")]
    ServerNotFound(String),
    
    #[error("Server failed to start: {0}")]
    StartFailed(String),
    
    #[error("Request failed: {0}")]
    RequestFailed(String),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("Protocol error: {0}")]
    ProtocolError(String),
}
```

## Testing Strategy

### Unit Tests
- LSP client tests
- Symbol index tests
- Diagnostic tests

### Property-Based Tests
- Symbol index consistency
- Diagnostic accuracy
- Reference completeness

### Integration Tests
- Real language server tests
- Multi-file tests

---

## Dependencies

- `lsp-types` - LSP type definitions
- `tokio` - Async runtime
- `serde_json` - JSON-RPC
