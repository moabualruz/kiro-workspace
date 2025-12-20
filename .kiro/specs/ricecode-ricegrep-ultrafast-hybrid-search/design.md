# Ultrafast Hybrid Search — Project Design

## 1. Overview

This document describes the overall system architecture for the **Ultrafast Hybrid Search** project. It addresses project-level requirements P-1.1 through P-1.10 and provides the architectural backbone for all milestones and features.

The system is a read-optimized, pre-indexed hybrid search engine for large codebases. It combines BM25 lexical search with dense vector semantic search and optional reranking to deliver high-quality results at millisecond-scale latencies. The implementation is primarily in Rust, with external services (such as embedding models or a vector database) accessed via stable APIs.

## 2. High-Level Architecture

The architecture follows a layered structure:

- **Client Layer**: CLI, IDE extensions, HTTP clients, and coding agents.
- **API Layer**: HTTP/JSON API with authentication, query validation, and rate limiting.
- **Query Orchestrator**: Coordinates lexical retrieval, semantic retrieval, hybrid fusion, and reranking.
- **Retrieval Layer**:
  - BM25 Engine (IR library such as Tantivy).
  - ANN Engine (vector search using HNSW).
- **Metadata and Storage Layer**:
  - Immutable memory-mapped metadata tables.
  - Read-optimized index files.
- **Index Build Pipeline**:
  - Repository scanner, parser, chunker, embedder, and index writer.
- **Observability Layer**:
  - Metrics, logs, and traces for all subsystems.

## 3. Components and Interfaces

### 3.1 API Layer

- Accepts search requests (query string, optional filters, pagination, and tuning parameters).
- Normalizes and validates input before passing to Query Orchestrator.
- Returns structured JSON responses containing ranked Chunk results.
- Exposes versioned endpoints, with backward compatibility policies per requirement P-1.10.

### 3.2 Query Orchestrator

- Converts Natural Language queries into lexical tokens and dense vectors.
- Executes BM25 and ANN retrieval in parallel when configured.
- Performs hybrid fusion and optional reranking.
- Assembles results with metadata and returns them to the API Layer.
- Emits timing information for each stage to the Observability_Stack.

### 3.3 BM25 Engine

- Implemented using a high-performance IR library with BM25 scoring.
- Stores one or more indexes sharded by repository, language, or logical segments.
- Reads are fully memory-mapped and read-only; writes happen only in the Index_Build_Pipeline.
- Interface: `search_lexical(query_terms, filters, k) -> [candidate_ids, scores]`.

### 3.4 ANN Engine

- Backed by a vector search system leveraging HNSW for approximate nearest neighbour search.
- Strictly separated from the BM25 Engine for clear responsibilities.
- Interface: `search_semantic(query_vector, filters, k) -> [candidate_ids, distances]`.

### 3.5 Metadata Layer

- Stores mapping from internal Chunk IDs to file paths, language, line ranges, and other attributes.
- Implemented as immutable, memory-mapped binary tables loaded at startup.
- Interface: `get_metadata(chunk_id) -> MetadataRecord` with O(1) offset lookup.

### 3.6 Index Build Pipeline

- Offline pipeline that scans repositories, parses files into Chunks, extracts textual content and identifiers for BM25, generates dense embeddings for ANN, and writes metadata tables.
- Finalizes and atomically publishes new indexes with version metadata.
- Designed to run on separate workers to avoid impacting query latency.

### 3.7 Observability Layer

- Metrics emitters integrated with API, Query Orchestrator, BM25 Engine, ANN Engine, and Index Build Pipeline.
- Collects latency histograms, QPS, success/error counts, index sizes, and ANN recall estimates.
- Exposes dashboards to track Milestone and Project health.

## 4. Data Models

### 4.1 ChunkMetadata

```rust
pub struct ChunkMetadata {
    pub chunk_id: u64,
    pub repository_id: u32,
    pub file_path_offset: u64,
    pub language_id: u16,
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
}
```

### 4.2 IndexVersion

```rust
pub struct IndexVersion {
    pub version_id: u64,
    pub created_at_unix: u64,
    pub bm25_path: String,
    pub ann_path: String,
    pub metadata_path: String,
    pub corpus_size_chunks: u64,
}
```

## 5. Error Handling

- Validation errors for malformed queries return 4xx HTTP codes with structured payloads.
- System errors such as missing index files return 5xx codes and emit high-severity logs.
- Partial failures in BM25 or ANN subsystems trigger graceful degradation and flags in responses.
- Index build failures never swap in incomplete indexes; previous versions remain active.

## 6. Testing Strategy

- Unit tests for tokenization, embedding, scoring, and metadata lookups.
- Integration tests validating BM25-only, ANN-only, and hybrid flows.
- Performance tests measuring latency and throughput at target scales.
- Regression tests using a curated code corpus with expected results.

## 7. Design Decisions

1. Combine BM25 and ANN to improve relevance versus either alone.
2. Use immutable, memory-mapped structures for read paths to minimize latency.
3. Offload index builds to separate processes to avoid runtime contention.
4. Use Rust as the primary implementation language for safety and performance.
