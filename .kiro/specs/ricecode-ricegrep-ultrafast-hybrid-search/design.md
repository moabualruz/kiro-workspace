# Ultrafast Hybrid Search — Project Design

## 1. Overview

This document describes the overall system architecture for the **Ultrafast Hybrid Search** project. It addresses project-level requirements P-1.1 through P-1.15 and provides the architectural backbone for all milestones and features.

**This design implements the comprehensive specification defined in `hybrid-fallback-specification.md` - the single source of truth for the project architecture and intent.**

The system is a read-optimized, pre-indexed hybrid search engine for large codebases. It combines BM25 lexical search with dense vector semantic search using Reciprocal Rank Fusion to deliver high-quality results at millisecond-scale latencies. The implementation is primarily in Rust, with external services (such as embedding models via ONNX Runtime) accessed via stable APIs.

The system includes a complete heuristic semantic fallback mode that provides 60-70% of AI embedding performance without requiring neural models, ensuring robust operation in AI-constrained environments.

## 2. High-Level Architecture

The architecture implements a **hybrid information retrieval system** that combines best-in-class lexical ranking (BM25) with semantic vector search and optional machine-learning reranking. This architecture maximizes relevance *and* latency using two parallel IR pipelines merged through rank fusion:

### Sparse Side (BM25)
- Tantivy-based inverted index for fast lexical matching
- Weighted fields: identifiers (3.0x), comments (2.0x), code text (1.0x)
- Query processing: tokenization → BM25 scoring → ranked results

### Dense Side (ANN)
- Qdrant vector database with HNSW approximate nearest neighbor search
- Configurable embedding models (VoyageCode3, CodeSage Large V2, Jina Code)
- Query processing: text → embedding → ANN search → similarity scores

### Fusion Layer
- Reciprocal Rank Fusion (RRF) with configurable k parameter
- Weighted linear blending as fallback
- Score normalization across different retrieval methods

### Heuristic Semantic Fallback Mode
When ANN/embeddings unavailable:
- Identifier-based semantic weighting
- PMI co-occurrence query expansion
- N-gram cosine similarity reranking
- Edit distance on identifiers
- Combined scoring: Score_h(d) = γ1·BM25 + γ2·IdentifierScore + γ3·PMIWeight + γ4·sim_ngrams

### Data Storage
- **Immutable mmap binary tables**: chunk_id → offset → metadata (O(1) access)
- **No general-purpose DB**: Memory-mapped files only for read path
- **Binary layout**: chunks.map, identifiers.bin, offsets.bin, ranges.bin, path_table.bin

### Chunking Pipeline
- Tree-Sitter AST parsing for semantic boundaries
- Multi-language support: Rust, Python, JavaScript, TypeScript, Java, Go
- Identifier extraction: camelCase/snake_case splitting, stemming
- Chunk size limits: max 512 tokens for embedding compatibility

## 3. Components and Interfaces

### 3.1 API Layer

- Accepts search requests via REST and GraphQL endpoints.
- Validates queries (max 1000 chars, Unicode support).
- Returns structured JSON responses with ranked results and metadata.
- Implements circuit breakers and configurable timeouts.
- Exposes versioned endpoints with backward compatibility guarantees.

**Interface:**
```rust
pub struct SearchRequest {
    pub query: String,
    pub limit: Option<usize>,
    pub filters: Option<SearchFilters>,
    pub hybrid_weights: Option<HybridWeights>,
}

pub struct SearchResponse {
    pub results: Vec<ScoredChunk>,
    pub total_found: usize,
    pub query_time_ms: f64,
    pub hybrid_degraded: bool,
}
```

### 3.2 Query Orchestrator

- Converts NL queries to lexical tokens and dense vectors using configured embedding model.
- Executes BM25 and ANN retrieval in parallel with configurable timeouts.
- Performs Reciprocal Rank Fusion with adjustable weights.
- Handles graceful degradation when subsystems fail.
- Emits detailed timing metrics for each stage.

**Interface:**
```rust
pub async fn hybrid_search(
    query: &str,
    limit: usize,
    weights: &HybridWeights,
) -> Result<SearchResponse, SearchError>
```

### 3.3 BM25 Engine (Tantivy)

- High-performance inverted index with BM25 scoring.
- Memory-mapped for read operations, built offline.
- Supports multi-term queries with proper term weighting.
- Configurable k1 (1.2-2.0) and b (0.75) parameters.
- Sharded by repository/language for scalability.

**Interface:**
```rust
pub trait LexicalIndex {
    async fn search_lexical(
        &self,
        terms: &[String],
        filters: &SearchFilters,
        limit: usize,
    ) -> Result<Vec<ScoredChunk>, IndexError>;
}
```

