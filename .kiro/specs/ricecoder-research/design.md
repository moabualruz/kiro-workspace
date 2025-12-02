# Ricecoder Research System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Research System analyzes project context, understands architectural intent, and provides context-aware assistance. Implements research-first development methodology by building a semantic index of the codebase, enabling codebase-wide search, and automatically providing relevant context to AI providers. Supports multi-language projects with language-specific dependency parsing and standards detection.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                      Research Manager                             │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Project     │  │  Codebase    │  │   Architectural      │   │
│  │  Analyzer    │  │  Scanner     │  │   Intent Tracker     │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Pattern     │  │  Standards   │  │   Semantic Index     │   │
│  │  Detector    │  │  Detector    │  │   & Search Engine    │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Context     │  │  Dependency  │  │   Cache Manager      │   │
│  │  Builder     │  │  Analyzer    │  │   (Multi-language)   │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

## Components

### ResearchManager

Central coordinator for research operations. Orchestrates all analysis components and manages the research lifecycle.

- Coordinates analysis workflow
- Manages cache lifecycle
- Provides public API for research queries
- Handles error propagation

### ProjectAnalyzer

Analyzes project structure and metadata to understand project type and organization.

- Detects project type (library, application, service, monorepo)
- Identifies languages and frameworks
- Analyzes directory structure
- Locates entry points and configuration files

### CodebaseScanner

Scans source files to extract symbols, references, and build a code graph.

- Walks directory tree respecting gitignore
- Extracts symbols (functions, classes, types, constants)
- Tracks symbol references and cross-file dependencies
- Builds semantic relationships between code elements

### ArchitecturalIntentTracker

Tracks and understands architectural decisions and patterns.

- Analyzes code structure to infer architectural style
- Parses ADR (Architecture Decision Record) files
- Tracks architectural principles and constraints
- Monitors architectural evolution

### PatternDetector

Detects coding patterns and architectural patterns in the codebase.

- Identifies design patterns (factory, observer, etc.)
- Detects architectural patterns (layered, microservices, etc.)
- Identifies coding idioms and conventions
- Calculates confidence scores for detected patterns

### StandardsDetector

Extracts naming conventions and coding standards from the codebase.

- Analyzes naming patterns (camelCase, snake_case, PascalCase)
- Detects indentation and formatting conventions
- Identifies import/module organization patterns
- Extracts documentation style conventions

### SemanticIndex & SearchEngine

Builds and maintains a searchable index of code symbols and relationships.

- Indexes all symbols with metadata (type, location, references)
- Supports full-text search across code
- Enables codebase-wide symbol search
- Tracks cross-file relationships and dependencies
- Provides fast lookup and filtering capabilities

### ContextBuilder

Builds context for AI providers by selecting and prioritizing relevant files.

- Selects relevant files based on query or task
- Prioritizes files by relevance score
- Manages token budget for context window
- Summarizes large files to fit constraints
- Automatically provides context to AI providers

### DependencyAnalyzer

Analyzes project dependencies with comprehensive multi-language support.

**Supported Languages**:
- Rust: Cargo.toml
- Node.js: package.json
- Python: pyproject.toml, requirements.txt
- Go: go.mod
- Java: pom.xml (Maven), build.gradle (Gradle)
- Kotlin: build.gradle.kts, pom.xml
- .NET: .csproj, packages.config
- PHP: composer.json
- Ruby: Gemfile
- Swift: Package.swift
- Dart/Flutter: pubspec.yaml

**Capabilities**:
- Parses language-specific manifest files
- Extracts dependencies with versions and constraints
- Handles workspace/monorepo dependencies
- Detects version conflicts and suggests updates
- Tracks transitive dependencies

### CacheManager

Manages caching of analysis results with invalidation strategy.

- Caches analysis results with TTL
- Invalidates cache when files change
- Provides cache statistics and reporting
- Supports cache warming and preloading

## Data Models

