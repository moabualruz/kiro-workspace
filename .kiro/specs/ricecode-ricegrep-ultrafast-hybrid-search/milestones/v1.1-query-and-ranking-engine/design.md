# Milestone Design — v1.1-query-and-ranking-engine

## Overview

This document describes the architecture and integration decisions specific to **v1.1-query-and-ranking-engine**. This milestone implements the query processing pipeline that orchestrates natural language understanding, hybrid retrieval, and ranking fusion. It builds on the core indexing infrastructure from M1 to deliver end-to-end search capabilities.

## Architecture Focus

The milestone follows a pipeline architecture for query processing:

```
Query → Understanding → Retrieval → Fusion → Ranking → Response
```

### Key Integration Points
- **Query Understanding** processes natural language into searchable representations
- **API Gateway** provides external interfaces and request handling
- **Hybrid Retrieval** coordinates BM25 and ANN search from M1 components
- **Fusion & Ranking** combines results using Reciprocal Rank Fusion

## Feature Integration

### Pipeline Data Flow
1. **API Gateway** receives and validates requests
2. **Query Understanding** parses and enriches queries
3. **Hybrid Retrieval** executes parallel BM25 + ANN search
4. **Fusion & Ranking** combines and ranks results

### Cross-Feature Interfaces

#### Query Understanding → Hybrid Retrieval
```rust
pub struct EnrichedQuery {
    pub original: String,
    pub tokens: Vec<String>,
    pub embedding: Vec<f32>,
    pub filters: SearchFilters,
    pub query_type: QueryType,
}

pub enum QueryType {
    NaturalLanguage,
    Keyword,
    Hybrid,
}
```

#### Hybrid Retrieval → Fusion & Ranking
```rust
pub struct RetrievalResults {
    pub bm25_results: Vec<ScoredChunk>,
    pub ann_results: Vec<ScoredChunk>,
    pub query_time_bm25: Duration,
    pub query_time_ann: Duration,
}

pub struct FusedResults {
    pub results: Vec<ScoredChunk>,
    pub fusion_method: FusionMethod,
    pub confidence_score: f32,
}
```

## Performance Architecture (from comprehensive specification)

### Parallel Execution
- BM25 and ANN retrieval run concurrently with configurable timeouts
- Query understanding and embedding generation can be pipelined
- Response assembly happens after all retrieval completes

### Latency Breakdown (Target <25ms end-to-end)
- Query understanding: <5ms (intent classification, enrichment)
- Embedding generation: <5ms (ONNX Runtime inference)
- ANN retrieval: <3ms (Qdrant HNSW with 90% recall@100)
- BM25 retrieval: <10ms (Tantivy with weighted fields)
- Fusion & ranking: <2ms (RRF computation)

### Resource Management
- Connection pooling for Qdrant and embedding services
- Configurable concurrency limits (200+ concurrent queries)
- Memory-efficient result processing with streaming

### Query Pipeline Optimization
- **Normal Mode**: Query → Embed → ANN Search → BM25 Search → Fusion → Rerank → Output
- **Fallback Mode**: Query → BM25 → PMI Expand → BM25 Requery → N-gram Rerank → Output
- Automatic mode switching based on ANN/embeddings availability

## Error Handling Strategy

### Cascading Failures
- API layer handles malformed requests
- Query understanding provides fallbacks
- Retrieval failures trigger graceful degradation
- Ranking always produces some results

### Observability
- Detailed timing for each pipeline stage
- Error rates and success metrics
- Query pattern analysis

## Testing Integration

### End-to-End Testing
- Full pipeline testing with realistic queries
- Performance benchmarking against latency targets
- Error injection for resilience validation

### Component Testing
- Unit tests for each pipeline stage
- Integration tests for feature boundaries
- Load testing for concurrent query handling

## Deployment Considerations

### Service Architecture
- Stateless query processing services
- Horizontal scaling for high throughput
- API gateway for request routing

### Configuration Management
- Runtime parameter adjustment
- A/B testing for ranking algorithms
- Gradual rollout of new features

## Security Architecture

### Input Validation
- Query sanitization and length limits
- Rate limiting per client
- Authentication for API access

### Data Protection
- No persistent storage of queries
- Secure communication with embedding services
- Audit logging for compliance

## Monitoring and Observability

### Metrics Collection
- Query latency histograms
- Success/error rates by pipeline stage
- Ranking quality metrics (NDCG, MRR)

### Alerting
- Latency threshold violations
- Error rate spikes
- Service health monitoring

## Migration and Compatibility

### API Evolution
- Versioned endpoints with deprecation notices
- Backward compatibility guarantees
- Migration guides for breaking changes

### Feature Flags
- Gradual rollout of new ranking algorithms
- A/B testing for query understanding improvements
- Rollback capabilities for issues

## Performance Targets

### Latency Breakdown
- Query understanding: <5ms
- BM25 retrieval: <3ms
- ANN retrieval: <5ms
- Fusion & ranking: <2ms
- Total pipeline: <20ms

### Quality Metrics
- NDCG@10: >0.85
- Query success rate: >99%
- API availability: >99.9%
