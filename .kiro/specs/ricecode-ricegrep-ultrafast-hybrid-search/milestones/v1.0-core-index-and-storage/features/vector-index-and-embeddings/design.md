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