```rust
pub struct ProjectContext {
    pub project_type: ProjectType,
    pub languages: Vec<Language>,
    pub frameworks: Vec<Framework>,
    pub structure: ProjectStructure,
    pub patterns: Vec<DetectedPattern>,
    pub dependencies: Vec<Dependency>,
    pub architectural_intent: ArchitecturalIntent,
}

pub enum ProjectType {
    Library,
    Application,
    Service,
    Monorepo,
    Unknown,
}

pub struct ProjectStructure {
    pub root: PathBuf,
    pub source_dirs: Vec<PathBuf>,
    pub test_dirs: Vec<PathBuf>,
    pub config_files: Vec<PathBuf>,
    pub entry_points: Vec<PathBuf>,
}

pub struct DetectedPattern {
    pub name: String,
    pub category: PatternCategory,
    pub confidence: f32,
    pub locations: Vec<PathBuf>,
    pub description: String,
}

pub enum PatternCategory {
    Architectural,
    Design,
    Coding,
    Testing,
    Configuration,
}

pub struct ArchitecturalIntent {
    pub style: ArchitecturalStyle,
    pub principles: Vec<String>,
    pub constraints: Vec<String>,
    pub decisions: Vec<ArchitecturalDecision>,
}

pub enum ArchitecturalStyle {
    Layered,
    Microservices,
    EventDriven,
    Monolithic,
    Serverless,
    Unknown,
}

pub struct ArchitecturalDecision {
    pub id: String,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: Vec<String>,
    pub date: DateTime<Utc>,
}

pub struct CodeContext {
    pub files: Vec<FileContext>,
    pub symbols: Vec<Symbol>,
    pub references: Vec<Reference>,
    pub total_tokens: usize,
}

pub struct FileContext {
    pub path: PathBuf,
    pub relevance: f32,
    pub summary: Option<String>,
    pub content: Option<String>,
}

pub struct Symbol {
    pub id: String,
    pub name: String,
    pub kind: SymbolKind,
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
    pub references: Vec<SymbolReference>,
}

pub enum SymbolKind {
    Function,
    Class,
    Type,
    Constant,
    Variable,
    Module,
    Trait,
    Enum,
}

pub struct SymbolReference {
    pub symbol_id: String,
    pub file: PathBuf,
    pub line: usize,
    pub kind: ReferenceKind,
}

pub enum ReferenceKind {
    Definition,
    Usage,
    Import,
    Export,
}

pub struct StandardsProfile {
    pub naming_conventions: NamingConventions,
    pub formatting_style: FormattingStyle,
    pub import_organization: ImportOrganization,
    pub documentation_style: DocumentationStyle,
}

pub struct NamingConventions {
    pub function_case: CaseStyle,
    pub variable_case: CaseStyle,
    pub class_case: CaseStyle,
    pub constant_case: CaseStyle,
}

pub enum CaseStyle {
    CamelCase,
    SnakeCase,
    PascalCase,
    KebabCase,
    UpperCase,
    Mixed,
}

pub struct FormattingStyle {
    pub indent_size: usize,
    pub indent_type: IndentType,
    pub line_length: usize,
}

pub enum IndentType {
    Spaces,
    Tabs,
}

pub struct ImportOrganization {
    pub order: Vec<ImportGroup>,
    pub sort_within_group: bool,
}

pub enum ImportGroup {
    Standard,
    External,
    Internal,
    Relative,
}

pub struct DocumentationStyle {
    pub format: DocFormat,
    pub required_for_public: bool,
}

pub enum DocFormat {
    JavaDoc,
    RustDoc,
    JSDoc,
    PythonDoc,
}
```

## Research Process

The research process follows a multi-stage pipeline that builds up understanding of the project incrementally:

```rust
impl ResearchManager {
    pub async fn analyze_project(&self, root: &Path) -> Result<ProjectContext, ResearchError> {
        // Check cache first
        if let Some(cached) = self.cache_manager.get(root)? {
            return Ok(cached);
        }
        
        // 1. Detect project type
        let project_type = self.project_analyzer.detect_type(root)?;
        
        // 2. Scan codebase and build semantic index
        let scan_result = self.codebase_scanner.scan(root)?;
        self.semantic_index.build(&scan_result)?;
        
        // 3. Detect patterns
        let patterns = self.pattern_detector.detect(&scan_result)?;
        
        // 4. Detect standards and conventions
        let standards = self.standards_detector.detect(&scan_result)?;
        
        // 5. Analyze dependencies (multi-language)
        let dependencies = self.dependency_analyzer.analyze(root)?;
        
        // 6. Track architectural intent
        let intent = self.intent_tracker.analyze(&scan_result, &patterns)?;
        
        // 7. Build context
        let context = ProjectContext {
            project_type,
            languages: scan_result.languages,
            frameworks: scan_result.frameworks,
            structure: scan_result.structure,
            patterns,
            dependencies,
            architectural_intent: intent,
            standards,
            semantic_index: self.semantic_index.clone(),
        };
        
        // Cache results
        self.cache_manager.set(root, &context)?;
        
        Ok(context)
    }
    
    pub async fn search_codebase(&self, query: &str) -> Result<Vec<SearchResult>, ResearchError> {
        // Search semantic index for symbols, references, and patterns
        self.semantic_index.search(query)
    }
    
    pub async fn get_context_for_query(&self, query: &str) -> Result<CodeContext, ResearchError> {
        // Automatically select and prioritize relevant files for AI context
        let relevant_files = self.context_builder.select_relevant_files(query)?;
        self.context_builder.build_context(relevant_files)
    }
}
```

