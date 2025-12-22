# Milestone Dependencies — v1.0-core-index-and-storage

```yaml
features:
  - name: code-chunking-and-ingestion
    depends_on: []
  - name: bm25-index-engine
    depends_on:
      - code-chunking-and-ingestion
  - name: vector-index-and-embeddings
    depends_on:
      - code-chunking-and-ingestion
  - name: metadata-storage
    depends_on:
      - code-chunking-and-ingestion
      - bm25-index-engine
      - vector-index-and-embeddings
```
