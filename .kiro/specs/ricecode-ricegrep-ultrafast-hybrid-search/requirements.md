# Ultrafast Hybrid Search — Project Requirements

## Introduction

The purpose of the **Ultrafast Hybrid Search** project is to design and implement a world-class, ultrafast code search engine that accepts natural language queries and returns highly relevant code results with millisecond-scale latency, even on very large repositories.

**These requirements derive from and must align with `hybrid-fallback-specification.md` - the single source of truth for the project intent and comprehensive technical specification.**

The project follows Specification-Driven Development (SDD): requirements, design, and tasks are specified before implementation. Requirements use EARS patterns and comply with INCOSE quality rules.

The system implements both AI-powered hybrid search (BM25 + ANN with Reciprocal Rank Fusion) and a complete heuristic semantic fallback mode that provides 60-70% of AI performance without neural embeddings.

## Glossary

- **Project_System**: The overall Ultrafast Hybrid Search system defined in this document.
- **Milestone**: A major release or project phase delivering a coherent subset of capabilities.
- **Feature**: A concrete user-facing or system capability specified within a milestone.
- **Chunk**: A semantically meaningful segment of source code (e.g., function, method, class).
- **BM25_Index**: A sparse lexical retrieval index using the BM25 ranking function over code chunks.
- **ANN_Index**: An approximate nearest neighbour index (HNSW) over dense vector embeddings.
- **Hybrid_Search**: Combined retrieval that uses both BM25_Index scores and ANN_Index similarity.
- **Query_Latency**: Time between receiving a query and returning the ranked results.
- **Index_Build_Pipeline**: Offline process that parses code, generates chunks, embeddings, and indexes.
- **Observability_Stack**: Metrics, logs, and traces exposing system health and performance.
- **Embedding_Model**: A transformer-based model that converts code/text into dense vector representations.
- **Reciprocal_Rank_Fusion**: Algorithm for combining rankings from multiple retrieval systems.

## Project-Level Requirements

### P-1.1 Natural Language Query Support

**User Story**
As a developer, I want to issue natural language queries so that I can retrieve relevant code without remembering exact file names or identifiers.

**Acceptance Criteria**
- THE Project_System SHALL accept arbitrary Natural Language queries over HTTP and via an SDK.
- WHEN a Natural Language query is received, THE Project_System SHALL transform the query into at least one internal representation suitable for BM25_Index and ANN_Index.
- IF query parsing or embedding generation fails, THEN THE Project_System SHALL return a structured, machine-readable error with an actionable error code.
- THE Project_System SHALL support queries up to 1000 characters in length.
- THE Project_System SHALL handle Unicode characters and multiple natural languages in queries.

---

### P-1.2 Ultrafast Query Latency

**User Story**
As a user, I want query responses to be extremely fast so that the system feels instantaneous even on large codebases.

**Acceptance Criteria**
- THE Project_System SHALL achieve median query latency below 20 milliseconds for Hybrid_Search on a warm cache for a corpus of at least 10 million Chunks on reference hardware defined in the design.
- WHILE incoming query volume is below the documented maximum QPS, THE Project_System SHALL maintain at least 95th percentile latency below 50 milliseconds.
- IF the system cannot meet its latency targets, THEN THE Project_System SHALL expose diagnostics indicating which subsystem (BM25_Index, ANN_Index, network, or application) is responsible.
- THE Project_System SHALL achieve p99 latency below 100 milliseconds under normal load.
- THE Project_System SHALL support at least 100 queries per second sustained load.

---

### P-1.3 BM25 Lexical Retrieval

**User Story**
As a user, I want precise keyword-based search so that I can locate exact identifiers, error messages, and symbols rapidly.

**Acceptance Criteria**
- THE Project_System SHALL maintain a BM25_Index over all searchable Chunks.
- WHEN a query is executed, THE Project_System SHALL compute a BM25 score for each candidate Chunk considered in the lexical stage and use the scores in Hybrid_Search ranking.
- IF the BM25_Index is unavailable or out of date, THEN THE Project_System SHALL reject queries with a clear "index invalid" error rather than serving partially indexed results.
- THE Project_System SHALL support BM25 with configurable k1 and b parameters.
- THE Project_System SHALL handle multi-term queries with proper term weighting.

---

### P-1.4 Dense Vector Semantic Retrieval

**User Story**
As a developer, I want semantic search so that queries phrased differently from the code still return relevant code examples.

