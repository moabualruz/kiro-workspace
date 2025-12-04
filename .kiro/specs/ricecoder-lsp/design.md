# LSP Integration - Design

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The LSP Integration feature provides semantic code analysis through the Language Server Protocol. It enables ricecoder to understand code structure, provide diagnostics, suggest fixes, and offer contextual information about code elements.

The implementation prioritizes code reusability across ricecoder crates by leveraging shared utilities from `ricecoder-storage`, `ricecoder-files`, and other shared crates instead of duplicating code. This reduces maintenance burden and ensures consistency across the ricecoder ecosystem.

## Project Location

**All implementation MUST be in**: `projects/ricecoder/crates/ricecoder-lsp/`

**Directory Structure**:
```
projects/ricecoder/crates/ricecoder-lsp/
├── src/
│   ├── lib.rs                      # Public API re-exports
│   ├── types.rs                    # Core LSP types (Position, Range, Diagnostic, etc.)
│   ├── transport.rs                # JSON-RPC message transport
│   ├── server.rs                   # LSP server lifecycle and request routing
│   ├── semantic/
│   │   ├── mod.rs                  # Semantic analyzer trait and factory
│   │   ├── rust_analyzer.rs        # Rust-specific analysis
│   │   ├── typescript_analyzer.rs  # TypeScript-specific analysis
│   │   ├── python_analyzer.rs      # Python-specific analysis
│   │   └── fallback_analyzer.rs    # Fallback for unknown languages
│   ├── diagnostics/
│   │   ├── mod.rs                  # DiagnosticsEngine trait
│   │   ├── rust_rules.rs           # Rust diagnostic rules
│   │   ├── typescript_rules.rs     # TypeScript diagnostic rules
│   │   └── python_rules.rs         # Python diagnostic rules
│   ├── code_actions/
│   │   ├── mod.rs                  # CodeActionsEngine trait
│   │   └── applier.rs              # Code action application logic
│   └── handlers/                   # (Future) LSP request handlers
├── tests/
│   └── integration_tests.rs        # Integration tests
├── Cargo.toml                      # Crate manifest
└── README.md                       # Crate documentation
```

**DO NOT place code in**: `automation/src/lsp/` - This is incorrect and will be removed.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    LSP Client (IDE)                         │
└────────────────────────┬────────────────────────────────────┘
                         │ LSP Protocol (JSON-RPC)
                         │
┌────────────────────────▼────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load parser plugins for detected language               │
│  - Load diagnostic rules for detected language             │
│  - Load code action transformations                        │
│  - Fallback to generic analysis if unconfigured            │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              LSP Server (ricecoder) - Language-Agnostic     │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              LSP Protocol Handler                     │  │
│  │  - Initialize/Shutdown                               │  │
│  │  - Document Synchronization                          │  │
│  │  - Request Routing                                   │  │
│  └──────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │    Semantic Analysis Engine (Generic + Pluggable)     │  │
│  │  ┌────────────────┐  ┌────────────────┐              │  │
│  │  │  Generic AST   │  │  Symbol Index  │              │  │
│  │  │  Parser        │  │  - Lookup      │              │  │
│  │  │  - Fallback    │  │  - References  │              │  │
│  │  │  - Pluggable   │  │  - Definitions │              │  │
│  │  │    providers   │  │  (Language-    │              │  │
│  │  │    (per lang)  │  │   agnostic)    │              │  │
│  │  └────────────────┘  └────────────────┘              │  │
│  └──────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  Diagnostics & Code Actions (Config-Driven)          │  │
│  │  - Generic issue detection                           │  │
│  │  - Language-specific rules (if configured)           │  │
│  │  - Fix suggestions from configuration                │  │
│  │  - Code transformations from configuration           │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## Code Reusability and Shared Dependencies

**Design Decision**: Leverage existing ricecoder crates for common functionality instead of duplicating code.

**Rationale**: Reduces code duplication, improves maintainability, and ensures consistency across ricecoder components.

### Shared Crate Integration

The LSP integration uses the following shared crates:

- **ricecoder-storage**: Configuration loading, language configuration management, and resource discovery
  - Use `StorageManager` trait for configuration access
  - Use `PathResolver` for cross-platform path resolution
  - Store language configurations in storage hierarchy (runtime → project → user → built-in)

- **ricecoder-files**: File operations and path handling
  - Use for reading source files and configuration files
  - Leverage cross-platform path utilities