### 3.4 ANN Engine (Qdrant)

- Vector database with HNSW for approximate nearest neighbor search.
- Supports hybrid queries combining sparse and dense vectors.
- Configurable embedding dimensions (256-2048).
- Implements prefetch optimization for multi-stage retrieval.
- Target: 90% recall@100 for semantic retrieval.

**Interface:**
```rust
pub trait SemanticIndex {
    async fn search_semantic(
        &self,
        query_vector: &[f32],
        filters: &SearchFilters,
        limit: usize,
    ) -> Result<Vec<ScoredChunk>, IndexError>;
}
```

### 3.5 Metadata Layer

- Immutable memory-mapped binary tables for O(1) access.
- Stores chunk_id → (file_path, language, line_range, token_count) mappings.
- Validates integrity on startup with checksums.
- Supports incremental updates without rebuild.

**Interface:**
```rust
pub trait MetadataStore {
    fn get_metadata(&self, chunk_id: u64) -> Result<&ChunkMetadata, MetadataError>;
    fn validate_integrity(&self) -> Result<(), MetadataError>;
}
```

### 3.6 Index Build Pipeline

- Non-interactive pipeline processing repositories offline.
- Uses Tree-Sitter for language-aware parsing.
- Generates embeddings via ONNX Runtime with batching.
- Atomic index publication to avoid query disruption.
- Supports incremental updates and progress reporting.

**Interface:**
```rust
pub struct IndexBuilder {
    pub config: BuildConfig,
}

impl IndexBuilder {
    pub async fn build_repository(
        &self,
        repo_path: &Path,
        progress_callback: impl Fn(BuildProgress),
    ) -> Result<IndexVersion, BuildError>;
}
```

### 3.7 Observability Layer

- Prometheus metrics for latency, throughput, index sizes.
- Structured logging with request IDs and error context.
- Automated benchmarking against standard corpora.
- Performance regression detection in CI/CD.

## 4. Data Models

### 4.1 Core Data Structures

```rust
#[derive(Serialize, Deserialize)]
pub struct Chunk {
    pub id: u64,
    pub text: String,
    pub language: String,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub identifiers: Vec<String>,
    pub tokens: Vec<String>,
    pub comments: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ChunkMetadata {
    pub chunk_id: u64,
    pub repository_id: u32,
    pub file_path: String,
    pub language: Language,
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
    pub checksum: u64,
}

#[derive(Serialize, Deserialize)]
pub struct ScoredChunk {
    pub chunk_id: u64,
    pub score: f32,
    pub rank: usize,
    pub metadata: ChunkMetadata,
}

#[derive(Serialize, Deserialize)]
pub struct HybridWeights {
    pub lexical_weight: f32,    // BM25 contribution (0.0-1.0)
    pub semantic_weight: f32,   // ANN contribution (0.0-1.0)
    pub rrf_k: usize,          // RRF parameter (default: 60)
    pub fallback_ngram_weight: f32,  // N-gram weight in fallback (0.3)
    pub fallback_pmi_weight: f32,    // PMI weight in fallback (0.35)
}
```

### 4.2 Fallback Semantic Structures

```rust
#[derive(Debug)]
pub struct PMIGraph {
    pub cooccurrences: HashMap<(String, String), u64>,
    pub marginals: HashMap<String, u64>,
    pub pmi_cache: HashMap<(String, String), f32>,
}

#[derive(Debug)]
pub struct NGramVector {
    pub trigrams: HashMap<String, f32>,
    pub quadgrams: HashMap<String, f32>,
    pub normalized: bool,
}

#[derive(Debug)]
pub struct FallbackScores {
    pub bm25_score: f32,
    pub identifier_score: f32,
    pub pmi_weight: f32,
    pub ngram_similarity: f32,
    pub final_score: f32,
}
```

### 4.2 Index Versioning

```rust
#[derive(Serialize, Deserialize)]
pub struct IndexVersion {
    pub version_id: u64,
    pub created_at_unix: u64,
    pub bm25_path: PathBuf,
    pub ann_path: PathBuf,
    pub metadata_path: PathBuf,
    pub corpus_size_chunks: u64,
    pub embedding_model: String,
    pub checksum: String,
}
```

## 5. Error Handling and Resilience

- **Validation Errors**: 4xx responses with structured error codes.
- **System Errors**: 5xx responses with severity logging.
- **Graceful Degradation**: Fallback to BM25-only when ANN fails.
- **Circuit Breakers**: Automatic failure isolation for external services.
- **Timeouts**: Configurable timeouts for all operations (default: 5s for queries).

## 6. Testing Strategy

