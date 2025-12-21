# Feature Design — code-chunking-and-ingestion

## Overview

This feature implements language-aware code parsing, chunking, and ingestion pipeline using Tree-Sitter for semantic code understanding. It processes repositories into meaningful chunks that preserve code structure and semantics for optimal indexing and retrieval.

## Architecture

The chunking pipeline follows a streaming architecture:

```
Repository Source → Language Detector → Parser → Chunker → Metadata Extractor → Chunk Stream
```

### Key Components
- **RepositoryScanner**: Filesystem traversal and filtering
- **LanguageDetector**: File type and language identification
- **TreeSitterParser**: Syntax-aware parsing with language grammars
- **SemanticChunker**: Code structure-aware chunking
- **MetadataExtractor**: Chunk metadata and statistics collection

## Components

### RepositoryScanner
```rust
pub struct RepositoryScanner {
    root_path: PathBuf,
    include_patterns: Vec<glob::Pattern>,
    exclude_patterns: Vec<glob::Pattern>,
    max_file_size: u64,
}

impl RepositoryScanner {
    pub async fn scan_repository(&self) -> Result<Vec<FileEntry>, ScanError> {
        // Recursive directory traversal with filtering
        // Returns stream of processable files
    }
}
```

### LanguageDetector
```rust
pub enum Language {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Java,
    Go,
    // ... other supported languages
}

pub struct LanguageDetector;

impl LanguageDetector {
    pub fn detect_language(&self, file_path: &Path, content: &[u8]) -> Result<Language, DetectError> {
        // Extension-based detection with content validation
    }
}
```

### TreeSitterParser
```rust
pub struct TreeSitterParser {
    parsers: HashMap<Language, tree_sitter::Parser>,
}

impl TreeSitterParser {
    pub fn parse_file(&self, content: &str, language: Language) -> Result<SyntaxTree, ParseError> {
        // Parse source code into syntax tree
        // Extract semantic units (functions, classes, etc.)
    }

    pub fn extract_semantic_units(&self, tree: &SyntaxTree) -> Vec<SemanticUnit> {
        // Traverse AST to find meaningful code units
    }
}
```

### SemanticChunker
```rust
pub struct SemanticChunker {
    max_chunk_size: usize,      // Token limit (default: 512)
    overlap_size: usize,        // Overlap between chunks (default: 50)
    preserve_boundaries: bool,  // Respect semantic boundaries
}

impl SemanticChunker {
    pub fn chunk_units(&self, units: Vec<SemanticUnit>) -> Vec<Chunk> {
        // Group semantic units into chunks
        // Handle size limits and boundary preservation
    }

    pub fn fallback_chunk(&self, content: &str) -> Vec<Chunk> {
        // Line-based chunking when parsing fails
    }
}
```

### MetadataExtractor
```rust
#[derive(Debug, Clone)]
pub struct ChunkMetadata {
    pub chunk_id: u64,
    pub repository_id: u32,
    pub file_path: String,
    pub language: Language,
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
    pub checksum: u64,
    pub semantic_type: SemanticType, // Function, Class, Method, etc.
}

pub struct MetadataExtractor;

impl MetadataExtractor {
    pub fn extract_metadata(&self, chunk: &Chunk, file_info: &FileInfo) -> ChunkMetadata {
        // Calculate token count, checksum, semantic type
    }
}
```

## Interfaces

### Core Interface
```rust
#[async_trait]
pub trait ChunkProducer: Send + Sync {
    async fn produce_chunks(
        &self,
        source: &RepositorySource
    ) -> Result<Pin<Box<dyn Stream<Item = Result<Chunk, ChunkError>> + Send>>, ChunkError>;
}

#[async_trait]
pub trait ChunkConsumer: Send + Sync {
    async fn consume_chunk(&mut self, chunk: Chunk) -> Result<(), ConsumeError>;
}
```

### Configuration Interface
```rust
#[derive(Serialize, Deserialize)]
pub struct ChunkingConfig {
    pub supported_languages: Vec<Language>,
    pub max_chunk_tokens: usize,
    pub chunk_overlap_tokens: usize,
    pub max_file_size_mb: u64,
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
}
```

## Data Models

### Core Data Structures
```rust
#[derive(Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub modified: SystemTime,
}

#[derive(Debug)]
pub struct SemanticUnit {
    pub content: String,
    pub unit_type: SemanticType,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Debug)]
pub enum SemanticType {
    Function,
    Method,
    Class,
    Struct,
    Module,
    Interface,
    // ... other semantic types
}

#[derive(Debug)]
pub struct Chunk {
    pub id: u64,
    pub content: String,
    pub metadata: ChunkMetadata,
    pub embedding: Option<Vec<f32>>, // Populated by vector feature
}
```

## Error Handling

### Error Types
```rust
#[derive(Error, Debug)]
pub enum ChunkError {
    #[error("File I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Tree-sitter parsing failed: {0}")]
    Parse(String),
    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),
    #[error("File too large: {0} bytes")]
    FileTooLarge(u64),
    #[error("Invalid file encoding")]
    Encoding,
}
```

### Recovery Strategies
- Unsupported languages: Skip with warning
- Parse failures: Fallback to line-based chunking
- Large files: Skip or truncate with warning
- I/O errors: Retry with exponential backoff

## Performance Optimizations

### Streaming Processing
- Process files as streams to handle large repositories
- Parallel parsing for multiple files
- Memory-efficient chunk buffering

### Caching
- Parser instance reuse for same language files
- Grammar compilation caching
- File metadata caching

### Resource Management
- Configurable concurrency limits
- Memory usage monitoring
- Graceful degradation under load

## Testing Strategy

### Unit Tests
- Language detection accuracy
- Tree-sitter parsing validation
- Chunking algorithm correctness
- Metadata extraction accuracy

### Integration Tests
- End-to-end repository processing
- Multi-language repository handling
- Error recovery scenarios
- Performance benchmarks

### Quality Validation
- Semantic boundary preservation (85% target)
- Chunk size distribution analysis
- Language coverage verification

## Deployment Considerations

### Dependencies
- Tree-sitter with language grammars
- Glob pattern matching
- Async streaming libraries
- Memory mapping for large files

### Configuration
- Language grammar updates
- Chunking parameter tuning
- File filtering rules
- Performance limits

### Monitoring
- Processing throughput metrics
- Error rate tracking
- Chunk quality statistics
- Memory usage monitoring