- **ricecoder-errors**: Common error types and error handling
  - Use `LspError` type from shared error crate
  - Implement `From` conversions for error propagation

- **ricecoder-config**: Configuration schema and validation
  - Use for language configuration schema validation
  - Leverage configuration hierarchy and hot-reload support

### Configuration Hierarchy

Language configurations are loaded in priority order:

1. **Runtime**: Configuration passed via CLI or API
2. **Project**: `.ricecoder/lsp/languages/` in project root
3. **User**: `~/.ricecoder/lsp/languages/` in user home
4. **Built-in**: Configurations bundled with ricecoder-storage
5. **Fallback**: Generic analysis for unconfigured languages

This hierarchy is managed by `ricecoder-storage` crate, avoiding duplication of configuration loading logic.

## Components and Interfaces

### LSP Server Component

**Responsibility**: Handle LSP protocol communication and request routing

**Interface**:
```rust
pub trait LspServer {
    async fn initialize(&mut self, params: InitializeParams) -> Result<InitializeResult>;
    async fn shutdown(&mut self) -> Result<()>;
    async fn did_open(&mut self, params: DidOpenTextDocumentParams) -> Result<()>;
    async fn did_change(&mut self, params: DidChangeTextDocumentParams) -> Result<()>;
    async fn did_close(&mut self, params: DidCloseTextDocumentParams) -> Result<()>;
    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>>;
    async fn code_action(&self, params: CodeActionParams) -> Result<Option<Vec<CodeAction>>>;
    async fn diagnostics(&self, uri: &str) -> Result<Vec<Diagnostic>>;
}
```

### Semantic Analyzer Component

**Responsibility**: Analyze code and extract semantic information (language-agnostic with pluggable providers)

**Interface**:
```rust
pub trait SemanticAnalyzer {
    fn analyze(&self, code: &str, language: &str) -> Result<SemanticInfo>;
    fn get_symbols(&self, code: &str, language: &str) -> Result<Vec<Symbol>>;
    fn get_hover_info(&self, code: &str, position: Position) -> Result<Option<HoverInfo>>;
    fn get_diagnostics(&self, code: &str, language: &str) -> Result<Vec<Diagnostic>>;
}

// Pluggable semantic analyzer for language-specific behavior
pub trait SemanticAnalyzerProvider: Send + Sync {
    fn language(&self) -> &str;
    fn analyze(&self, code: &str) -> Result<SemanticInfo>;
    fn get_symbols(&self, code: &str) -> Result<Vec<Symbol>>;
}
```

### Diagnostics Engine Component

**Responsibility**: Generate diagnostics and code actions (configuration-driven)

**Interface**:
```rust
pub trait DiagnosticsEngine {
    fn generate_diagnostics(&self, ast: &Ast, language: &str) -> Vec<Diagnostic>;
    fn suggest_code_actions(&self, diagnostic: &Diagnostic) -> Vec<CodeAction>;
    fn apply_code_action(&self, code: &str, action: &CodeAction) -> Result<String>;
}

// Pluggable diagnostics provider for language-specific rules
pub trait DiagnosticsProvider: Send + Sync {
    fn language(&self) -> &str;
    fn generate_diagnostics(&self, ast: &Ast) -> Vec<Diagnostic>;
    fn suggest_code_actions(&self, diagnostic: &Diagnostic) -> Vec<CodeAction>;
}
```

## Data Models

### Core Types

