# Feature Design — bm25-index-engine

## Overview

This feature implements the BM25 lexical retrieval engine using Tantivy for high-performance inverted indexing and search. It provides the lexical component of hybrid search with configurable parameters and memory-mapped storage for optimal query performance.

## Architecture

The BM25 engine follows a producer-consumer pattern:

```
Chunk Producer → Index Builder → Memory-Mapped Index → Query Processor → Scored Results
```

### Key Components
- **IndexBuilder**: Constructs Tantivy indexes from chunk streams
- **IndexReader**: Memory-mapped index access for queries
- **QueryProcessor**: Tokenization and BM25 scoring
- **ConfigManager**: Runtime parameter configuration

## Components

### IndexBuilder
```rust
pub struct TantivyIndexBuilder {
    schema: Schema,
    index: Index,
    writer: IndexWriter,
    config: BM25Config,
}

impl IndexBuilder for TantivyIndexBuilder {
    async fn add_chunk(&mut self, chunk: &Chunk) -> Result<(), IndexError> {
        let doc = self.build_document(chunk)?;
        self.writer.add_document(doc)?;
        Ok(())
    }

    async fn finalize(&mut self) -> Result<IndexVersion, IndexError> {
        self.writer.commit()?;
        let version = self.create_version_metadata()?;
        Ok(version)
    }
}
```

### IndexReader
```rust
pub struct TantivyIndexReader {
    reader: IndexReader,
    searcher: LeasedItem<Searcher>,
}

impl LexicalIndex for TantivyIndexReader {
    async fn search_lexical(
        &self,
        terms: &[String],
        filters: &SearchFilters,
        limit: usize,
    ) -> Result<Vec<ScoredChunk>, IndexError> {
        let query = self.build_query(terms, filters)?;
        let top_docs = self.searcher.search(&query, &TopDocs::with_limit(limit))?;

        let results = top_docs.into_iter()
            .map(|(score, doc_id)| self.doc_to_chunk(score, doc_id))
            .collect();

        Ok(results)
    }
}
```

### QueryProcessor
- Language-aware tokenization using Tantivy analyzers
- Support for multi-term queries with AND/OR logic
- Configurable BM25 parameters (k1, b)
- Query expansion and normalization

## Interfaces

### Core Interface
```rust
#[async_trait]
pub trait LexicalIndex: Send + Sync {
    async fn search_lexical(
        &self,
        terms: &[String],
        filters: &SearchFilters,
        limit: usize,
    ) -> Result<Vec<ScoredChunk>, IndexError>;
}

#[async_trait]
pub trait IndexBuilder: Send + Sync {
    async fn add_chunk(&mut self, chunk: &Chunk) -> Result<(), IndexError>;
    async fn finalize(&mut self) -> Result<IndexVersion, IndexError>;
}
```

### Configuration Interface
```rust
#[derive(Serialize, Deserialize)]
pub struct BM25Config {
    pub k1: f32,              // Term frequency saturation (default: 1.2)
    pub b: f32,               // Length normalization (default: 0.75)
    pub max_query_terms: usize, // Maximum terms per query (default: 10)
    pub enable_stemming: bool,   // Stemming support (default: false)
}
```

## Data Models

### Tantivy Schema
```rust
let mut schema_builder = Schema::builder();

let text_field = schema_builder.add_text_field("content", TEXT | STORED);
let chunk_id_field = schema_builder.add_u64_field("chunk_id", STORED | INDEXED);
let language_field = schema_builder.add_text_field("language", STRING | STORED);

schema_builder.build();
```

### Search Filters
```rust
#[derive(Serialize, Deserialize)]
pub struct SearchFilters {
    pub language: Option<String>,
    pub repository_id: Option<u32>,
    pub file_path_pattern: Option<String>,
}
```

## Error Handling

### Error Types
```rust
#[derive(Error, Debug)]
pub enum IndexError {
    #[error("Index corruption detected")]
    Corruption,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Tantivy error: {0}")]
    Tantivy(#[from] tantivy::TantivyError),
    #[error("Query parsing failed: {0}")]
    QueryParse(String),
}
```

### Recovery Strategies
- Index corruption: Automatic rebuild from source
- I/O errors: Retry with exponential backoff
- Query errors: Fallback to simplified query

## Performance Optimizations

### Memory Mapping
- All index files memory-mapped for zero-copy access
- OS-level caching for frequently accessed postings
- Lazy loading of index segments

### Query Optimization
- Query result caching for repeated searches
- Parallel scoring for multi-term queries
- Early termination for top-k retrieval

### Index Optimization
- Document deduplication during indexing
- Term dictionary compression
- Posting list compression with variable byte encoding

## Testing Strategy

### Unit Tests
- BM25 scoring accuracy against reference implementations
- Index construction and serialization
- Query parsing and tokenization
- Error handling edge cases

### Integration Tests
- End-to-end indexing pipeline
- Query performance benchmarks
- Index sharding and merging
- Memory usage validation

### Performance Benchmarks
- Query latency: <2ms median for 10M documents
- Index build time: <5 minutes for 1M documents
- Memory usage: <2GB for 10M document index

## Deployment Considerations

### Index Management
- Atomic index updates with version metadata
- Background index optimization
- Index compaction for space efficiency

### Monitoring
- Query throughput and latency metrics
- Index size and growth tracking
- Error rate monitoring

### Configuration
- Runtime parameter adjustment
- Index rebuild triggers
- Resource limit configuration
