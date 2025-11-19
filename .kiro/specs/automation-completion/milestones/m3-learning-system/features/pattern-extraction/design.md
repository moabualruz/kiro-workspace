# M3-1: Pattern Extraction — Design Document

## Overview

This design document outlines the technical architecture for the Pattern Extraction feature (M3-1). The feature automatically analyzes generated code to extract patterns across four dimensions: naming conventions, architectural structures, domain modeling approaches, and code style practices. Extracted patterns are stored with metadata (frequency, confidence, source) to enable trend analysis and improvement proposals.

**Traceability**: Implements REQ-M3-1 from milestone requirements

**Feature Requirements**: See `requirements.md`

## Architecture

### Pattern Extraction Component Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Pattern Extraction (M3-1)                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Code Input (Generated Files)                             │   │
│  │ ├─ Boilerplate code                                      │   │
│  │ ├─ Template code                                         │   │
│  │ └─ Generated standards                                   │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Code Parser & Analyzer                                   │   │
│  │ ├─ Language-specific parsing                             │   │
│  │ ├─ AST generation                                        │   │
│  │ ├─ Syntax validation                                     │   │
│  │ └─ Code structure analysis                               │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│        ┌──────────────┼──────────────┬──────────────┐            │
│        │              │              │              │            │
│        ▼              ▼              ▼              ▼            │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐        │
│  │ Naming   │  │Architect │  │ Domain   │  │  Style   │        │
│  │ Pattern  │  │ Pattern  │  │ Pattern  │  │ Pattern  │        │
│  │Extractor │  │Extractor │  │Extractor │  │Extractor │        │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘  └────┬─────┘        │
│       │             │             │             │               │
│       └─────────────┼─────────────┼─────────────┘               │
│                     │             │                             │
│                     ▼             ▼                             │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Metadata Calculator                                      │   │
│  │ ├─ Frequency calculation                                 │   │
│  │ ├─ Confidence scoring                                    │   │
│  │ ├─ Source tracking                                       │   │
│  │ └─ Timestamp recording                                   │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Pattern Storage                                          │   │
│  │ ├─ Pattern database                                      │   │
│  │ ├─ Metadata persistence                                  │   │
│  │ ├─ Query interface                                       │   │
│  │ └─ Trend analysis                                        │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

### Execution Flow

```
Pattern Extraction Workflow:

1. Code Generation Complete (M2)
   └─ Generated code files available

2. Pattern Extraction Triggered
   ├─ Identify generated files
   ├─ Validate file format and language
   └─ Prepare for analysis

3. Code Parsing
   ├─ Parse code using language-specific parser
   ├─ Generate Abstract Syntax Tree (AST)
   ├─ Validate syntax
   └─ Extract code structure

4. Pattern Extraction (4 Parallel Streams)
   ├─ Naming Pattern Extraction
   │  ├─ Identify all identifiers
   │  ├─ Classify by type (class, function, variable, file)
   │  ├─ Detect naming convention (PascalCase, camelCase, etc.)
   │  └─ Extract naming patterns
   │
   ├─ Architectural Pattern Extraction
   │  ├─ Identify code structure
   │  ├─ Detect architectural patterns (repository, DI, layered, etc.)
   │  ├─ Map file and module involvement
   │  └─ Extract architectural patterns
   │
   ├─ Domain Pattern Extraction
   │  ├─ Identify entity definitions
   │  ├─ Detect domain patterns (relationships, value objects, aggregates)
   │  ├─ Map entity relationships and cardinality
   │  └─ Extract domain patterns
   │
   └─ Code Style Pattern Extraction
      ├─ Analyze formatting conventions
      ├─ Detect style patterns (indentation, spacing, comments, etc.)
      ├─ Identify language-specific conventions
      └─ Extract style patterns

5. Metadata Calculation
   ├─ Calculate frequency (count of occurrences)
   ├─ Calculate confidence (0-1 score based on consistency)
   ├─ Record source file and location
   └─ Timestamp extraction

6. Pattern Storage
   ├─ Persist patterns to database
   ├─ Store all metadata
   ├─ Update frequency counts for existing patterns
   └─ Recalculate confidence scores

7. Completion
   └─ Patterns available for analysis and proposal generation
```

