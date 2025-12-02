# Ricecoder Research System - Tasks

**Status**: TASKS PHASE

**Date**: December 2, 2025

**Phase**: Alpha

**Last Updated**: December 3, 2025

**Implementation Location**: `projects/ricecoder/crates/ricecoder-research/`

**Implementation Status**: In Progress - Core infrastructure complete, components in progress

---

## Implementation Plan

- [ ] 1. Set up ricecoder-research crate and core data models

  - [ ] Create new crate in workspace
  - [ ] Define all research data models and types
  - [ ] Set up error handling with explicit ResearchError types
  - _Requirements: 1.1, 1.2, 1.3, 1.5, 1.7, 1.8, 1.9_

  - [ ] 1.1 Create ricecoder-research crate structure

    - [ ] Add crate to Cargo.toml workspace members
    - [ ] Create Cargo.toml with dependencies (walkdir, tree-sitter, serde, etc.)
    - [ ] Create lib.rs with module organization
    - _Requirements: 1.1_

  - [ ] 1.2 Create core data models (models.rs)

    - [ ] ProjectContext, ProjectType, ProjectStructure structs
    - [ ] DetectedPattern, PatternCategory enums
    - [ ] ArchitecturalIntent, ArchitecturalStyle, ArchitecturalDecision structs
    - [ ] CodeContext, FileContext structs
    - _Requirements: 1.1, 1.2_

  - [ ] 1.3 Create symbol and reference models (models.rs)

    - [ ] Symbol, SymbolKind, SymbolReference, ReferenceKind structs
    - [ ] SearchResult struct for semantic search
    - _Requirements: 1.7, 1.8, 1.9_

  - [ ] 1.4 Create standards detection models (models.rs)

    - [ ] StandardsProfile, NamingConventions, FormattingStyle structs
    - [ ] CaseStyle, IndentType, ImportOrganization, DocumentationStyle enums
    - _Requirements: 1.5_

  - [ ] 1.5 Create error types (error.rs)

    - [ ] ResearchError enum with all error variants
    - [ ] Implement Display and Error traits
    - _Requirements: 1.1_

  - [ ] 1.6 Create ResearchManager struct (manager.rs)

    - [ ] Central coordinator for analysis lifecycle
    - [ ] Public API for analyze_project, search_codebase, get_context_for_query
    - [ ] Coordinate all sub-components
    - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 1.7 Write unit tests for data models

    - [ ] Test model construction and validation
    - [ ] Test serialization/deserialization for caching
    - _Requirements: 1.1_

  - [ ] 1.8 Write property test for data model serialization round-trip

    - [ ] **Property: Serialization Round-Trip**
    - [ ] **Validates: Requirements 1.1**

- [ ] 2. Implement ProjectAnalyzer for project type detection

  - [ ] Detect project type and structure
  - _Requirements: 1.1, 1.2_

  - [ ] 2.1 Create ProjectAnalyzer struct (project_analyzer.rs)

    - [ ] Implement detect_type method for multi-language detection
    - [ ] Implement analyze_structure method
    - [ ] Implement identify_frameworks method
    - _Requirements: 1.1, 1.2_

  - [ ] 2.2 Implement multi-language project type detection

    - [ ] Check for Cargo.toml (Rust)
    - [ ] Check for package.json (Node.js)
    - [ ] Check for pyproject.toml/requirements.txt (Python)
    - [ ] Check for go.mod (Go)
    - [ ] Return ProjectType enum
    - _Requirements: 1.1, 1.2_

  - [ ] 2.3 Implement structure analysis

    - [ ] Find source directories (src/, lib/, app/, etc.)
    - [ ] Find test directories (tests/, test/, **tests**/, etc.)
    - [ ] Find config files (Cargo.toml, package.json, etc.)
    - [ ] Locate entry points (main.rs, index.js, etc.)
    - _Requirements: 1.1, 1.2_

  - [ ] 2.4 Write property test for project type detection consistency

    - [ ] **Property 1: Project Type Detection Consistency**
    - [ ] **Validates: Requirements 1.1, 1.2**

  - [ ] 2.5 Write unit tests for ProjectAnalyzer

    - [ ] Test detection of each project type
    - [ ] Test structure analysis
    - [ ] Test framework identification
    - _Requirements: 1.1, 1.2_

