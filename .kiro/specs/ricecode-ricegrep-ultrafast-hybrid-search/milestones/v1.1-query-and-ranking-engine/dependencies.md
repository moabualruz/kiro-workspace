# Milestone Dependencies — v1.1-query-and-ranking-engine

```yaml
features:
  - name: natural-language-query-understanding
    depends_on:
      - code-chunking-and-ingestion
      - vector-index-and-embeddings
  - name: hybrid-retrieval-and-ranking
    depends_on:
      - code-chunking-and-ingestion
      - bm25-index-engine
      - vector-index-and-embeddings
      - metadata-storage
  - name: api-gateway-and-sdk
    depends_on:
      - natural-language-query-understanding
      - hybrid-retrieval-and-ranking
```