## Components and Interfaces

### CodeParser

**Responsibility**: Parse generated code and extract structure

**Interface**:

```rust
pub trait CodeParser {
    fn parse(&self, code: &str, language: &str) -> Result<CodeStructure>;
    fn validate_syntax(&self, code: &str, language: &str) -> Result<()>;
    fn extract_ast(&self, code: &str, language: &str) -> Result<AstNode>;
}
```

**Implementation Notes**:

- Support multiple languages (TypeScript, Python, Rust, Go, Kotlin, Java, PHP, Dart)
- Use language-specific parsers (tree-sitter, syn, etc.)
- Validate syntax before extraction
- Handle parsing errors gracefully

### NamingPatternExtractor

**Responsibility**: Extract naming conventions from identifiers

**Interface**:

```rust
pub trait NamingPatternExtractor {
    fn extract(&self, ast: &AstNode) -> Result<Vec<NamingPattern>>;
    fn classify_identifier(&self, name: &str, context: &str) -> IdentifierType;
    fn detect_convention(&self, names: &[String]) -> NamingConvention;
}
```

**Implementation Notes**:

- Identify all identifiers in code
- Classify by type (class, function, variable, file)
- Detect naming convention (PascalCase, camelCase, snake_case, kebab-case)
- Extract patterns with context

### ArchitecturalPatternExtractor

**Responsibility**: Extract architectural patterns from code structure

**Interface**:

```rust
pub trait ArchitecturalPatternExtractor {
    fn extract(&self, ast: &AstNode, file_structure: &FileStructure) -> Result<Vec<ArchitecturalPattern>>;
    fn detect_pattern(&self, structure: &CodeStructure) -> Option<ArchitecturalPatternType>;
    fn map_modules(&self, pattern: &ArchitecturalPattern) -> Vec<ModuleReference>;
}
```

**Implementation Notes**:

- Analyze code organization and structure
- Detect patterns (repository, dependency injection, layered, service locator, etc.)
- Map involved files and modules
- Extract pattern context and usage

### DomainPatternExtractor

**Responsibility**: Extract domain modeling patterns from entity definitions

**Interface**:

```rust
pub trait DomainPatternExtractor {
    fn extract(&self, ast: &AstNode) -> Result<Vec<DomainPattern>>;
    fn identify_entities(&self, ast: &AstNode) -> Vec<EntityDefinition>;
    fn detect_relationships(&self, entities: &[EntityDefinition]) -> Vec<EntityRelationship>;
}
```

**Implementation Notes**:

- Identify entity definitions
- Detect domain patterns (relationships, value objects, aggregates, inheritance)
- Map entity relationships and cardinality
- Extract domain context

### CodeStylePatternExtractor

**Responsibility**: Extract code style and formatting conventions

**Interface**:

```rust
pub trait CodeStylePatternExtractor {
    fn extract(&self, code: &str, language: &str) -> Result<Vec<StylePattern>>;
    fn analyze_formatting(&self, code: &str) -> FormattingMetrics;
    fn detect_conventions(&self, metrics: &FormattingMetrics) -> Vec<StyleConvention>;
}
```

**Implementation Notes**:

- Analyze indentation, spacing, line length
- Detect comment style and organization
- Identify import organization patterns
- Extract language-specific conventions

### MetadataCalculator

**Responsibility**: Calculate frequency and confidence scores

**Interface**:

```rust
pub trait MetadataCalculator {
    fn calculate_frequency(&self, pattern: &ExtractedPattern, history: &[ExtractedPattern]) -> usize;
    fn calculate_confidence(&self, pattern: &ExtractedPattern, history: &[ExtractedPattern]) -> f64;
    fn calculate_consistency(&self, patterns: &[ExtractedPattern]) -> f64;
}
```