- [ ] 3. Implement CodebaseScanner and SemanticIndex

  - [ ] Scan source files and build semantic index
  - _Requirements: 1.7, 1.8, 1.9_

  - [ ] 3.1 Create CodebaseScanner struct (codebase_scanner.rs)

    - [ ] Walk directory tree using walkdir
    - [ ] Respect .gitignore files using ignore crate
    - [ ] Filter files by language
    - [ ] Extract file metadata
    - _Requirements: 1.7_

  - [ ] 3.2 Implement symbol extraction (symbol_extractor.rs)

    - Extract functions, classes, types, constants using tree-sitter
    - Extract module/namespace information
    - Extract trait/interface definitions
    - Capture symbol location (file, line, column)
    - _Requirements: 1.7, 1.8_

  - [ ] 3.3 Implement reference tracking (reference_tracker.rs)

    - Track symbol references across files
    - Build cross-file dependency graph
    - Identify import/export relationships
    - _Requirements: 1.9_

  - [ ] 3.4 Create SemanticIndex struct (semantic_index.rs)

    - Index all symbols with metadata
    - Support fast symbol lookup by name
    - Support reverse lookup (find all references to a symbol)
    - Support filtering by symbol kind
    - _Requirements: 1.7, 1.8_

  - [ ] 3.5 Create SearchEngine struct (search_engine.rs)

    - Full-text search across code
    - Symbol name search
    - Pattern-based search
    - Return ranked results
    - _Requirements: 1.8_

  - [ ] 3.6 Write property test for semantic index completeness

    - **Property 4: Semantic Index Completeness**
    - **Validates: Requirements 1.7, 1.8**

  - [ ] 3.7 Write property test for cross-file relationship tracking

    - **Property 5: Cross-File Relationship Tracking**
    - **Validates: Requirements 1.9**

  - [ ] 3.8 Write unit tests for CodebaseScanner

    - Test directory traversal with gitignore
    - Test symbol extraction accuracy
    - Test reference tracking
    - _Requirements: 1.7, 1.8, 1.9_

- [ ] 4. Implement PatternDetector

  - Detect coding and architectural patterns
  - _Requirements: 1.3, 1.4_

  - [ ] 4.1 Create PatternDetector struct (pattern_detector.rs)

    - Define pattern rules for common patterns
    - Match patterns in code using AST analysis
    - Calculate confidence scores
    - Return DetectedPattern with locations
    - _Requirements: 1.3, 1.4_

  - [ ] 4.2 Implement architectural pattern detection (architectural_patterns.rs)

    - Detect layered architecture (domain, application, infrastructure, interfaces)
    - Detect microservices patterns (service boundaries, communication)
    - Detect event-driven patterns (event handlers, pub/sub)
    - Detect monolithic patterns
    - _Requirements: 1.4_

  - [ ] 4.3 Implement coding pattern detection (coding_patterns.rs)

    - Detect design patterns (factory, observer, strategy, etc.)
    - Detect language idioms
    - Detect anti-patterns
    - _Requirements: 1.3_

  - [ ] 4.4 Write property test for pattern detection stability

    - **Property 2: Pattern Detection Stability**
    - **Validates: Requirements 1.3, 1.4**

  - [ ] 4.5 Write unit tests for PatternDetector

    - Test pattern matching accuracy
    - Test confidence scoring
    - Test architectural pattern detection
    - _Requirements: 1.3, 1.4_