```rust
pub struct SemanticInfo {
    pub symbols: Vec<Symbol>,
    pub imports: Vec<Import>,
    pub definitions: Vec<Definition>,
    pub references: Vec<Reference>,
}

pub struct LanguageConfig {
    pub language: String,
    pub file_extensions: Vec<String>,
    pub parser_plugin: Option<String>,  // Reference to parser plugin
    pub diagnostic_rules: Vec<DiagnosticRule>,
    pub code_actions: Vec<CodeActionTemplate>,
}

pub struct DiagnosticRule {
    pub name: String,
    pub pattern: String,  // Pattern to match
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub fix_template: Option<String>,
}

pub struct CodeActionTemplate {
    pub name: String,
    pub title: String,
    pub kind: CodeActionKind,
    pub transformation: String,  // How to transform code
}

pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub range: Range,
    pub definition: Option<Definition>,
    pub references: Vec<Reference>,
}

pub enum SymbolKind {
    Function,
    Type,
    Variable,
    Constant,
    Module,
    Class,
    Interface,
    Enum,
    Trait,
}

pub struct Diagnostic {
    pub range: Range,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub code: Option<String>,
    pub source: String,
    pub related_information: Option<Vec<DiagnosticRelatedInformation>>,
}

pub struct CodeAction {
    pub title: String,
    pub kind: CodeActionKind,
    pub edit: WorkspaceEdit,
    pub diagnostics: Option<Vec<Diagnostic>>,
}

pub struct HoverInfo {
    pub contents: MarkupContent,
    pub range: Option<Range>,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: LSP Protocol Compliance

*For any* valid LSP request message, the system SHALL respond with a valid LSP response message that conforms to the LSP specification.

**Validates: Requirements LSP-1.1, LSP-1.2**

**Rationale**: LSP communication must follow the protocol specification to ensure compatibility with all LSP clients.

### Property 2: Semantic Analysis Consistency

*For any* code file, analyzing it multiple times SHALL produce identical semantic information (symbols, imports, definitions).

**Validates: Requirements LSP-2.1, LSP-2.2**

**Rationale**: Semantic analysis must be deterministic to ensure consistent results across multiple analyses.

### Property 3: Diagnostic Accuracy

*For any* code with known issues, the diagnostics engine SHALL identify all issues and provide accurate messages.

**Validates: Requirements LSP-3.1, LSP-3.2**

**Rationale**: Diagnostics must be accurate to be useful for developers.

### Property 4: Code Action Applicability

*For any* code action suggested for a diagnostic, applying the action SHALL resolve the diagnostic without introducing new issues.

**Validates: Requirements LSP-3.1, LSP-3.2**

**Rationale**: Code actions must be correct and not introduce new problems.

### Property 5: Hover Information Accuracy

*For any* symbol in code, hover information SHALL provide accurate type information and definition location.

**Validates: Requirements LSP-4.1, LSP-4.2**

**Rationale**: Hover information must be accurate to be helpful for developers.

### Property 6: Configuration-Driven Multi-Language Support

*For any* language with a configured parser and diagnostic rules, the system SHALL provide language-specific analysis and diagnostics.

**Validates: Requirements LSP-5.1, LSP-5.2, LSP-6.1**

**Rationale**: Language-specific behavior is driven by configuration, not hardcoded.

### Property 7: Generic Fallback for Unconfigured Languages

*For any* language without a configured parser, the system SHALL provide generic text-based analysis and diagnostics.

**Validates: Requirements LSP-5.3, LSP-5.4**

**Rationale**: System must gracefully degrade for unconfigured languages.

### Property 8: Code Reusability and Shared Crate Integration

*For any* LSP feature requiring configuration loading, file operations, or error handling, the system SHALL use shared crates (`ricecoder-storage`, `ricecoder-files`, `ricecoder-errors`) instead of duplicating code.

**Validates: Requirements LSP-0.1, LSP-0.2, LSP-0.3, LSP-0.4, LSP-0.5, LSP-0.6**

**Rationale**: Reduces code duplication, improves maintainability, and ensures consistency across ricecoder components.

## Error Handling

- **Invalid LSP Messages**: Return LSP error response with descriptive message
- **Malformed Code**: Generate diagnostics instead of crashing
- **Unsupported Language**: Gracefully degrade to basic analysis
- **Analysis Timeout**: Return partial results or cached results
- **Memory Pressure**: Implement caching and cleanup strategies

## Testing Strategy

### Unit Tests

- LSP protocol message handling
- AST parsing for each language
- Symbol extraction and indexing
- Diagnostic generation
- Code action application
- Hover information retrieval

### Integration Tests

- End-to-end LSP server communication
- Multi-document analysis
- Document change handling
- Performance under load

### Property-Based Tests

- **Property 1**: LSP protocol compliance (100+ iterations)
- **Property 2**: Semantic analysis consistency (100+ iterations)
- **Property 3**: Diagnostic accuracy (100+ iterations)
- **Property 4**: Code action applicability (100+ iterations)
- **Property 5**: Hover information accuracy (100+ iterations)
- **Property 6**: Multi-language support (100+ iterations)
- **Property 8**: Code reusability and shared crate integration (100+ iterations)

### Performance Tests

- Analyze files of various sizes
- Measure response times for LSP requests
- Profile memory usage
- Test with rapid document changes

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-lsp/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-lsp/tasks.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