**Implementation Notes**:

- Frequency: Count of pattern occurrences
- Confidence: Based on frequency and consistency (0-1 scale)
- Consistency: Measure of how reliably pattern appears
- Minimum 5 observations for confidence calculation

### PatternStorage

**Responsibility**: Persist and query extracted patterns

**Interface**:

```rust
pub trait PatternStorage {
    fn store(&self, pattern: &ExtractedPattern) -> Result<String>;
    fn query_by_type(&self, pattern_type: &PatternType) -> Result<Vec<ExtractedPattern>>;
    fn query_by_confidence(&self, min_confidence: f64) -> Result<Vec<ExtractedPattern>>;
    fn query_by_date_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<ExtractedPattern>>;
    fn get_pattern_history(&self, pattern_id: &str) -> Result<Vec<ExtractedPattern>>;
}
```

**Implementation Notes**:

- Persistent storage (database or file-based)
- Support efficient querying
- Maintain pattern history
- Enable trend analysis

## Data Models

### ExtractedPattern

```rust
pub struct ExtractedPattern {
    pub id: String,                          // Unique pattern ID
    pub pattern_type: PatternType,           // Naming, Architectural, Domain, Style
    pub description: String,                 // Human-readable description
    pub source_file: String,                 // File where pattern was found
    pub source_location: CodeLocation,       // Line/column in source
    pub frequency: usize,                    // Number of occurrences
    pub confidence: f64,                     // 0-1 confidence score
    pub metadata: serde_json::Value,         // Pattern-specific metadata
    pub extracted_at: DateTime<Utc>,         // Extraction timestamp
    pub language: String,                    // Programming language
}

pub enum PatternType {
    Naming,                                  // Naming convention pattern
    Architectural,                           // Architectural structure pattern
    Domain,                                  // Domain modeling pattern
    CodeStyle,                               // Code style/formatting pattern
}

pub struct CodeLocation {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}
```

### NamingPattern

```rust
pub struct NamingPattern {
    pub identifier_name: String,
    pub identifier_type: IdentifierType,     // Class, Function, Variable, File
    pub naming_convention: NamingConvention, // PascalCase, camelCase, snake_case, kebab-case
    pub context: String,                     // Context where identifier appears
}

pub enum IdentifierType {
    Class,
    Function,
    Variable,
    File,
}

pub enum NamingConvention {
    PascalCase,
    camelCase,
    snake_case,
    kebab_case,
    UPPER_CASE,
}
```

### ArchitecturalPattern

```rust
pub struct ArchitecturalPattern {
    pub pattern_name: String,
    pub pattern_type: ArchitecturalPatternType,
    pub involved_files: Vec<String>,
    pub involved_modules: Vec<String>,
    pub description: String,
}

pub enum ArchitecturalPatternType {
    Repository,
    DependencyInjection,
    LayeredArchitecture,
    ServiceLocator,
    FactoryPattern,
    SingletonPattern,
    DecoratorPattern,
}
```

### DomainPattern

```rust
pub struct DomainPattern {
    pub pattern_name: String,
    pub pattern_type: DomainPatternType,
    pub entity_references: Vec<String>,
    pub relationships: Vec<EntityRelationship>,
    pub description: String,
}

pub enum DomainPatternType {
    EntityRelationship,
    ValueObject,
    AggregateRoot,
    InheritanceHierarchy,
}

pub struct EntityRelationship {
    pub from_entity: String,
    pub to_entity: String,
    pub relationship_type: RelationshipType,
    pub cardinality: Cardinality,
}

pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToMany,
}

pub enum Cardinality {
    ZeroOrOne,
    One,
    ZeroOrMany,
    OneOrMany,
}
```

### StylePattern

