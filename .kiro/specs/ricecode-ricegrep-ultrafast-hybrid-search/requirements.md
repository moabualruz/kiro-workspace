# Ultrafast Hybrid Search — Project Requirements

## Introduction

The purpose of the **Ultrafast Hybrid Search** project is to design and implement a world-class, ultrafast code search engine that accepts natural language queries and returns highly relevant code results with millisecond-scale latency, even on very large repositories.
The project follows Specification-Driven Development (SDD): requirements, design, and tasks are specified before implementation. Requirements use EARS patterns and comply with INCOSE quality rules.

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

## Project-Level Requirements

### P-1.1 Natural Language Query Support

**User Story**  
As a developer, I want to issue natural language queries so that I can retrieve relevant code without remembering exact file names or identifiers.

**Acceptance Criteria**  
- THE Project_System SHALL accept arbitrary Natural Language queries over HTTP and via an SDK.
- WHEN a Natural Language query is received, THE Project_System SHALL transform the query into at least one internal representation suitable for BM25_Index and ANN_Index.
- IF query parsing or embedding generation fails, THEN THE Project_System SHALL return a structured, machine-readable error with an actionable error code.

---

### P-1.2 Ultrafast Query Latency

**User Story**  
As a user, I want query responses to be extremely fast so that the system feels instantaneous even on large codebases.

**Acceptance Criteria**  
- THE Project_System SHALL achieve median query latency below 20 milliseconds for Hybrid_Search on a warm cache for a corpus of at least 10 million Chunks on reference hardware defined in the design.
- WHILE incoming query volume is below the documented maximum QPS, THE Project_System SHALL maintain at least 95th percentile latency below 50 milliseconds.
- IF the system cannot meet its latency targets, THEN THE Project_System SHALL expose diagnostics indicating which subsystem (BM25_Index, ANN_Index, network, or application) is responsible.

---

### P-1.3 BM25 Lexical Retrieval

**User Story**  
As a user, I want precise keyword-based search so that I can locate exact identifiers, error messages, and symbols rapidly.

**Acceptance Criteria**  
- THE Project_System SHALL maintain a BM25_Index over all searchable Chunks.
- WHEN a query is executed, THE Project_System SHALL compute a BM25 score for each candidate Chunk considered in the lexical stage and use the scores in Hybrid_Search ranking.
- IF the BM25_Index is unavailable or out of date, THEN THE Project_System SHALL reject queries with a clear “index invalid” error rather than serving partially indexed results.

---

### P-1.4 Dense Vector Semantic Retrieval

**User Story**  
As a developer, I want semantic search so that queries phrased differently from the code still return relevant code examples.

**Acceptance Criteria**  
- THE Project_System SHALL maintain an ANN_Index of dense vector embeddings for all searchable Chunks.
- WHEN a query is received, THE Project_System SHALL compute a dense vector embedding and retrieve at least top-k candidate Chunks using HNSW or a comparable ANN structure.
- IF ANN_Index recall falls below a configured target threshold during benchmark runs, THEN THE Project_System SHALL record a failure in the performance report and mark the relevant Milestone as “At Risk” until parameters are tuned.

---

### P-1.5 Hybrid Ranking

**User Story**  
As a user, I want results that reflect both keyword matches and semantic similarity so that I get the best possible relevance.

**Acceptance Criteria**  
- WHEN both BM25_Index and ANN_Index are available, THE Project_System SHALL compute a Hybrid_Search score for each candidate using a documented fusion method (e.g., Reciprocal Rank Fusion or weighted interpolation).
- THE Project_System SHALL provide configuration to adjust the relative contribution of lexical and semantic scores for different workloads.
- IF Hybrid_Search fusion cannot be performed, THEN THE Project_System SHALL fall back to BM25-only retrieval and clearly mark the response as “hybrid degraded”.

---

### P-1.6 Code Chunking and Language Awareness

**User Story**  
As a developer, I want the search engine to understand code structure so that returned results correspond to meaningful code units.

**Acceptance Criteria**  
- THE Project_System SHALL parse source files into Chunks using language-aware parsers for all supported languages.
- WHILE parsing is enabled for a language, THE Project_System SHALL generate Chunks aligned with functions, methods, classes, or logical blocks rather than arbitrary fixed-size slices, except where a single unit exceeds maximum token size.
- IF a file cannot be parsed, THEN THE Project_System SHALL fall back to safe line- or block-based chunking and record a warning in the indexing logs.

---

### P-1.7 Immutable, Memory-Mapped Metadata

**User Story**  
As a platform engineer, I want metadata lookup to be essentially free so that it never dominates query latency.

**Acceptance Criteria**  
- THE Project_System SHALL store Chunk metadata (file path, language, offsets, and identifiers) in immutable, memory-mapped binary tables for the read path.
- WHEN a Chunk identifier is known, THE Project_System SHALL retrieve its metadata using direct index-based offsets without any SQL queries or key–value lookups in the query path.
- IF metadata files are corrupted or incompatible with the running version, THEN THE Project_System SHALL refuse to start and surface a clear migration or rebuild error.

---

### P-1.8 Index Build and Update Pipeline

**User Story**  
As an operator, I want to index and update repositories without impacting query latency so that the system can run continuously.

**Acceptance Criteria**  
- THE Project_System SHALL provide a non-interactive Index_Build_Pipeline capable of building full indexes from one or more repositories.
- WHILE Index_Build_Pipeline is running for new or updated data, THE Project_System SHALL keep existing indexes available for queries without blocking read paths.
- IF an index build fails, THEN THE Project_System SHALL leave the previous index version active and mark the new index as failed, with diagnostic logs and metrics.

---

### P-1.9 Observability and Benchmarking

**User Story**  
As a team, we want to observe performance and reliability so that regressions are detected early.

**Acceptance Criteria**  
- THE Project_System SHALL export metrics for query latency, throughput, index size, and ANN recall estimates using a standard metrics format.
- WHEN a new release candidate is created, THE Project_System SHALL be benchmarked automatically against a standard corpus, and results SHALL be stored in a benchmark report under `context/`.
- IF benchmark results fall below the defined thresholds for latency or recall, THEN THE Project_System SHALL prevent promotion of that release to “Production Ready” status without an explicit override documented in the specs.

---

### P-1.10 API and Agent Integration

**User Story**  
As a coding agent developer, I want a stable API so that agents can reliably use the search engine for planning and code generation.

**Acceptance Criteria**  
- THE Project_System SHALL expose a versioned HTTP API for search, plus a Rust client library and at least one other language SDK as defined in Milestone scope.
- WHEN the API evolves, THE Project_System SHALL maintain backward-compatible behaviour for at least one minor version, or SHALL provide a documented migration path.
- IF a breaking change is unavoidable, THEN THE Project_System SHALL update this requirements file, affected milestone requirements, and the traceability matrix before the change is implemented.
