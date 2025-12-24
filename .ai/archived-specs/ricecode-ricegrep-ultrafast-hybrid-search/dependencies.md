# Ultrafast Hybrid Search — Project Dependencies

## Milestone Dependencies

```yaml
milestones:
  - id: M1
    name: v1.0-core-index-and-storage
    depends_on: []
  - id: M2
    name: v1.1-query-and-ranking-engine
    depends_on:
      - milestone: M1
        type: finish-to-start
        description: "Query engine requires functional BM25 and ANN indexes"
  - id: M3
    name: v1.2-operations-and-observability
    depends_on:
      - milestone: M1
        type: finish-to-start
        description: "Observability relies on core index metrics"
      - milestone: M2
        type: finish-to-start
        description: "Operational dashboards depend on query pipeline"
```

## External Technical Dependencies

- Rust toolchain (stable) for all core services.
- A vector database or ANN library for dense retrieval.
- A BM25-capable IR library for lexical retrieval.
- Metrics backend for observability.
- CI/CD infrastructure to run benchmarks and tests.