### Key Design Decisions

1. **Semantic Index First**: Building a semantic index enables fast codebase-wide search and automatic context selection. This is central to the "Windsurf-like" deep understanding.

2. **Comprehensive Multi-Language Support**: The DependencyAnalyzer supports 11+ languages including Rust, Node.js, Python, Go, Java, Kotlin, .NET, PHP, Ruby, Swift, and Dart/Flutter. Language detection drives which parsers are used. This enables ricecoder to work effectively in polyglot environments.

3. **Standards Detection**: Extracting naming conventions and formatting styles enables generated code to match project conventions automatically.

4. **Automatic Context**: The ContextBuilder automatically selects relevant files based on queries, reducing manual context management for AI providers.

5. **Cache Invalidation**: File-level change tracking enables efficient cache invalidation without full re-analysis.

6. **Cross-File Relationships**: Tracking symbol references and dependencies enables understanding of code organization and architecture.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Project Type Detection Consistency

*For any* project, analyzing the same project multiple times SHALL produce the same project type.
**Validates: Requirements 1.1, 1.2**

### Property 2: Pattern Detection Stability

*For any* codebase, pattern detection SHALL produce consistent results for unchanged code.
**Validates: Requirements 1.3, 1.4**

### Property 3: Context Relevance Ordering

*For any* query, context files SHALL be ordered by relevance with most relevant first.
**Validates: Requirements 1.10, 2.1**

### Property 4: Semantic Index Completeness

*For any* codebase, all symbols defined in source files SHALL be indexed and searchable.
**Validates: Requirements 1.7, 1.8**

### Property 5: Cross-File Relationship Tracking

*For any* symbol reference, the semantic index SHALL track all files that reference that symbol.
**Validates: Requirements 1.9**

### Property 6: Standards Detection Consistency

*For any* codebase, standards detection SHALL identify consistent naming conventions across the project.
**Validates: Requirements 1.5**

### Property 7: Multi-Language Dependency Parsing

*For any* supported project type (Rust, Node.js, Python, Go, Java, Kotlin, .NET, PHP, Ruby, Swift, Dart/Flutter), dependency parsing SHALL extract all declared dependencies with version information and constraints.
**Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12**

### Property 8: Cache Invalidation Correctness

*For any* cached analysis, when source files change, the cache SHALL be invalidated and re-analysis SHALL produce updated results.
**Validates: Requirements 4.1, 4.2, 4.3**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ResearchError {
    #[error("Project not found: {0}")]
    ProjectNotFound(PathBuf),
    
    #[error("Scan failed: {0}")]
    ScanFailed(String),
    
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),
    
    #[error("Dependency parsing failed for {language}: {0}")]
    DependencyParsingFailed { language: String, source: String },
    
    #[error("Semantic index error: {0}")]
    IndexError(String),
    
    #[error("Search failed: {0}")]
    SearchFailed(String),
    
    #[error("Cache error: {0}")]
    CacheError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

All errors are explicit and include context. Errors from dependency parsing include the language that failed, enabling targeted error handling.

## Testing Strategy

### Unit Tests

- Project type detection with various project structures
- Pattern detection accuracy and confidence scoring
- Standards detection for different naming conventions
- Dependency parsing for each supported language (Rust, Node, Python, Go)
- Semantic index operations (insert, search, update)
- Cache invalidation logic
- Context builder relevance scoring

### Property-Based Tests

- **Property 1**: Project type detection consistency - same project always produces same type
- **Property 2**: Pattern detection stability - unchanged code produces same patterns
- **Property 3**: Context relevance ordering - files ordered by relevance score
- **Property 4**: Semantic index completeness - all symbols are indexed
- **Property 5**: Cross-file relationship tracking - all references are tracked
- **Property 6**: Standards detection consistency - consistent conventions identified
- **Property 7**: Multi-language dependency parsing - all dependencies extracted with versions
- **Property 8**: Cache invalidation correctness - cache invalidates on file changes

### Integration Tests

- Full project analysis workflow (type detection → scanning → indexing → analysis)
- Real codebase scanning with gitignore support
- Semantic search across real projects
- Context selection for various query types
- Multi-language project analysis
- Cache warming and invalidation

---

## Dependencies

- `walkdir` - Directory traversal
- `tree-sitter` - Code parsing and symbol extraction
- `ignore` - Gitignore support
- `rayon` - Parallel processing
- `serde` - Serialization for caching
- `regex` - Pattern matching for standards detection
- `toml` - Cargo.toml parsing
- `serde_json` - package.json parsing
- `python-parser` - pyproject.toml/requirements.txt parsing
- `go-parser` - go.mod parsing
