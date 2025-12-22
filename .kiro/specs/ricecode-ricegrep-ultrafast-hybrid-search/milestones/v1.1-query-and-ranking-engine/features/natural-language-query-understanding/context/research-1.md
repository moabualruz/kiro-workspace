# Research Notes — Task 1.1 (Feature: natural-language-query-understanding)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

## Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M2-1.1 through M2-1.3.
- Feature requirement F-2.1.1.

## External Research Summary

- Reviewed the feature design (Sections 1‑6) to capture the query understanding pipeline (QueryParser, IntentClassifier, QueryEnricher, FilterExtractor) plus the data models (`ParsedQuery`, `EnrichedQuery`, `Entity`, `QueryContext`).
- Confirmed requirements F-2.1.1–F-2.1.20 demand multi-language parsing, intent classification, query enrichment, filter extraction, and accuracy/latency metrics.

## Findings

- Research will focus on tokenizer/normalizer choices (e.g., `tokenizers`, `unicode-normalization`), language detection heuristics, and possible transformer/ML-assisted intent classifiers to meet the accuracy and fallback expectations documented in the design.
- Query enrichment needs synonym and context databases; plan to evaluate open-source synonym lexicons and define heuristics for expansion limits (F-2.1.9/F-2.1.10) before coding.
- Filter extraction research should catalog entity recognition tools and pattern-matchers (like regex for file types or heuristics for language hints) to ensure we can derive SearchFilters reliably per requirement F-2.1.13.
