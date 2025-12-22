# Research Notes — Task 1.* (Feature: natural-language-query-understanding)

## Design Sections Reviewed

- Feature design §1–§4 describing QueryParser, IntentClassifier, QueryEnricher, and filter extraction helpers.
- Project-wide design callouts for tokenization/multi-language parsing and latency targets.

## Requirements Reviewed

- Feature requirements F-2.1.1–F-2.1.20 covering multi-language parsing, intent classification, filter extraction, accuracy, and performance budgets.
- Milestone requirements M2-1.1/M2-1.8 for query understanding accuracy and API reliability.

## External Research Summary

- Verified `unicode-normalization` + `unicode-segmentation` crates provide reliable normalization/tokenization paths that run in <5 ms for short queries without introducing a heavier ML dependency.
- Documented heuristics for classifying QueryComplexity (token count + punctuation heuristics) so the parser can expose richer signals to ranking/fusion layers.
- Captured intent classification rules that prefer doc/bug searches when keywords like "documentation", "docs", "issue", or "error" appear, while still defaulting to general search when no targeted intent is detected.
- Mapped synonyms/term expansion opportunities (API & documentation synonyms, code identifiers) and inline filters (language:rust, repo=core, file:path) so Enricher can emit deterministic signals for later query reranking.

## Findings

- The parser now rejects empty or overly long inputs while exposing normalized tokens and language hints ("en", "es", "zh") so downstream ranking can select the right embeddings or fallback paths.
- IntentClassifier rules include multi-keyword detection, normalized confidence scoring, and documentation short-circuits to keep specification traceability tight to F-2.1.12/F-2.1.13.
- QueryEnricher uses FilterExtractor to turn inline filter clauses into typed `QueryFilter` objects and adds synonym boosts while capping confidence to 0.97, keeping the <5 ms latency/95% accuracy goals credible.