- [ ] 5. Implement StandardsDetector

  - Extract naming conventions and coding standards
  - _Requirements: 1.5_

  - [ ] 5.1 Create StandardsDetector struct (standards_detector.rs)

    - Analyze naming patterns across codebase
    - Detect indentation and formatting conventions
    - Identify import/module organization patterns
    - Extract documentation style conventions
    - _Requirements: 1.5_

  - [ ] 5.2 Implement naming convention analysis (naming_analyzer.rs)

    - Analyze function naming (camelCase, snake_case, etc.)
    - Analyze variable naming patterns
    - Analyze class/type naming patterns
    - Analyze constant naming patterns
    - Return NamingConventions struct
    - _Requirements: 1.5_

  - [ ] 5.3 Implement formatting style detection (formatting_analyzer.rs)

    - Detect indentation size and type (spaces vs tabs)
    - Detect line length preferences
    - Detect bracket placement conventions
    - _Requirements: 1.5_

  - [ ] 5.4 Implement import organization detection (import_analyzer.rs)

    - Detect import grouping patterns (standard, external, internal)
    - Detect sort order within groups
    - _Requirements: 1.5_

  - [ ] 5.5 Write property test for standards detection consistency

    - **Property 6: Standards Detection Consistency**
    - **Validates: Requirements 1.5**

  - [ ] 5.6 Write unit tests for StandardsDetector

    - Test naming convention detection
    - Test formatting style detection
    - Test import organization detection
    - _Requirements: 1.5_

- [ ] 6. Implement ArchitecturalIntentTracker

  - Track and understand architectural decisions
  - _Requirements: 1.4_

  - [ ] 6.1 Create ArchitecturalIntentTracker struct (architectural_intent.rs)

    - Analyze code structure to infer architectural style
    - Parse ADR (Architecture Decision Record) files
    - Track architectural principles and constraints
    - _Requirements: 1.4_

  - [ ] 6.2 Implement architectural style inference (style_inference.rs)

    - Analyze module structure and dependencies
    - Infer architectural style (layered, microservices, event-driven, etc.)
    - Return ArchitecturalStyle enum
    - _Requirements: 1.4_

  - [ ] 6.3 Implement ADR parsing (adr_parser.rs)

    - Parse ADR files (markdown format)
    - Extract decision ID, title, context, decision, consequences
    - Track decision dates
    - _Requirements: 1.4_

  - [ ] 6.4 Write unit tests for ArchitecturalIntentTracker

    - Test architectural style inference
    - Test ADR parsing
    - _Requirements: 1.4_

- [ ] 7. Implement ContextBuilder

  - Build context for AI providers
  - _Requirements: 1.10, 2.1, 2.2, 2.3, 2.4, 2.5_

  - [ ] 7.1 Create ContextBuilder struct (context_builder.rs)

    - Select relevant files based on query or task
    - Prioritize files by relevance score
    - Manage token budget for context window
    - Summarize large files to fit constraints
    - _Requirements: 1.10, 2.1_

  - [ ] 7.2 Implement relevance scoring (relevance_scorer.rs)

    - Score files by semantic similarity to query
    - Consider file recency and frequency of changes
    - Consider symbol references and dependencies
    - Return ranked list of files
    - _Requirements: 1.10, 2.1_

  - [ ] 7.3 Implement context optimization (context_optimizer.rs)

    - Summarize large files to fit token budget
    - Include key sections (imports, type definitions, key functions)
    - Preserve code structure and relationships
    - _Requirements: 2.1, 2.2_

  - [ ] 7.4 Implement automatic context provision (context_provider.rs)

    - Provide context to AI providers automatically
    - Support context for code generation tasks
    - Support context for code review tasks
    - _Requirements: 1.10, 2.5_

  - [ ] 7.5 Write property test for context relevance ordering

    - **Property 3: Context Relevance Ordering**
    - **Validates: Requirements 1.10, 2.1**

  - [ ] 7.6 Write unit tests for ContextBuilder

    - Test relevance scoring
    - Test context optimization
    - Test token budget management
    - _Requirements: 1.10, 2.1, 2.2, 2.3_

