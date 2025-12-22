# Research Notes — Task 1.1 (Feature: hybrid-retrieval-and-ranking)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

## Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M2-1.1 through M2-1.3.
- Feature requirement F-2.2.1.

## External Research Summary

- Reviewed the feature design (Sections 1‑4) to understand the fusion pipeline (CandidateSelector, FusionEngine, ScoreNormalizer, QualityValidator) plus data models (`HybridWeights`, `FusedResults`, `QualityMetrics`).
- Confirmed requirements F-2.2.1–F-2.2.18 expect Reciprocal Rank Fusion, weighted interpolation, learned fusion, quality validation, and monitoring integration.

## Findings

- Plan to benchmark implementations of RRF, weighted blending, and adaptive fusion by prototyping small fusion components that operate on Tantivy `ScoredChunk` results plus ANN hits; candidate selection will deduplicate and diversify results as described in the design.
- Score normalization research should evaluate min-max versus z-score strategies before coding, tracking the required quality metrics (NDCG@10, precision@5, MRR, fusion confidence) and aligning with the QualityValidator’s monitoring hooks.
- Observability/alerting research will catalog metric exporters for latency/quality and define thresholds for telemetry so the final implementation satisfies the monitoring dependencies noted in Task 5 and requirement F-2.2.16.
