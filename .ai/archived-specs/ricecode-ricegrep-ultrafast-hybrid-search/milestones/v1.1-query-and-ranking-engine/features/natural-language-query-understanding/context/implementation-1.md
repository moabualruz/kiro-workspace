# Implementation Notes — Task 1.2 (Feature: natural-language-query-understanding)

## Key Decisions

- Normalized queries via `unicode-normalization`/`unicode-segmentation`, tracked token counts, and derived `QueryComplexity` using punctuation heuristics so the parser exposes both language and structural signals while honoring the <5 ms processing budget.
- Built an intent rule engine that matches keywords, counts matches, and shortcuts to documentation when `docs`/`documentation` appear, allowing the hybrid planner to route queries to the proper ranking/fallback path.
- Added `FilterExtractor` + `QueryEnricher` synonyms to turn inline filters (`language:rust`, `repo=core`, `file:path`) into typed `QueryFilter` entries, augment the search terms, and compute a bounded confidence score before handing queries to the hybrid orchestrator.

## Challenges

- Tuning the match weighting so documentation queries that mention both APIs and docs still surface the documentation intent without ignoring real API-focused requests; solved with a documentation shortcut that fires when relevant tokens are present.

## Testing

- `cargo test -p ricegrep` (from `/mnt/f/work/kiro-workspace/projects/ricecoder` with the default `CARGO_HOME`) confirms the new NLQ parser, classifier, and enricher tests are included alongside the existing lexical/integration/performance suites (2025-12-21).