```rust
pub struct StylePattern {
    pub pattern_name: String,
    pub pattern_type: StylePatternType,
    pub language: String,
    pub style_guide_reference: Option<String>,
    pub description: String,
}

pub enum StylePatternType {
    IndentationStyle,
    SpacingConvention,
    CommentStyle,
    LineLength,
    ImportOrganization,
}
```

## Error Handling

### Error Categories

1. **Parsing Errors**
   - Invalid code syntax
   - Unsupported language
   - Malformed AST

2. **Extraction Errors**
   - Pattern extraction failure
   - Metadata calculation failure
   - Insufficient data for analysis

3. **Storage Errors**
   - Database connection failure
   - Write failure
   - Query failure

4. **Validation Errors**
   - Invalid pattern data
   - Missing required fields
   - Invalid confidence score

### Error Recovery

- **Parsing Errors**: Log error, skip file, continue with next
- **Extraction Errors**: Log error, skip pattern, continue with next
- **Storage Errors**: Retry with exponential backoff, alert on persistent failure
- **Validation Errors**: Log error, skip invalid pattern, continue

## Testing Strategy

### Unit Testing

**CodeParser Tests**:

- Test parsing for each supported language
- Test syntax validation
- Test AST generation
- Test error handling for invalid code

**NamingPatternExtractor Tests**:

- Test identifier classification
- Test naming convention detection
- Test pattern extraction accuracy
- Test edge cases (empty code, single identifier)

**ArchitecturalPatternExtractor Tests**:

- Test pattern detection for each architectural pattern type
- Test module mapping
- Test pattern context extraction
- Test edge cases

**DomainPatternExtractor Tests**:

- Test entity identification
- Test relationship detection
- Test cardinality calculation
- Test edge cases

**CodeStylePatternExtractor Tests**:

- Test formatting analysis
- Test convention detection
- Test language-specific patterns
- Test edge cases

**MetadataCalculator Tests**:

- Test frequency calculation
- Test confidence scoring
- Test consistency measurement
- Test edge cases (single occurrence, all identical)

**PatternStorage Tests**:

- Test pattern persistence
- Test query operations
- Test history tracking
- Test concurrent access

### Property-Based Testing

**Property 1: Naming Pattern Extraction Completeness**
*For any* generated code file with identifiers, the system SHALL extract naming patterns for all identifier types (class, function, variable, file) with at least 80% accuracy.
**Validates: Requirements F3-1-1.1, F3-1-1.2**

**Property 2: Architectural Pattern Extraction Completeness**
*For any* generated code file with architectural structure, the system SHALL extract architectural patterns with correct pattern type and file/module references.
**Validates: Requirements F3-1-2.1, F3-1-2.2**

**Property 3: Domain Pattern Extraction Completeness**
*For any* generated code file with entity definitions, the system SHALL extract domain patterns with correct pattern type, entity references, and relationship information.
**Validates: Requirements F3-1-3.1, F3-1-3.2**

**Property 4: Code Style Pattern Extraction Completeness**
*For any* generated code file, the system SHALL extract code style patterns with correct pattern type, language tag, and style guide reference.
**Validates: Requirements F3-1-4.1, F3-1-4.2**

**Property 5: Metadata Accuracy**
*For any* extracted pattern, the metadata SHALL include frequency count (≥ 1), confidence score (0-1), and source file reference.
**Validates: Requirements F3-1-5.1**

**Property 6: Pattern Persistence**
*For any* extracted pattern stored in the database, querying the database SHALL return the same pattern with identical metadata.
**Validates: Requirements F3-1-5.2**

**Property 7: Confidence Calculation Consistency**
*For any* pattern observed N times across multiple code generations, the confidence score SHALL increase monotonically with N and approach 1.0 as N increases.
**Validates: Requirements F3-1-5.3**

### Integration Testing

- Test end-to-end extraction from code generation to storage
- Test extraction of multiple pattern types from single file
- Test concurrent extractions
- Test pattern database queries
- Test trend analysis over multiple extractions

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Naming Pattern Extraction Completeness

