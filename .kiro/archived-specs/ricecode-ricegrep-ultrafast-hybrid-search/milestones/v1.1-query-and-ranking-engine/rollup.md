# Milestone Rollup: v1.1-query-and-ranking-engine

## Overall Progress: 40%

## Features Status

| Feature | Requirements | Design | Tasks | Overall | Blockers |
|---------|-------------|--------|-------|---------|----------|
| natural-language-query-understanding | 100% | 100% | 0% | 67% | None |
| hybrid-retrieval-and-ranking | 100% | 100% | 0% | 67% | None |
| api-gateway-and-sdk | 100% | 100% | 25% | 45% | Tests blocked (headers-core permission) |

## Milestone Health: 🟡 Implementation in progress (REST/GraphQL guards, tests blocked by headers-core permission)

## Risks
- Implementation depends on resolving `/home/mkh/.cargo/registry/cache/index.crates.io-*/headers-core-0.2.0.crate` permission issues so the validation suites can finish.
- Tasks still need SDK/C bindings, OpenAPI publication, and hybrid fusion features; the architecture work is still stabilizing around the NLQ/Gateway coupling.

## Dependencies
- See `dependencies.md` for Milestone-level dependencies.
- Depends on M1 core indexing infrastructure for end-to-end testing and on artifacts that can rerun `cargo test -p ricegrep` once the registry cache is writable.

## Timeline
- Start: TBD
- Target: TBD
- Updated: 2025-12-21

## Progress Notes
- All M2 features: Requirements and designs completed with hybrid fusion mathematics.
- Query understanding includes intent classification and multi-language support.
- API gateway now hosts an Axum router for `/search`, `/graphql`, `/openapi.json`, and `/health`, backed by `SearchExecutor` and an async-graphql 6.x schema (via `async-graphql-axum` 6.x) reusing the same authentication and ranking pipeline; OpenAPI JSON is served for REST clients and GraphiQL for interactive sanity checks.
- AuthManager tracks API key quotas with per-endpoint limits so both HTTP surfaces enforce the same rate limiting before hitting `SearchCoordinator`.
- `cargo test -p ricegrep` cannot finish because Cargo cannot open `/home/mkh/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/headers-core-0.2.0.crate` (permission denied), so the validation run remains pending while Axum 0.6 pulls headers-core transitively.
