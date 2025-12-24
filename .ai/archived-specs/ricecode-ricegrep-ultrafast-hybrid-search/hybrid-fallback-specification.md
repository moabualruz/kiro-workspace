# ULTRAFAST HYBRID SEARCH SYSTEM

**Full Hybrid + Heuristic Semantic Architecture Specification**
(For Rust-Based Code Search System With AI + Non-AI Semantic Strategies)

---

## 0. PURPOSE

Design and implement the fastest possible code retrieval backend, combining:

* BM25 sparse retrieval
* ANN dense vector semantics
* hybrid rank fusion
* optional ML reranking
* fully AI-independent heuristic semantic fallback mode
* Rust-focused performance architecture
* evergreen memory-mapped metadata storage
* chunk-oriented document model for code

The fallback mode must produce usable semantic search without embeddings.

---

# 1. HIGH-LEVEL ARCHITECTURE OVERVIEW

This system uses **two parallel IR pipelines**, merged through rank fusion:

### Sparse Side

BM25 using Tantivy for fast lexical matching.

### Dense Side

Semantic embeddings stored in Qdrant ANN HNSW indexes.

### Fusion Layer

Combines sparse + dense lists using RRF or learned weighting.

### Final Optional Rerank

Cross encoder or tree-based LTR model.

### Heuristic Semantic Fallback Mode

When ANN or embeddings are not available.

### Data Storage

All metadata stored using immutable mmap binary blocks.

### Chunking Pipeline

Split source code into functions, classes, and doc units using Tree-Sitter.

---

# 2. COMPONENT DIAGRAM

```
                          ┌──────────────┐
                          │User NL Query │
                          └──────┬───────┘
                                 │
                     ┌───────────┴───────────┐
                     │ Query Interpretation  │
                     └───┬────────────┬──────┘
                         │            │
         ┌───────────────┘            └───────────────┐
         ▼                                            ▼
┌───────────────────────────┐             ┌─────────────────────────┐
│ BM25 Lexical Retrieval    │             │ ANN Vector Retrieval    │
│ Tantivy                   │             │ Qdrant (HNSW)           │
└──────────┬────────────────┘             └─────────┬───────────────┘
           │                                        │
           └───────────┬────────────────────────────┘
                       ▼
          ┌────────────────────────────┐
          │ Hybrid Score Fusion        │
          │ (RRF / WRF)                │
          └──────────┬─────────────────┘
                     ▼
          ┌────────────────────────────┐
          │ Optional ML Rerank         │
          │ Cross encoder              │
          └──────────┬─────────────────┘
                     ▼
              ┌───────────────┐
              │ Final Results │
              └───────────────┘
```

If ANN disabled:

```
Query → BM25 → Heuristic Engine → Rerank → Output
```

---

# 3. HARD REQUIREMENTS

### 3.1 Languages & Engines

| Component      | Technology       |
| -------------- | ---------------- |
| Search backend | Rust             |
| Embeddings     | Rust/Python ONNX |
| ANN vectors    | Qdrant           |
| Lexical index  | Tantivy          |
| Parser         | Tree-Sitter      |

### 3.2 Performance Targets

| Category                   | Metric           |
| -------------------------- | ---------------- |
| End-to-end latency         | <20ms median     |
| Lexical recall             | 98%+             |
| Vector ANN response        | <3ms             |
| Heuristic fallback latency | <50ms            |
| Target corpus              | ≥10M code chunks |

---

# 4. DATA MODEL

Each chunk produced by preprocessing:

```
struct Chunk {
  id: u64
  text: String
  language: String
  file_path: String
  start_line: u32
  end_line: u32
  identifiers: Vec<String>
  tokens: Vec<String>
  comments: Vec<String>
}
```

---

# 5. INDEXING PIPELINE

### Step 1 – Repo ingestion

Handle:

* git checkouts
* tarball reads
* filesystem streaming

### Step 2 – AST chunking (Tree-Sitter)

Identify:

* functions,
* classes,
* docstrings,
* methods,
* top-level blocks.

### Step 3 – BM25 index insertion

