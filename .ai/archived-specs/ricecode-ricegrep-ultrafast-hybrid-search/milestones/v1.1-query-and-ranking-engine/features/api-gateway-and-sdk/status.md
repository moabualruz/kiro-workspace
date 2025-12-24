# Feature Status: api-gateway-and-sdk

## Progress
- Requirements: 100% complete
- Design: 100% complete
- Tasks: Implementation in progress (REST + GraphQL surfaces, rate-limiting, and SDK/C bindings still under construction)

## Task Breakdown
- The API/SDK stack now routes search requests through the NLQ parser/classifier/enricher and the hybrid engine, providing realistic `SearchResponse` payloads while authentication, OpenAPI, and SDK work continue.
- Added a reusable `SearchExecutor`, AuthManager rate-limiting, and an Axum router that exposes `/search`, `/openapi.json`, `/graphql`, `/health`, and a GraphiQL playground so REST and GraphQL both share the same pipeline.
- The GraphQL schema/resolvers now run on async-graphql 6.x (via `async-graphql-axum` 6.x) with the Axum 0.6 stack so GraphQL inputs translate into `SearchRequest` before the shared executor runs.

## Validation
- `cargo test -p ricegrep` (run from `/mnt/f/work/kiro-workspace/projects/ricecoder` with the default `CARGO_HOME`) now requires Axum 0.6's headers-core 0.2.0 dependency, but Cargo cannot open `/home/mkh/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/headers-core-0.2.0.crate` (permission denied), so the lockfile refresh and regression suites remain pending.

## Blockers
- Tests cannot finish until the container/user has permission to read `/home/mkh/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/headers-core-0.2.0.crate` (Cargo aborts with OS error 13 during the latest run).

## Dependencies
- See `dependencies.md` for task-level dependencies.

## Updated: 2025-12-21