- [ ] 8. Implement DependencyAnalyzer with comprehensive multi-language support

  - Analyze project dependencies across 11+ languages
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12_

  - [ ] 8.1 Create DependencyAnalyzer struct (dependency_analyzer.rs)

    - Detect project language(s)
    - Route to appropriate parser(s)
    - Build dependency tree
    - Extract version information and constraints
    - _Requirements: 3.1-3.12_

  - [ ] 8.2 Implement Rust dependency parsing (rust_parser.rs)

    - Parse Cargo.toml using toml crate
    - Extract dependencies with versions
    - Handle workspace dependencies
    - _Requirements: 3.1_

  - [ ] 8.3 Implement Node.js dependency parsing (nodejs_parser.rs)

    - Parse package.json using serde_json
    - Extract dependencies and devDependencies
    - Extract version information and constraints
    - _Requirements: 3.2_

  - [ ] 8.4 Implement Python dependency parsing (python_parser.rs)

    - Parse pyproject.toml using toml crate
    - Parse requirements.txt files
    - Extract dependencies with version constraints
    - _Requirements: 3.3_

  - [ ] 8.5 Implement Go dependency parsing (go_parser.rs)

    - Parse go.mod files
    - Extract module dependencies
    - Extract version information
    - _Requirements: 3.4_

  - [ ] 8.6 Implement Java dependency parsing (java_parser.rs)

    - Parse pom.xml (Maven) using xml crate
    - Parse build.gradle (Gradle) using regex patterns
    - Extract dependencies with versions
    - Handle parent POMs and dependency management
    - _Requirements: 3.5_

  - [ ] 8.7 Implement Kotlin dependency parsing (kotlin_parser.rs)

    - Parse build.gradle.kts using regex patterns
    - Parse pom.xml for Maven-based Kotlin projects
    - Extract dependencies with versions
    - _Requirements: 3.6_

  - [ ] 8.8 Implement .NET dependency parsing (dotnet_parser.rs)

    - Parse .csproj files using xml crate
    - Parse packages.config files
    - Extract NuGet package dependencies with versions
    - _Requirements: 3.7_

  - [ ] 8.9 Implement PHP dependency parsing (php_parser.rs)

    - Parse composer.json using serde_json
    - Extract dependencies and dev-dependencies
    - Extract version constraints
    - _Requirements: 3.8_

  - [ ] 8.10 Implement Ruby dependency parsing (ruby_parser.rs)

    - Parse Gemfile using regex patterns
    - Extract gem dependencies with versions
    - Handle Gemfile.lock for locked versions
    - _Requirements: 3.9_

  - [ ] 8.11 Implement Swift dependency parsing (swift_parser.rs)

    - Parse Package.swift using regex patterns
    - Extract package dependencies with versions
    - Handle version ranges and branches
    - _Requirements: 3.10_

  - [ ] 8.12 Implement Dart/Flutter dependency parsing (dart_parser.rs)

    - Parse pubspec.yaml using yaml crate
    - Extract dependencies and dev_dependencies
    - Extract version constraints
    - _Requirements: 3.11_

  - [ ] 8.13 Implement version analysis (version_analyzer.rs)

    - Detect version conflicts across dependencies
    - Suggest updates
    - Track version constraints and ranges
    - _Requirements: 3.12_

  - [ ] 8.14 Write property test for multi-language dependency parsing

    - **Property 7: Multi-Language Dependency Parsing**
    - **Validates: Requirements 3.1-3.12**

  - [ ] 8.15 Write unit tests for DependencyAnalyzer

    - Test Rust dependency parsing
    - Test Node.js dependency parsing
    - Test Python dependency parsing
    - Test Go dependency parsing
    - Test Java dependency parsing
    - Test Kotlin dependency parsing
    - Test .NET dependency parsing
    - Test PHP dependency parsing
    - Test Ruby dependency parsing
    - Test Swift dependency parsing
    - Test Dart/Flutter dependency parsing
    - Test version analysis
    - _Requirements: 3.1-3.12_