**Acceptance Criteria**
- THE Project_System SHALL maintain an ANN_Index of dense vector embeddings for all searchable Chunks.
- WHEN a query is received, THE Project_System SHALL compute a dense vector embedding and retrieve at least top-k candidate Chunks using HNSW or a comparable ANN structure.
- IF ANN_Index recall falls below a configured target threshold during benchmark runs, THEN THE Project_System SHALL record a failure in the performance report and mark the relevant Milestone as "At Risk" until parameters are tuned.
- THE Project_System SHALL support embeddings with dimensions between 256 and 2048.
- THE Project_System SHALL achieve at least 90% recall@100 for semantic retrieval.

---

### P-1.5 Hybrid Ranking

**User Story**
As a user, I want results that reflect both keyword matches and semantic similarity so that I get the best possible relevance.

**Acceptance Criteria**
- WHEN both BM25_Index and ANN_Index are available, THE Project_System SHALL compute a Hybrid_Search score for each candidate using a documented fusion method (e.g., Reciprocal Rank Fusion or weighted interpolation).
- THE Project_System SHALL provide configuration to adjust the relative contribution of lexical and semantic scores for different workloads.
- IF Hybrid_Search fusion cannot be performed, THEN THE Project_System SHALL fall back to BM25-only retrieval and clearly mark the response as "hybrid degraded".
- THE Project_System SHALL support Reciprocal Rank Fusion (RRF) with configurable k parameter.
- THE Project_System SHALL return results ranked by hybrid score with tie-breaking by individual subsystem scores.

---

### P-1.6 Code Chunking and Language Awareness

**User Story**
As a developer, I want the search engine to understand code structure so that returned results correspond to meaningful code units.

**Acceptance Criteria**
- THE Project_System SHALL parse source files into Chunks using language-aware parsers for all supported languages.
- WHILE parsing is enabled for a language, THE Project_System SHALL generate Chunks aligned with functions, methods, classes, or logical blocks rather than arbitrary fixed-size slices, except where a single unit exceeds maximum token size.
- IF a file cannot be parsed, THEN THE Project_System SHALL fall back to safe line- or block-based chunking and record a warning in the indexing logs.
- THE Project_System SHALL support at least Rust, Python, JavaScript, TypeScript, Java, and Go.
- THE Project_System SHALL limit chunks to maximum 512 tokens to fit embedding model constraints.

---

### P-1.7 Immutable, Memory-Mapped Metadata

**User Story**
As a platform engineer, I want metadata lookup to be essentially free so that it never dominates query latency.

**Acceptance Criteria**
- THE Project_System SHALL store Chunk metadata (file path, language, offsets, and identifiers) in immutable, memory-mapped binary tables for the read path.
- WHEN a Chunk identifier is known, THE Project_System SHALL retrieve its metadata using direct index-based offsets without any SQL queries or key–value lookups in the query path.
- IF metadata files are corrupted or incompatible with the running version, THEN THE Project_System SHALL refuse to start and surface a clear migration or rebuild error.
- THE Project_System SHALL use memory-mapped files for O(1) metadata access.
- THE Project_System SHALL validate metadata integrity on startup.

---

### P-1.8 Index Build and Update Pipeline

**User Story**
As an operator, I want to index and update repositories without impacting query latency so that the system can run continuously.

**Acceptance Criteria**
- THE Project_System SHALL provide a non-interactive Index_Build_Pipeline capable of building full indexes from one or more repositories.
- WHILE Index_Build_Pipeline is running for new or updated data, THE Project_System SHALL keep existing indexes available for queries without blocking read paths.
- IF an index build fails, THEN THE Project_System SHALL leave the previous index version active and mark the new index as failed, with diagnostic logs and metrics.
- THE Project_System SHALL support incremental index updates.
- THE Project_System SHALL provide progress reporting during index builds.

---

### P-1.9 Observability and Benchmarking

**User Story**
As a team, we want to observe performance and reliability so that regressions are detected early.

**Acceptance Criteria**
- THE Project_System SHALL export metrics for query latency, throughput, index size, and ANN recall estimates using a standard metrics format.
- WHEN a new release candidate is created, THE Project_System SHALL be benchmarked automatically against a standard corpus, and results SHALL be stored in a benchmark report under `context/`.
- IF benchmark results fall below the defined thresholds for latency or recall, THEN THE Project_System SHALL prevent promotion of that release to "Production Ready" status without an explicit override documented in the specs.
- THE Project_System SHALL export metrics in Prometheus format.
- THE Project_System SHALL include automated regression tests in CI/CD pipeline.

