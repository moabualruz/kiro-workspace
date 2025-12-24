# Research Notes — Dependency Verification (Feature: bm25-index-engine)

## Design Sections Reviewed

- Project design sections 1–4 plus the BM25 schema/query diagrams in Sections 2 and 5.
- Milestone design overview that links the lexical index, ranking, and API planning.

## Requirements Reviewed

- Feature requirement F-1.2.11 (Tantivy integration) and F-1.2.12 (weighted field scoring).
- Milestone requirement M1-1.1 (indexing pipeline) to ensure changes keep the pipeline consistent.

## External Research Summary

- Checked `projects/ricecoder/crates/ricegrep/Cargo.toml` to confirm `tantivy = "0.25.0"` remains the declared dependency so the resolver can satisfy `zstd ^0.13` for the lexical stack.
- Inspected `projects/ricecoder/Cargo.lock` to confirm `zstd 0.13.3`, `zstd-safe 7.2.4`, and `zstd-sys 2.0.16+zstd.1.5.7`; the latter depends on `cc`/`pkg-config`, which remain install prerequisites for the build environment.
- Noted the `learning/knowledge-base/specification-driven-development/spec-workflow-guide.md` guidance on documenting dependency changes and traceability so future maintainers can see the correlation between workspace requirements and the dependency matrix.
- Planned to rerun `cargo test -p ricegrep` from `/mnt/f/work/kiro-workspace/projects/ricecoder` (default `CARGO_HOME`) immediately after the dependency confirmation to cover both integration and performance suites.

## Findings

- The workspace already satisfies the requested `tantivy 0.25.0` + `zstd`/`zstd-safe` pins; no version downgrades are required, and the lockfile entries prove the resolver selected compliant versions.
- `zstd-sys 2.0.16+zstd.1.5.7` pulls in the native `zstd` 1.5.7 toolchain, so operators still need the `cc`/`pkg-config` toolchain on macOS/Linux for builds—a noted risk from the dependency upgrade.
- With dependency parity confirmed, rerunning the benchmark/integration tests will keep the Specification trace intact before declaring the upgrade successful.
