# Milestone Requirements — v1.0-core-index-and-storage

## Introduction

This document defines milestone-specific requirements for **v1.0-core-index-and-storage** within the Ultrafast Hybrid Search project. This milestone delivers the core indexing infrastructure that enables ultrafast hybrid search. All Milestone requirements trace back to project-level requirements P-1.x.

## Parent Requirements

- Project Requirements: P-1.1 through P-1.12

## Milestone Scope

This milestone implements the foundational indexing and storage capabilities:

1. **Code Chunking and Ingestion**: Language-aware parsing and chunking of source code repositories.
2. **BM25 Index Engine**: High-performance lexical retrieval using Tantivy.
3. **Vector Index and Embeddings**: Semantic indexing with Qdrant and configurable embedding models.
4. **Metadata Storage**: Immutable memory-mapped metadata tables for O(1) access.

## Milestone Requirements

### M1-1.1 Core Objective

THE Milestone SHALL deliver its scoped Features such that all linked Project requirements (P-1.3, P-1.4, P-1.6, P-1.7, P-1.8) can be implemented and validated at Feature level.

### M1-1.2 Quality and Latency Targets

WHILE this Milestone is active, THE Milestone SHALL maintain alignment with the project-level Query_Latency targets defined in P-1.2 and SHALL document any deviations in the milestone rollup.

### M1-1.3 Dependency Alignment

IF this Milestone depends on another Milestone, THEN THE Milestone SHALL document those dependencies in `dependencies.md` and SHALL not mark itself complete until all Finish-to-Start dependencies are satisfied.

### M1-1.4 Index Build Performance

THE Milestone SHALL support building indexes for repositories up to 100GB in size within 30 minutes on reference hardware (16+ cores, 64-256GB RAM, NVMe storage).

### M1-1.5 Index Size Efficiency

THE Milestone SHALL maintain index size below 50% of the original repository size for typical codebases through compression and deduplication.

### M1-1.6 Memory Mapping Validation

THE Milestone SHALL validate that memory-mapped metadata access achieves sub-microsecond latency for typical workloads using chunk_id → offset → metadata lookup pipeline.

### M1-1.7 Embedding Model Compatibility

THE Milestone SHALL support at least three embedding models (VoyageCode3, CodeSage Large V2, Jina Code Embeddings) with automatic dimension detection (256-2048 dimensions) and ONNX Runtime integration.

### M1-1.8 Chunking Quality Metrics

THE Milestone SHALL achieve at least 85% chunk alignment with semantic code units (functions, classes, methods) across supported languages using Tree-Sitter AST parsing.

### M1-1.9 Index Integrity Verification

THE Milestone SHALL implement checksum validation for all index files and metadata tables to detect corruption, with automatic rebuild on corruption detection.

### M1-1.10 Incremental Update Support

THE Milestone SHALL support incremental index updates for modified files without full repository rebuilds, maintaining index consistency and performance.

### M1-1.11 HNSW ANN Configuration

THE Milestone SHALL configure Qdrant HNSW indexes with optimized parameters (M=32, ef_construct=256, ef_search=256) for code embedding performance.

### M1-1.12 Binary Metadata Layout

THE Milestone SHALL implement the memory-mapped binary layout: chunks.map (O(1) lookup), identifiers.bin, offsets.bin, ranges.bin, path_table.bin with deduplication and integrity validation.
