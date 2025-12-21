# Feature Design — vector-index-and-embeddings

## Overview

This feature implements vector embedding generation and ANN indexing using Qdrant for semantic code search. It generates dense vector representations of code chunks and provides fast approximate nearest neighbor retrieval with configurable embedding models.

## Architecture

The vector pipeline follows a batch processing architecture:

```
Chunk Stream → Embedding Generator → Qdrant Indexer → Vector Collection → Query Processor
```

### Key Components
- **EmbeddingGenerator**: ONNX Runtime integration for model inference
- **QdrantIndexer**: Vector database client and collection management
- **ModelManager**: Embedding model loading and switching
- **BatchProcessor**: Efficient batch embedding generation

## Components

### EmbeddingGenerator
```rust
pub struct EmbeddingGenerator {
    session: onnxruntime::Session,
    tokenizer: TokenizersTokenizer,
    model_config: EmbeddingConfig,
}

impl EmbeddingGenerator {
    pub async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        // Tokenize input text
        // Run ONNX inference
        // Return normalized embedding vector
    }

    pub async fn generate_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        // Batch processing for efficiency
        // Parallel inference when possible
    }
}
```

### QdrantIndexer
```rust
pub struct QdrantIndexer {
    client: qdrant_client::QdrantClient,
    collection_name: String,
    vector_config: VectorConfig,
}

impl QdrantIndexer {
    pub async fn create_collection(&self) -> Result<(), IndexError> {
        // Create Qdrant collection with HNSW config
        // Set up vector parameters and optimizers
    }

    pub async fn index_chunk(&mut self, chunk: &Chunk, embedding: &[f32]) -> Result<(), IndexError> {
        // Insert vector with metadata payload
        // Handle batching and error recovery
    }

    pub async fn finalize(&mut self) -> Result<(), IndexError> {
        // Optimize collection after bulk insert
        // Create snapshots if configured
    }
}
```

### ModelManager
```rust
pub enum EmbeddingModel {
    VoyageCode3,
    CodeSageLargeV2,
    JinaCodeEmbeddingsV2,
}

pub struct ModelManager {
    models: HashMap<EmbeddingModel, EmbeddingGenerator>,
    active_model: EmbeddingModel,
}

impl ModelManager {
    pub async fn switch_model(&mut self, model: EmbeddingModel) -> Result<(), ModelError> {
        // Load model if not cached
        // Update active model
        // Validate compatibility
    }

    pub async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, EmbeddingError> {
        // Use active model for generation
    }
}
```

### BatchProcessor
```rust
pub struct BatchProcessor {
    generator: EmbeddingGenerator,
    batch_size: usize,
    max_concurrent: usize,
}

impl BatchProcessor {
    pub async fn process_chunks(
        &self,
        chunks: Vec<Chunk>
    ) -> Result<Vec<(Chunk, Vec<f32>)>, ProcessError> {
        // Group chunks into optimal batches
        // Process in parallel with concurrency limits
        // Return chunk-embedding pairs
    }
}
```

## Fallback Semantic Engine

Hybrid-fallback-specification sections 11–14 assign the non-embedding semantic pipeline to this feature. In addition to dense vectors, the feature maintains PMI graphs, identifier weighting artifacts, and n-gram vectors so that the query engine can execute the fallback path with <50 ms latency and 60–70 % of ANN relevance.

### PMIGraph Service
```rust
pub struct PMIGraph {
    cooccurrences: HashMap<(String, String), u64>,
    marginals: HashMap<String, u64>,
    cache: HashMap<(String, String), f32>,
}

impl PMIGraph {
    pub fn update_from_identifiers(&mut self, identifiers: &[String]) { /* count co-occurrences */ }
    pub fn expand_terms(&self, terms: &[String]) -> Vec<(String, f32)> {
        // PMI(a,b) = log2(P(a,b) / (P(a) * P(b)))
    }
}
```
- Populated during indexing via identifier streams from chunk metadata.
- Serialized alongside metadata for fast loading at query time.
- Provides PMI-based query expansion limited to positive PMI (>2.0) and max five neighbors per seed term.

### Identifier Weighting
```rust
pub struct IdentifierScorer {
    identifier_weight: f32, // default 3.0
    comment_weight: f32,    // default 2.0
    code_weight: f32,       // default 1.0
}

impl IdentifierScorer {
    pub fn score(&self, chunk: &Chunk, query_terms: &[String]) -> f32 {
        // camelCase/snake_case splitting with Unicode support
    }
}
```
- Shares tokenization rules with the chunker.
- Produces boosts that feed both BM25 field weighting and fallback scoring (γ₂ component).

### N-Gram Vectorizer
```rust
pub struct NGramVector {
    trigrams: HashMap<String, f32>,
    quadgrams: HashMap<String, f32>,
}

impl NGramVector {
    pub fn from_text(text: &str) -> Self { /* normalized trigram/quadgram vectors */ }
    pub fn cosine_similarity(&self, other: &Self) -> f32 { /* n-gram rerank */ }
}
```
- Generated per chunk and stored via metadata blobs.
- Query path builds one vector per query and reuses it when reranking the top BM25 candidates.