- **Unit Tests**: Component isolation for tokenization, scoring, metadata access.
- **Integration Tests**: End-to-end BM25-only, ANN-only, and hybrid flows.
- **Performance Tests**: Latency benchmarking against 10M+ chunk corpora.
- **Regression Tests**: Curated test cases with expected ranking results.
- **Load Tests**: Sustained QPS testing with 95th percentile latency validation.

## 7. Technology Choices and Rationale

### 7.1 Core Technologies & Research-Backed Decisions

1. **Rust**: Memory safety, performance, async ecosystem for high-throughput search.
2. **Tantivy**: High-performance IR library with BM25 - chosen over Lucene for native Rust performance and memory efficiency.
3. **Qdrant**: Rust-native vector database with HNSW and hybrid sparse+dense support - enables unified ANN + metadata storage.
4. **Tree-Sitter**: Multi-language parsing for semantic chunking - provides accurate AST-based boundaries vs regex approaches.
5. **ONNX Runtime**: Cross-platform embedding model inference - allows local execution without external API dependencies.

### 7.2 Hybrid Architecture Research-Backed Decisions

**Hybrid IR Literature Support**:
- Elastic research confirms hybrid reduces false positives and improves ranking on NL queries
- Qdrant hybrid guides show meaningful benefit from merging sparse + dense retrieval
- Academic studies show lexical + dense retrieval outperforms single mode systems

**Fusion Method Selection**:
- **Primary**: Reciprocal Rank Fusion (RRF) with configurable k parameter using RRF(d) = Σ(1/(60 + rank(q,d,i)))
- **Secondary**: Weighted linear blending using Score(d) = α * BM25(q,d) + β * ANN(q,d) where α ≥ β and α + β = 1.8
- **Rationale**: RRF is robust and requires no parameter tuning; weighted blending allows domain-specific optimization

### 7.3 Heuristic Fallback Design Decisions

**Multi-Technique Approach for AI-Independent Semantics**:
1. **Identifier Semantics**: Leverages programming language naming conventions (camelCase, snake_case splitting)
2. **PMI Co-occurrence**: Unsupervised semantic relationship extraction using PMI(x,y) = log2(P(x,y) / (P(x) * P(y)))
3. **N-gram Similarity**: Character-level trigram/quadgram cosine similarity for lexical pattern matching
4. **Edit Distance**: Jaro-Winkler/Levenshtein for handling naming variations

**Performance Expectations**:
- 60-70% of embedding performance in fallback mode
- Sub-50ms query latency maintained
- Automatic switching when ANN/embeddings unavailable

### 7.4 Memory-Mapped Metadata Design

**No General-Purpose DB Decision**:
- Query path must avoid SQL/key-value lookups for nanosecond access
- Memory-mapped files provide O(1) chunk_id → offset → metadata lookup
- Immutable design ensures consistency and allows incremental updates
- Binary format with deduplication minimizes memory footprint

**File Layout Structure**:
```
/data
  chunks.map      # chunk_id → offset mappings (O(1) lookup)
  identifiers.bin # deduplicated identifier tokens
  offsets.bin     # text blob offsets for mmap access
  ranges.bin      # start/end line numbers
  path_table.bin  # deduplicated file paths
```

### 7.5 Embedding Model Selection

**Code-Optimized Models with Local Execution**:
- **VoyageCode3**: Latest release, 32K context, multiple dimensions, trained on 300+ languages
- **CodeSage Large V2**: 1.3B parameters, flexible Matryoshka dimensions, trained on Stack V2
- **Jina Code Embeddings V2**: Fast inference, optimized for code search, Apache 2.0 license

**Local Execution via ONNX**: All models run locally via ONNX Runtime for AI-independent deployment.

### 7.6 Performance Optimizations

1. **Memory-Mapped Indexes**: Zero-copy reads for maximum throughput
2. **Parallel Query Execution**: BM25 + ANN run concurrently with configurable timeouts
3. **Sharding Strategy**: By repository/language for horizontal scalability
4. **Embedding Caching**: Avoid recomputation during index builds with LRU cache
5. **Batch Processing**: Efficient embedding generation (8-32 batch sizes) and Qdrant bulk insertion

## 8. Deployment and Operations

### 8.1 Reference Hardware
- CPU: 16+ cores (AMD EPYC or Intel Xeon).
- RAM: 64-256 GB for memory mapping.
- Storage: NVMe SSDs for index files.
- Network: 10Gbps for API traffic.

### 8.2 Scaling Strategy
- Horizontal scaling via index sharding.
- Read replicas for high availability.
- Separate build workers to avoid query impact.
- CDN integration for global distribution.

## 9. Security Considerations

- Input validation at API boundaries.
- Rate limiting to prevent abuse.
- Secure embedding model access.
- Audit logging for compliance.
- No persistent user data storage.