- [ ] 9. Implement CacheManager

  - Implement caching with invalidation strategy
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [ ] 9.1 Create CacheManager struct (cache_manager.rs)

    - Cache analysis results with TTL
    - Invalidate cache when files change
    - Support cache warming and preloading
    - Provide cache statistics
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [ ] 9.2 Implement file change detection (change_detector.rs)

    - Track file modification times
    - Detect file additions and deletions
    - Invalidate affected cache entries
    - _Requirements: 4.2_

  - [ ] 9.3 Implement cache statistics (cache_stats.rs)

    - Track cache hit/miss rates
    - Report cache size and memory usage
    - Provide cache performance metrics
    - _Requirements: 4.4_

  - [ ] 9.4 Write property test for cache invalidation correctness

    - **Property 8: Cache Invalidation Correctness**
    - **Validates: Requirements 4.1, 4.2, 4.3**

  - [ ] 9.5 Write unit tests for CacheManager

    - Test cache storage and retrieval
    - Test cache invalidation
    - Test cache statistics
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

- [ ] 10. Integrate all components into ResearchManager

  - Wire all components together
  - Implement main workflows
  - _Requirements: 1.1-4.4_

  - [ ] 10.1 Integrate ProjectAnalyzer into ResearchManager

    - Add ProjectAnalyzer field to ResearchManager
    - Implement project type detection in analyze_project
    - _Requirements: 1.1, 1.2_

  - [ ] 10.2 Integrate CodebaseScanner and SemanticIndex into ResearchManager

    - Add CodebaseScanner and SemanticIndex fields
    - Implement codebase scanning in analyze_project
    - Implement search_codebase workflow
    - _Requirements: 1.7, 1.8, 1.9_

  - [ ] 10.3 Integrate PatternDetector into ResearchManager

    - Add PatternDetector field
    - Implement pattern detection in analyze_project
    - _Requirements: 1.3, 1.4_

  - [ ] 10.4 Integrate StandardsDetector into ResearchManager

    - Add StandardsDetector field
    - Implement standards detection in analyze_project
    - _Requirements: 1.5_

  - [ ] 10.5 Integrate ArchitecturalIntentTracker into ResearchManager

    - Add ArchitecturalIntentTracker field
    - Implement architectural analysis in analyze_project
    - _Requirements: 1.4_

  - [ ] 10.6 Integrate ContextBuilder into ResearchManager

    - Add ContextBuilder field
    - Implement get_context_for_query workflow
    - _Requirements: 1.10, 2.1-2.5_

  - [ ] 10.7 Integrate DependencyAnalyzer into ResearchManager

    - Add DependencyAnalyzer field
    - Implement dependency analysis in analyze_project
    - _Requirements: 3.1-3.5_

  - [ ] 10.8 Integrate CacheManager into ResearchManager

    - Add CacheManager field
    - Implement caching for all analysis results
    - _Requirements: 4.1-4.4_

  - [ ] 10.9 Implement error handling and propagation

    - Ensure all errors are explicit ResearchError types
    - Provide context in error messages
    - Handle partial failures gracefully
    - _Requirements: 1.1-4.4_

  - [ ] 10.10 Checkpoint - Ensure all tests pass

    - Ensure all tests pass, ask the user if questions arise.

- [ ] 11. Integration tests

  - Full end-to-end testing

  - [ ] 11.1 Write integration tests for full project analysis

    - Test complete analyze_project workflow
    - Test with real projects (Rust, Node, Python, Go)
    - Verify all components work together
    - _Requirements: 1.1-4.4_

  - [ ] 11.2 Write integration tests for semantic search

    - Test codebase-wide search functionality
    - Test search accuracy and ranking
    - _Requirements: 1.7, 1.8_

  - [ ] 11.3 Write integration tests for context building

    - Test context selection for various queries
    - Test context optimization
    - _Requirements: 1.10, 2.1-2.5_

  - [ ] 11.4 Write integration tests for multi-language projects

    - Test analysis of Rust projects
    - Test analysis of Node.js projects
    - Test analysis of Python projects
    - Test analysis of Go projects
    - Test analysis of Java projects
    - Test analysis of Kotlin projects
    - Test analysis of .NET projects
    - Test analysis of PHP projects
    - Test analysis of Ruby projects
    - Test analysis of Swift projects
    - Test analysis of Dart/Flutter projects
    - Test dependency detection across all supported languages
    - Test mixed-language monorepo projects
    - _Requirements: 3.1-3.12_
