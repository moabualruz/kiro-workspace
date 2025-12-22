# Ultrafast Hybrid Search - Project Specification

## Single Source of Truth

This specification folder contains the complete project definition for the Ultrafast Hybrid Search system. The **single source of truth** for the project intent and architecture is:

**[hybrid-fallback-specification.md](hybrid-fallback-specification.md)** - The comprehensive 20-section specification document that defines:

- Complete hybrid + heuristic semantic architecture
- Full technical requirements and performance targets
- Detailed implementation specifications
- Research findings and academic references
- Mathematical scoring equations and algorithms
- Production deployment architecture
- Evaluation harness and benchmarking expectations

## Specification Hierarchy

All other files in this specification derive from and must align with the single source of truth:

### Project Level
- `requirements.md` - EARS requirements derived from the specification
- `design.md` - Architecture design implementing the specification
- `hybrid-fallback-specification.md` - **SINGLE SOURCE OF TRUTH**

### Milestone Level
- `milestones/v1.0-core-index-and-storage/` - Core indexing infrastructure
- `milestones/v1.1-query-and-ranking-engine/` - Query processing and fusion
- `milestones/v1.2-operations-and-observability/` - Production operations

### Feature Level
- Detailed requirements, designs, and tasks for each component
- All aligned with the comprehensive specification

## Key Project Characteristics

- **Hybrid Search**: BM25 + ANN with Reciprocal Rank Fusion
- **Heuristic Fallback**: AI-independent semantic search (60-70% embedding performance)
- **Performance Target**: <20ms median latency for 10M+ code chunks
- **Architecture**: Rust-based with Tantivy, Qdrant, Tree-Sitter
- **Production Ready**: Memory-mapped metadata, monitoring, benchmarking

## Implementation Status

- ✅ **Requirements**: Fully specified across all levels
- ✅ **Design**: Complete architecture with interfaces and data models
- ✅ **Tasks**: Implementation plans for core features
- 🚧 **Code**: Ready for implementation

## References

The specification incorporates research from:
- Elastic Hybrid Search research
- Qdrant hybrid retrieval guides
- PMI semantic research (Church & Hanks, 1990)
- Academic IR literature on hybrid retrieval systems

---

**For any questions about project scope, architecture, or requirements, refer to `hybrid-fallback-specification.md` as the authoritative source.**