---

### P-1.10 API and Agent Integration

**User Story**
As a coding agent developer, I want a stable API so that agents can reliably use the search engine for planning and code generation.

**Acceptance Criteria**
- THE Project_System SHALL expose a versioned HTTP API for search, plus a Rust client library and at least one other language SDK as defined in Milestone scope.
- WHEN the API evolves, THE Project_System SHALL maintain backward-compatible behaviour for at least one minor version, or SHALL provide a documented migration path.
- IF a breaking change is unavoidable, THEN THE Project_System SHALL update this requirements file, affected milestone requirements, and the traceability matrix before the change is implemented.
- THE Project_System SHALL provide OpenAPI/Swagger documentation.
- THE Project_System SHALL support both REST and GraphQL query interfaces.

---

### P-1.11 Embedding Model Integration

**User Story**
As a system operator, I want configurable embedding models so that I can optimize for different codebases and performance requirements.

**Acceptance Criteria**
- THE Project_System SHALL support multiple embedding models including VoyageCode3, CodeSage Large V2, and Jina Code Embeddings.
- THE Project_System SHALL allow runtime switching between embedding models.
- THE Project_System SHALL cache embeddings to avoid recomputation during index builds.
- THE Project_System SHALL validate embedding model compatibility with chunk size limits.

---

### P-1.12 Error Handling and Resilience

**User Story**
As a user, I want the system to handle failures gracefully so that temporary issues don't break my workflow.

**Acceptance Criteria**
- THE Project_System SHALL implement circuit breakers for external service calls.
- THE Project_System SHALL provide configurable timeouts for all operations.
- THE Project_System SHALL implement graceful degradation when subsystems fail.
- THE Project_System SHALL log all errors with structured context for debugging.

---

### P-1.13 Heuristic Semantic Fallback

**User Story**
As a user, I want semantic search capabilities even when AI embeddings are unavailable so that the system remains useful in constrained environments.

**Acceptance Criteria**
- THE Project_System SHALL implement identifier-based semantic weighting with configurable boost factors (identifier_weight = 3.0, comment_weight = 2.0, code_weight = 1.0).
- THE Project_System SHALL support PMI (Pointwise Mutual Information) query expansion for semantic term relationships using PMI(x,y) = log2(P(x,y) / (P(x) * P(y))).
- THE Project_System SHALL provide n-gram cosine similarity reranking for character-level semantic matching with trigram/quadgram extraction.
- THE Project_System SHALL achieve at least 60-70% of AI embedding performance in fallback mode.
- THE Project_System SHALL maintain sub-50ms query latency in heuristic fallback mode.
- THE Project_System SHALL automatically switch to fallback mode when ANN/embeddings are unavailable.

---

### P-1.14 Hybrid Score Fusion

**User Story**
As a user, I want optimal result ranking that combines lexical and semantic relevance so that I get the best possible search results.

**Acceptance Criteria**
- THE Project_System SHALL implement Reciprocal Rank Fusion (RRF) with configurable k parameter using RRF(d) = Σ(1/(60 + rank(q,d,i))).
- THE Project_System SHALL support weighted linear blending of BM25 and ANN scores using Score(d) = α * BM25(q,d) + β * ANN(q,d) where α ≥ β and α + β = 1.8.
- THE Project_System SHALL provide configurable fusion parameters for different use cases.
- THE Project_System SHALL achieve at least 15% MRR improvement over BM25-only baseline.
- THE Project_System SHALL support both sparse and dense vector fusion in Qdrant.

---

### P-1.15 Memory-Mapped Metadata Storage

**User Story**
As a platform engineer, I want metadata access to be essentially free so that it never dominates query latency.

**Acceptance Criteria**
- THE Project_System SHALL store chunk metadata in immutable memory-mapped binary tables with chunk_id → offset → metadata lookup pipeline.
- THE Project_System SHALL achieve O(1) metadata lookup via direct offset calculations without SQL queries or key-value lookups.
- THE Project_System SHALL validate metadata integrity with checksums on startup and refuse to start on corruption.
- THE Project_System SHALL support incremental metadata updates without full table rebuilds.
- THE Project_System SHALL maintain sub-microsecond metadata access latency for typical workloads.