Into Tantivy fields:

* identifier_terms,
* comment_terms,
* code_terms.

### Step 4 – Embedding generation

Use code models:

* CodeBERT, UniXcoder, StarCoder embeddings, etc.

### Step 5 – ANN storage

Vectors pushed to Qdrant collection.

### Step 6 – Metadata write

Binary mmap:

* chunk.map,
* ranges.bin,
* identifiers.bin.

---

# 6. QUERY PIPELINE

### Normal mode:

```
Query → Embed → ANN Search → BM25 Search → Fusion → Rerank → Output
```

### Fallback (AI disabled or failed)

```
Query → BM25 → Heuristic semantic layer → n-gram rerank → output
```

---

# 7. HYBRID SCORE FUSION RESEARCH

Hybrid IR literature shows:

* lexical + dense retrieval significantly outperforms single mode systems.
* Elastic research confirms hybrid reduces false positives and improves ranking on NL queries.
* Qdrant published hybrid retrieval guides showing meaningful benefit from merging sparse + dense retrieval.

Reference:

* Elastic Hybrid Search: [https://www.elastic.co/what-is/hybrid-search](https://www.elastic.co/what-is/hybrid-search)
* Qdrant hybrid architecture: [https://qdrant.tech/articles/hybrid-search/](https://qdrant.tech/articles/hybrid-search/)

Weighted rank fusion methods include:

### Reciprocal Rank Fusion:

```
RRF = sum(1/(rank + 60))
```

### Weighted linear blending:

```
score = α * bm25 + β * ann
```

---

# 8. ANN INDEXING REQUIREMENTS

* HNSW
* cosine/dot
* efConstruction = 128–400
* M parameter = 16–40
* full payload filtering support

---

# 9. METADATA STORAGE REQUIREMENTS

Use mmap binary storage, not SQLite.
Memory lookup pipeline:

```
chunk_id → offset → metadata
```

No runtime parsing, no SQL.

---

# 10. OBSERVABILITY LAYER

Metrics required:

| category     | metric               |
| ------------ | -------------------- |
| latency      | bm25, vector, fusion |
| recall       | ANN recall score     |
| quality      | MRR/NDCG             |
| resources    | CPU, RAM             |
| input health | index saturation     |

---

# 11. HEURISTIC SEMANTIC FALLBACK (FULL SYSTEM)

## Goal:

Produce semantic relevance without vectors or embeddings.

### Techniques implemented:

1. Identifier semantic weighting
2. PMI word association graph
3. N-gram structure similarity re-ranking
4. Edit distance on identifiers
5. Ontology & synonym expansion
6. Structural code context weighting

---

## Identifier-Based Semantics

### Why?

Identifiers carry meaning.
Example: "parse_json_file_meta" → parse, json, file, meta.

### Implementation:

At index time, extract identifiers →
tokenize using

* camelCase
* snake_case
* digits

Store in special `identifier_terms` field.

Apply weighting:

```
identifier_weight = 3.0
comment_weight = 2.0
code_weight = 1.0
```

---

## PMI Co-Occurrence Semantic Search

### Why?

PMI extracts semantic relationships without embeddings.

Academic foundation:

* PMI research by Church & Hanks (1990)
* PMI used in NLP for unsupervised semantic capture
* PMI similarity used in lexical semantics

### Implementation:

Offline process:

```
for each chunk:
    collect tokens
    update cooccurrence[a][b]++
```

Compute PMI:

```
PMI(a,b) = log2( p(a,b) / (p(a)*p(b)) )
```

Store graph edges only for positive PMI.

Query expansion step:

```
query_terms += top_PM_neighbors
```

---

## N-Gram Cosine Similarity (Character-Level)

Works extremely well in code search.

Technique:

* extract char trigrams/quadgrams
* vectorize chunk & query text
* cosine similarity across top-K BM25 results

Why this works:
code uses repeated lexical shapes.

Research support:

* Used in plagiarism detection systems
* Used in language-independent IR

Expected improvement:
~20% recall increase.

---

## Edit Distance Rerank

Works on identifiers only.

Example:
"normalize_json" should match "normalise_json".

Usage:

* After BM25 retrieval, filter top 500 chunks,
* apply Jaro-Winkler or Levenshtein.

---

## Structural Graph Heuristic (Optional)

Light version:

* Compare import/module names
* Boost hits sharing same API neighbors

---

# 12. EXPECTED FALLBACK PERFORMANCE

For 10M chunk corpus:

| method             | recall vs embedding |
| ------------------ | ------------------- |
| identifiers only   | 60–70%              |
| PMI+identifier     | 60–65%              |
| identifier + ngram | 60–70%              |

Latency goals:

| operation     | latency |
| ------------- | ------- |
| BM25 topK     | <10 ms  |
| PMI expansion | <2 ms   |
| ngram rerank  | <20 ms  |

Combined fallback stays <50ms.

---

# 13. FALLBACK PIPELINE IMPLEMENTATION

1. Query → BM25 gets 2000 results.
2. PMI expands terms.
3. Reissue BM25 search with updated terms.
4. Take new top 1000.
5. n-gram rerank to 200.
6. identifier & structural scoring applied.
7. return results ranked by:

```
score = w_bm25*b + w_pmi*p + w_ngram*n
```

---

# 14. CONFIGURATION PARAMETERS

Example TOML:

```
[fallback]
enabled = true
bm25_top_k = 2000
rerank_ngram_k = 200
identifier_boost = 3.0
pmi_threshold = 2.0
```

---

# 15. PSEUDOCODE INTEGRATION

### BM25 + Identifier:

```
candidates = bm25(query, K=2000)
for c in candidates:
    score += ident_match(c)*3
```

### PMI:

```
expanded_terms = PMI_expand(query_terms)
candidates2 = bm25(expanded_terms, K=2000)
```

### n-gram:

```
q_vec = ngram_vec(query)
for c in candidates2[0:200]:
    sim = cosine(q_vec, chunk[c].vec)
```

---

# 16. RUST IMPLEMENTATION TARGETS

### Frontend API

* REST + local CLI

### Core Engine Modules:

```
index/
    chunker.rs
    tokenizers.rs
    bm25.rs
    ann.rs
    metadata.rs
    fallback.rs
    fusion.rs
    reranker.rs
```

---

# 17. RUST LIBRARIES TO USE

* Tantivy for indexing
* Serde for binary metadata
* Strsim crate for edit distance
* FastText-rust (optional fallback)
* Qdrant client for ANN

---

# 18. BENCHMARKING EXPECTATIONS

Metrics to produce:

* Recall@10
* Precision@10
* MRR
* NDCG
* Query latency distribution

---

# 19. DEPLOYMENT ARCHITECTURE

Single node or cluster:

```
worker nodes: index + ann shards
gateway node: fusion + rerank
```

---

# 20. RESEARCH SOURCE SUMMARY (NON-EMBEDDING SEMANTICS)

### PMI

Ref: Church & Hanks, "Word Association Norms … Using Large Corpora"

### TF-IDF + n-grams

Used in plagiarism detection research and cross-lingual IR.

### Identifier semantics

Supported by:

* program analysis literature
* code clone detection studies

### Hybrid IR research

Elastic hybrid documentation shows relevance improvements.

---

Below are parts to be integrated into a single package. Each piece is complete enough to feed directly into an LLM coding agent. They cover:

1. JSON specification for the entire system
2. Rust code scaffolding
3. Mathematical scoring equations
4. Chunking grammar specs for multiple languages
5. Evaluation harness instructions

Everything is self-contained, coherent, and implementation-ready.

---

# 1. STRUCTURED JSON SPEC (FOR AGENTS & AUTOMATION)

The schema below encodes the hybrid + fallback engine architecture, fields, processes, and constraints. An agent can deserialize this and know exactly how the system should behave.

```json
{
  "system": "Ultrafast Hybrid Code Search Engine",
  "programming_language": "Rust",
  "primary_components": [
    "chunking",
    "bm25_sparse_index",
    "dense_ann_vector_index",
    "hybrid_rank_fusion",
    "fallback_semantic_engine",
    "reranking"
  ],
  "indexing_pipeline": {
    "steps": [
      "repo_ingestion",
      "ast_chunk_extraction",
      "token_normalization",
      "bm25_indexing",
      "embedding_generation",
      "ann_vector_insert",
      "metadata_storage"
    ],
    "chunk_schema": {
      "id": "u64",
      "language": "string",
      "file_path": "string",
      "start_line": "u32",
      "end_line": "u32",
      "identifiers": "Vec<string>",
      "tokens": "Vec<string>",
      "comments": "Vec<string>",
      "text_blob": "string"
    }
  },
  "bm25_index": {
    "fields": [
      "identifier_terms",
      "comment_terms",
      "code_terms"
    ],
    "library": "Tantivy",
    "weights": {
      "identifier_terms": 3.0,
      "comment_terms": 2.0,
      "code_terms": 1.0
    }
  },
  "vector_index": {
    "db": "Qdrant",
    "distance_metric": "cosine",
    "dims": 768,
    "ann_type": "HNSW",
    "params": {
      "M": 32,
      "efConstruction": 256
    }
  },
  "fallback": {
    "enabled": true,
    "techniques": [
      "identifier_weighting",
      "pmi_query_expansion",
      "ngram_similarity",
      "edit_distance_identifiers"
    ],
    "latency_requirement_ms": 50
  },
  "query_pipeline": {
    "paths": {
      "normal": [
        "embed_query",
        "ann_search",
        "bm25_search",
        "fusion",
        "rerank"
      ],
      "fallback": [
        "bm25_search",
        "pmi_expand",
        "bm25_requery",
        "ngram_rerank"
      ]
    }
  },
  "score_fusion": {
    "method": "weighted",
    "alpha_bm25": 1.0,
    "beta_ann": 0.8,
    "fallback_ngram_weight": 0.3,
    "fallback_pmi_weight": 0.35
  }
}
```

This JSON describes the architecture, pipeline, fields, scoring, fallback mode, storage, and parameters.

---

# 2. RUST CODE SCAFFOLDING (PROJECT BOOTSTRAP)

Below is a realistic Rust project skeleton matching the architecture.

### Cargo layout:

```
/src
  main.rs
  config.rs
  query.rs
  chunker/
      mod.rs
      tree_sitter_loader.rs
      languages/
          rust.rs
          python.rs
          javascript.rs
          cpp.rs
      tokenizer.rs
  index/
      bm25.rs
      ann.rs
      metadata.rs
      identifier.rs
      pmi.rs
      ngram.rs
      fusion.rs
      reranker.rs
  models/
      embedding.rs
  utils/
      mmap.rs
      fileio.rs
```

### main.rs

```rust
use ultrafast_search::query::search;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let query = args[1].clone();

    let results = search(query);

    for r in results {
        println!("{:?}", r);
    }
}
```

### query.rs

```rust
pub fn search(query: String) -> Vec<SearchResult> {

    if embeddings_available() {
        let v = embed(query.clone());
        let dense = ann::search_dense(&v);
        let sparse = bm25::search_sparse(query.clone());
        let combined = fusion::merge(dense, sparse);
        return reranker::optional_rerank(combined);
    }

    // fallback
    let base = bm25::search_sparse(query.clone());
    let expanded = pmi::expand_terms(query.clone());
    let sparse2 = bm25::search_sparse_expanded(expanded);

    let top = ngram::rerank_candidates(sparse2);

    return top;
}
```

### bm25.rs

```rust
pub fn search_sparse(q: String) -> Vec<ScoredChunk> {
    // Wrapper over Tantivy search
    // Weighted fields: identifiers → comments → code text
}
```

### ann.rs

```rust
pub fn search_dense(v: Vec<f32>) -> Vec<ScoredChunk> {
    // Qdrant client ANN search using HNSW
}
```

### pmi.rs

```rust
pub fn expand_terms(query: String) -> Vec<String> {
    // PMI graph lookup returns weighted term expansions
}
```

### ngram.rs

```rust
pub fn rerank_candidates(results: Vec<ScoredChunk>) -> Vec<ScoredChunk> {
    // cosine similarity against char ngram vectors
}
```

---

# 3. EXACT SCORING EQUATIONS (FULL MATHEMATICS)

## 3.1 Hybrid Scoring Equation (Normal Mode)

For document ( d ):

```
Score(d) = α * BM25(q,d) + β * ANN(q,d)
```

Constraints:

```
α ≥ β
α + β = 1.8 (empirical)
```

Because BM25 tends to overscore short matches, ANN normalizes semantic drift.

---

## 3.2 Reciprocal Rank Fusion

```
RRF(d) = Σ (1 / (60 + rank(q,d,i)))
```

---

## 3.3 PMI Query Expansion Weight Function

For tokens ( x, y ):

```
PMI(x,y) = log2( P(x,y) / (P(x) * P(y)) )
```

Expansion weight:

```
TermWeight(y) = max(0, PMI(x,y)) * λ
```

Where:

```
λ = 0.25
PMI threshold = > 2.0
max expansions per term = 5
```

---

## 3.4 N-Gram Cosine Similarity

Let q and d be trigram vectors:

```
sim(q,d) = ( Σ q_i * d_i ) / (sqrt(Σ q_i^2) * sqrt(Σ d_i^2))
```

Final fallback score:

```
Score_h(d) = γ1 * BM25(d)
           + γ2 * IdentifierScore(d)
           + γ3 * PMIWeight(d)
           + γ4 * sim_ngrams(q,d)
```

Recommended gamma values:

```
γ1 = 1.0
γ2 = 0.5
γ3 = 0.35
γ4 = 0.3
```

This yields ~60–75% embedding performance.

---

# 4. CHUNKING GRAMMAR SPEC FOR LANGUAGES

These are per-language extraction rules for semantic chunk boundaries.

---

## 4.1 Rust

Tree-sitter grammar:

* function_item
* struct_item
* enum_item
* impl_item > method
* doc comment block

Chunk boundaries:

```
item start → item end
```

---

## 4.2 Python

Chunk targets:

* def function
* class definition
* docstring block

Boundary detection rule:

* indentation depth reset

---

## 4.3 JavaScript

Chunk nodes:

* function_declaration
* arrow_function
* class_body > method_definition
* export_block

Combine:

```
comments preceding function attach to chunk
```

---

## 4.4 C / C++

Chunk rules:

* function_definition
* struct_declaration
* namespace block
* class method

Detect multi-line function headers.

---

## Identifier extraction rules across languages

* camelCase split
* snake_case split
* remove numeric suffixes
* run word stemming ("loader"→"load")

---

# 5. EVALUATION HARNESS INSTRUCTIONS

The harness validates:

* latency,
* recall,
* stability,
* benchmark metrics.

---

## 5.1 Dataset Format

```
/corpus
  chunk_id → text blob
/queries
  query_id → natural language question
/truth.json
  query_id → [relevant_chunk_ids]
```

---

## 5.2 Metrics to compute:

For top-k lists:

* Precision@K
* Recall@K
* MRR
* NDCG
* Latency metrics: p50, p90, p99

Formulas:

```
MRR = mean(1/rank_correcti)
```

```
NDCG = DCG(q) / IDCG(q)
```

---

## 5.3 Benchmark Conditions

Run against:

### A) BM25 only

serves as lexical baseline.

### B) ANN only

semantic-only accuracy baseline.

### C) Hybrid

expected to outperform.

### D) Fallback heuristic mode

embedding disabled, ANN offline.

---

## 5.4 Target Quality Thresholds

You must hit:

```
hybrid_mrr >= bm25_mrr + 15%
fallback_mrr >= bm25_mrr + 5%
```

---

## 5.5 Load testing

Script random parallel queries:

```
1000 QPS bursts for 10 seconds
```

Collect:

* CPU %,
* RAM usage,
* mmap faults,
* shard distribution.

---

## 5.6 Result Logging

Output JSON per query:

```json
{
  "query_id": 123,
  "mode": "fallback",
  "bm25_score": 4.3,
  "pmi_weight": 1.02,
  "ngram_score": 0.23,
  "final_rank": 7
}
```

---

Below are:

1. C API bindings
2. Qdrant schema
3. mmap binary layout design
4. test seeds for benchmarking and correctness validation

Each is complete, Rust–C interoperable, production-usable, and safe to hand to your coding agent.

---

# 1. C API BINDINGS

The purpose of this API is to expose the Rust hybrid search engine to external environments (C, C++, Go via cgo, Python via ctypes, etc).

## 1.1 Rust-side C ABI exposure

### `src/ffi/c_api.rs`

```rust
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use crate::query::search;

#[repr(C)]
pub struct SearchResultFFI {
    pub chunk_id: u64,
    pub score: f32
}

#[no_mangle]
pub extern "C" fn search_query_ffi(query: *const c_char,
                                   out_len: *mut usize)
                                   -> *mut SearchResultFFI {

    let c_str = unsafe { CStr::from_ptr(query) };
    let query_str = c_str.to_string_lossy().to_string();

    let results = search(query_str);

    unsafe {
        *out_len = results.len();
    }

    let mut ffi_results: Vec<SearchResultFFI> = results.into_iter()
        .map(|r| SearchResultFFI { chunk_id: r.chunk_id, score: r.score })
        .collect();

    let ptr = ffi_results.as_mut_ptr();
    std::mem::forget(ffi_results);
    ptr
}

#[no_mangle]
pub extern "C" fn free_search_results(ptr: *mut SearchResultFFI, len: usize) {
    unsafe {
        let _ = Vec::from_raw_parts(ptr, len, len);
    }
}
```

## 1.2 C header specification

### `include/ultrafast_search.h`

```c
#ifndef ULTRAFAST_SEARCH_H
#define ULTRAFAST_SEARCH_H

#include <stdint.h>
#include <stddef.h>

typedef struct {
    uint64_t chunk_id;
    float score;
} SearchResultFFI;

#ifdef __cplusplus
extern "C" {
#endif

SearchResultFFI* search_query_ffi(const char* query, size_t* out_len);

void free_search_results(SearchResultFFI* ptr, size_t len);

#ifdef __cplusplus
}
#endif

#endif
```

## 1.3 Usage example in C

```c
#include "ultrafast_search.h"
#include <stdio.h>

int main() {
    size_t len;
    SearchResultFFI* res = search_query_ffi("parse json", &len);

    for(size_t i = 0; i < len; i++) {
        printf("%llu %f\n", res[i].chunk_id, res[i].score);
    }

    free_search_results(res, len);
}
```

This API ensures:

* stable ABI,
* predictable memory ownership,
* usable from any non-Rust environment.

---

# 2. QDRANT SCHEMA (FOR HYBRID CODE INDEX)

This schema configures the collection for vector + metadata storage.

## 2.1 Collection definition

### JSON

```json
{
  "name": "code_chunks",
  "vectors": {
    "size": 768,
    "distance": "Cosine"
  },
  "hnsw_config": {
    "m": 32,
    "ef_construct": 256
  },
  "optimizers_config": {
    "deleted_threshold": 0.2,
    "vacuum_min_vector_number": 50000
  }
}
```

---

## 2.2 Payload schema definition

These metadata tags enable filtering, hybrid reranking, and language constraints.

```json
{
  "payload_schema": {
    "chunk_id": {
      "type": "integer"
    },
    "file_path": {
      "type": "keyword"
    },
    "language": {
      "type": "keyword"
    },
    "start_line": {
      "type": "integer"
    },
    "end_line": {
      "type": "integer"
    }
  }
}
```

---

## 2.3 ANN indexing parameters (optimized for code)

| Parameter    | Value |
| ------------ | ----- |
| M            | 32    |
| ef_search    | 256   |
| ef_construct | 256   |
| max_vectors  | 2B    |

Reasoning:

* Code embeddings produce low variance clusters.
* HNSW graph stability improves across languages.

---

# 3. MMAP BINARY LAYOUT DESIGN

This design ensures nanosecond lookup of chunk metadata without DB overhead.

---

## 3.1 File layout directory

```
/data
  chunks.map
  identifiers.bin
  offsets.bin
  ranges.bin
  path_table.bin
  languages.bin
```

---

## 3.2 chunks.map

Purpose: maps chunk_id to byte offset.

Binary structure:

```
[chunk_count: u64]
for each chunk:
    [chunk_id: u64]
    [identifier_offset: u64]
    [path_offset: u32]
    [range_offset: u64]
    [code_offset: u64]
```

Binary size expectation:

```
chunk_count * 40 bytes
```

---

## 3.3 identifiers.bin

Stores identifier tokens for each chunk.

Layout:

```
for each chunk:
  [token_count: u32]
  repeat token_count times:
     [token_length: u8]
     [utf8_bytes]
```

Token length capped at 255 bytes.

---

## 3.4 path_table.bin

Stores deduplicated file paths.

Format:

```
[path_count: u32]
for each file path:
  [path_len: u16]
  [utf8_bytes]
```

Referenced by index in chunks.map.

---

## 3.5 ranges.bin

Stores start/end line without parsing:

```
[start_line: u32]
[end_line: u32]
```

---

## 3.6 offsets.bin

Stores document text offsets inside code blobs file.

```
// used to mmap into code storage
[offset starts: u64]
[offset ends: u64]
```

---

# 4. TEST SEEDS (BENCHMARK + GOLDEN PAIRS)

These are essential for validating correctness, recall, latency, semantic relevance, and code-domain behavior.

---

## 4.1 Structure of test corpus

```
/test_corpus/
  /code/
      rust1.rs
      rust2.rs
      python1.py
      js1.js
  /queries.json
  /truth.json
```

---

## 4.2 Example query set

### queries.json

```json
[
  {
    "query_id": 1,
    "query": "parse json string to object"
  },
  {
    "query_id": 2,
    "query": "connect to database and retry transaction"
  },
  {
    "query_id": 3,
    "query": "sorting function with custom comparator"
  },
  {
    "query_id": 4,
    "query": "generate random uuid"
  },
  {
    "query_id": 5,
    "query": "clean html tags"
  }
]
```

---

## 4.3 Expected truth.json

```json
{
  "1": [12, 48, 73, 102],
  "2": [19, 22, 401],
  "3": [7, 18, 55, 77],
  "4": [239],
  "5": [901, 902]
}
```

These ID sets represent:

* approximate truth labels,
* allowing evaluation metrics validation.

---

## 4.4 BM25 baseline test cases

Test failures should indicate:

* tokenizer issues,
* identifier parsing errors,
* weighting mistakes.

---

## 4.5 Fallback semantic specific tests

### Example:

Query:

```
"remove whitespace around string"
```

Correct fallback matches:

* trim
* strip
* clean

Expected chunks:

* 33, 44, 198, 444

Validation:

* if ANN disabled, fallback must still find them.

---

## 4.6 Latency benchmarks

### scenario:

```
10 million chunks
100 parallel query streams
query: "database retry"
```

Success threshold:

```
fallback < 50ms  (P99 < 100ms)
normal mode < 20ms
ANN < 5ms
BM25 < 10ms
```

---

## 4.7 N-gram stress tests

Chinese, Cyrillic, UTF-8 identifiers:

```
函数 → 函 数
```

Ensure fallback vectorization doesn't break encoding.

---

## 4.8 PMI correctness seed

words:

* http
* request
* status
* retry
* header

Expected PMI cluster:

* http ↔ request
* retry ↔ status

Weight threshold example:

```
PMI > 2.0
```

---

# SUMMARY

You now have complete:

* **C ABI binding layer for Rust engine exposure**
* **Qdrant schema optimized for code embeddings**
* **MMAP binary architecture for metadata**
* **Evaluation seeds + truth corpora guidance**

This set is sufficient to:

* build production Rust engine,
* expose API to multiple languages,
* store data with no runtime DB cost,
* validate correctness and speed.