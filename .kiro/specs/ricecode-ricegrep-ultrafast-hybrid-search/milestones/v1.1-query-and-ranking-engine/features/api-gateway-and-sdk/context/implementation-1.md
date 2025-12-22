# Implementation Notes — Task 1.2 (Feature: api-gateway-and-sdk)

## Key Decisions

- Introduced `SearchCoordinator` that reuses the NLQ parser/classifier/enricher plus the hybrid engine so every REST/GraphQL search request flows through the new understanding pipeline before hitting lexical/vector search stacks.
- Updated `RequestHandler`/`APIGateway` to own the coordinator, route validation through it, and surface any NLQ/hybrid failures as structured `HandlerError::Query` responses.
- Seeded the API models with `SearchResponse` enrichment logic (request IDs, highlights) even before generating OpenAPI or SDK artifacts so early API wiring can rely on realistic result payloads.

## Challenges

- Coordinating the asynchronous NLQ pipeline with the synchronous handler required an explicit `SearchCoordinator::execute` future so the handler could serialize errors and keep `max_query_length` validation in place.

## Recent Implementation Updates

- Added `SearchExecutor` so the handler + gateway share the same authentication, validation, and `SearchCoordinator` call sequence; both the REST and GraphQL paths now go through this helper.
- Built the Axum router in `api/http.rs` with `/search`, `/health`, `/openapi.json`, `/graphql`, plus GraphiQL playground support; each route injects `AuthCredentials` headers and reuses the shared executor/GraphQL schema.
- Extended `AuthManager` to enforce per-client/per-endpoint rate limits via `RateLimitConfig`, expose `AuthCredentials`, and return an `AuthContext` that the HTTP surface now logs (and includes in GraphQL context data).
- Created the GraphQL schema/resolvers (`api/graphql.rs`) backed by `async-graphql` 6.x and `async-graphql-axum` 6.x so NLQ search requests are accepted via GraphQL queries through the older Axum 0.6 stack, and introduced an OpenAPI JSON document served from `/openapi.json` for the REST surface.
- Attempted `cargo test -p ricegrep` (workspace root `/mnt/f/work/kiro-workspace/projects/ricecoder` with default `CARGO_HOME`); dependency resolution now needs Axum 0.6 and its transitive crates (headers-core 0.2.0), but Cargo cannot open `/home/mkh/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/headers-core-0.2.0.crate` (permission denied), so the lockfile refresh and validation remain blocked.

## Testing

- `cargo test -p ricegrep` (run from `/mnt/f/work/kiro-workspace/projects/ricecoder` with the default `CARGO_HOME`) executes the new NLQ/parser/handler tests alongside the lexical and performance suites (2025-12-21).