*For any* generated code file with identifiers, the system SHALL extract naming patterns for all identifier types (class, function, variable, file) with at least 80% accuracy.

**Validates: Requirements F3-1-1.1, F3-1-1.2**

**Rationale**: Ensures comprehensive naming pattern coverage across all identifier categories, enabling targeted improvements to naming conventions.

### Property 2: Architectural Pattern Extraction Completeness

*For any* generated code file with architectural structure, the system SHALL extract architectural patterns with correct pattern type and complete file/module references.

**Validates: Requirements F3-1-2.1, F3-1-2.2**

**Rationale**: Ensures architectural patterns are identified with full context, enabling targeted improvements to code organization.

### Property 3: Domain Pattern Extraction Completeness

*For any* generated code file with entity definitions, the system SHALL extract domain patterns with correct pattern type, entity references, and relationship information including cardinality.

**Validates: Requirements F3-1-3.1, F3-1-3.2**

**Rationale**: Ensures domain patterns are identified with complete relationship information, enabling improvements to entity modeling.

### Property 4: Code Style Pattern Extraction Completeness

*For any* generated code file, the system SHALL extract code style patterns with correct pattern type, language tag, and applicable style guide reference.

**Validates: Requirements F3-1-4.1, F3-1-4.2**

**Rationale**: Ensures style patterns are identified with language context, enabling language-appropriate style improvements.

### Property 5: Metadata Accuracy

*For any* extracted pattern, the metadata SHALL include frequency count (≥ 1), confidence score (0-1), and source file reference.

**Validates: Requirements F3-1-5.1**

**Rationale**: Ensures complete metadata for pattern analysis and trend tracking.

### Property 6: Pattern Persistence Round-Trip

*For any* extracted pattern stored in the pattern database, querying the database by pattern ID SHALL return the same pattern with identical metadata (frequency, confidence, source).

**Validates: Requirements F3-1-5.2**

**Rationale**: Ensures patterns persist correctly across sessions, enabling historical analysis.

### Property 7: Confidence Calculation Consistency

*For any* pattern observed N times across multiple code generations, the confidence score SHALL increase monotonically with N and approach 1.0 as N increases, with confidence ≥ 0.8 after at least 5 consistent observations.

**Validates: Requirements F3-1-5.3**

**Rationale**: Ensures confidence scores reliably reflect pattern consistency, enabling reliable proposal generation.

## Security Considerations

### Data Integrity

- Patterns are immutable after creation
- Source file references are validated
- Metadata is validated before storage
- Extraction is deterministic and reproducible

### Access Control

- Pattern extraction is automatic (no user control)
- Pattern storage is read-only for non-administrators
- Query results are filtered by user permissions
- Audit trail tracks all pattern access

### Compliance

- Complete pattern history maintained
- Source references enable traceability
- Extraction is deterministic (reproducible)
- Metadata enables compliance verification

## Performance Considerations

### Extraction Performance

- Incremental extraction (only new/modified files)
- Parallel processing of multiple files
- Caching of parsing results
- Asynchronous extraction (non-blocking)
- Target: < 100ms per file

### Storage Performance

- Efficient pattern database queries
- Indexed queries by pattern type, confidence, date
- Batch storage operations
- Cached query results
- Target: < 50ms per query

### Scalability

- Support high-volume code generation
- Handle large pattern databases (millions of patterns)
- Efficient memory usage
- Concurrent extraction and storage

## Deployment Considerations

### Backward Compatibility

- Patterns are additive (no breaking changes)
- New pattern types don't affect existing patterns
- Storage schema supports versioning
- Graceful handling of unknown pattern types

### Monitoring

- Track extraction rate (patterns/second)
- Monitor extraction latency
- Track storage performance
- Alert on extraction failures
- Monitor database size and growth

### Scalability

- Support high-volume code generation
- Handle large pattern databases
- Efficient concurrent extraction
- Distributed storage support

---

**Last Updated**: November 19, 2025
**Status**: Design Document Complete