### Fallback Score Composer
```rust
pub struct FallbackScore {
    pub bm25_score: f32,
    pub identifier_score: f32,
    pub pmi_weight: f32,
    pub ngram_similarity: f32,
}

impl FallbackScore {
    pub fn final_score(&self, weights: FallbackWeights) -> f32 {
        weights.bm25 * self.bm25_score
            + weights.identifier * self.identifier_score
            + weights.pmi * self.pmi_weight
            + weights.ngram * self.ngram_similarity
    }
}
```
- Default weights follow the project design (γ₁=1.0, γ₂=0.5, γ₃=0.35, γ₄=0.3).
- Exposes structured telemetry that benchmarking uses to validate the 60–70 % recall target.

### Fallback Pipeline Responsibilities
1. **Index-time**: update PMI graphs, store identifier tokens, persist n-gram vectors together with existing metadata files.
2. **Query-time**: expose helper APIs to the query orchestrator to execute `Query → BM25 → PMI expand → BM25 requery → n-gram rerank → scoring`.
3. **Observability**: emit counts/latency metrics for PMI expansion (<2 ms), BM25 requery, and n-gram rerank (<20 ms) so v1.2 features can enforce SLAs.

## Interfaces

### Core Interface
```rust
#[async_trait]
pub trait SemanticIndex: Send + Sync {
    async fn search_semantic(
        &self,
        query_vector: &[f32],
        filters: &SearchFilters,
        limit: usize,
    ) -> Result<Vec<ScoredChunk>, IndexError>;
}

#[async_trait]
pub trait EmbeddingService: Send + Sync {
    async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, EmbeddingError>;
    async fn generate_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
}
```

### Configuration Interface
```rust
#[derive(Serialize, Deserialize)]
pub struct EmbeddingConfig {
    pub model: EmbeddingModel,
    pub dimensions: usize,
    pub max_tokens: usize,
    pub batch_size: usize,
    pub cache_embeddings: bool,
}

#[derive(Serialize, Deserialize)]
pub struct VectorConfig {
    pub collection_name: String,
    pub vector_size: usize,
    pub metric: VectorMetric, // Cosine, Dot, Euclidean
    pub hnsw_config: HnswConfig,
    pub quantization: Option<QuantizationConfig>,
}
```

## Data Models

### Core Data Structures
```rust
#[derive(Serialize, Deserialize)]
pub struct EmbeddingResult {
    pub chunk_id: u64,
    pub vector: Vec<f32>,
    pub model_used: EmbeddingModel,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct QdrantPayload {
    pub chunk_id: u64,
    pub repository_id: u32,
    pub language: String,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
}

#[derive(Serialize, Deserialize)]
pub struct SearchFilters {
    pub language: Option<String>,
    pub repository_id: Option<u32>,
    pub file_path_pattern: Option<String>,
}
```

### Qdrant Collection Schema
```rust
// Collection configuration for hybrid search
{
    "collection_name": "code_chunks",
    "vectors": {
        "dense": {
            "size": 1024,
            "distance": "Cosine"
        }
    },
    "sparse_vectors": {
        "sparse": {}
    },
    "hnsw_config": {
        "m": 16,
        "ef_construct": 100,
        "full_scan_threshold": 10000
    }
}
```

## Error Handling

### Error Types
```rust
#[derive(Error, Debug)]
pub enum EmbeddingError {
    #[error("ONNX inference failed: {0}")]
    Inference(String),
    #[error("Tokenization failed: {0}")]
    Tokenization(String),
    #[error("Model not loaded: {0}")]
    ModelNotLoaded(String),
    #[error("Input too long: {0} tokens")]
    InputTooLong(usize),
}

#[derive(Error, Debug)]
pub enum IndexError {
    #[error("Qdrant connection failed: {0}")]
    Connection(#[from] qdrant_client::QdrantError),
    #[error("Collection operation failed: {0}")]
    Collection(String),
    #[error("Vector validation failed: {0}")]
    Validation(String),
}
```

### Recovery Strategies
- Model loading failures: Fallback to cached simpler model
- Qdrant connection issues: Retry with exponential backoff
- Embedding failures: Skip chunk with warning, continue processing
- Batch failures: Process remaining items, report partial success

## Performance Optimizations

### Batch Processing
- Optimal batch sizes for different models (8-32)
- GPU acceleration when available
- Memory-efficient streaming for large repositories

### Caching
- Embedding result caching to avoid recomputation
- Model instance reuse across requests
- Vector quantization for reduced storage

### Parallelization
- Concurrent embedding generation
- Parallel Qdrant insertions
- Async processing pipelines

## Testing Strategy

### Unit Tests
- Embedding generation accuracy
- Qdrant client operations
- Model switching functionality
- Error handling edge cases

### Integration Tests
- End-to-end embedding pipeline
- Qdrant collection lifecycle
- Model compatibility validation
- Performance benchmarks

### Quality Validation
- Embedding similarity validation
- ANN recall@100 testing (90% target)
- Model output consistency
- Index integrity checks

## Deployment Considerations

### Model Management
- ONNX model file distribution
- Model version compatibility
- Runtime model switching
- Resource usage monitoring

### Qdrant Operations
- Collection lifecycle management
- Index optimization and snapshots
- Horizontal scaling support
- Backup and recovery procedures

### Monitoring
- Embedding generation latency
- Qdrant operation metrics
- Model performance tracking
- Resource usage statistics
