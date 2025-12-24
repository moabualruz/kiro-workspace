# Research Notes — Task 1.1 (Feature: code-chunking-and-ingestion)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

## Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M1-1.1 through M1-1.3.
- Feature requirement F-1.1.1.

## External Research Summary

### Tree-Sitter Strategy
- Use the upstream grammars listed in `hybrid-fallback-specification.md` (Rust, Python, JavaScript/TypeScript, Java, Go, plus C/C++) so semantic units align with P‑1.6 acceptance criteria (functions/classes/methods).  
- Build parsers once at startup and reuse them; Tree-Sitter’s `Language` objects are thread-safe, while `Parser` instances must be created per thread to avoid contention—this matches the design’s streaming + concurrency goals.

### Chunking & Tokenization
- Follow the 512-token cap by integrating the same tokenizer pipeline used for embeddings (ensures compatibility with ONNX models later).  
- For fallback chunking, keep a sliding window with 50-line overlap, as recommended in the hybrid spec when AST parsing fails; this preserves context while respecting token limits.

### Identifier Extraction
- Apply camelCase + snake_case splitting with Unicode normalization (NFKC) before storing identifiers.  
- Weight identifiers/comments/code at 3.0/2.0/1.0 respectively (project design §3) so BM25 and fallback scoring stay consistent; emit these weights directly into chunk metadata for reuse downstream.

### Performance Practices
- Stream files from disk (Tokio async) and bound concurrent file handles to avoid exhausting OS limits on large repos (M1‑1.9 target: 100 GB in 30 min on 16‑core hardware).  
- Use memory pools for token buffers to minimize allocations when processing millions of chunks.

### Error Handling
- When Tree-Sitter parsing fails, log structured warnings including file path + parser name, then fall back immediately without retry loops to keep throughput high (F‑1.1.6).  
- Collect stats (parsed chunks, fallback chunks, skipped files) for observability requirements and to feed the benchmarking harness later.
