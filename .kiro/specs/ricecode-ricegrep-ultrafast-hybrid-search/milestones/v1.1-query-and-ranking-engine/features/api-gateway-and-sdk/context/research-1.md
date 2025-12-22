# Research Notes — Task 1.1 (Feature: api-gateway-and-sdk)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

## Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M2-1.1 through M2-1.3.
- Feature requirement F-2.3.1.

## External Research Summary

- Reviewed the feature design (Sections 1‑6) to catalog the intended APIGateway/RequestHandler/SDKGenerator/AuthManager stack, OpenAPI/GraphQL interfaces, and multi-language SDK targets.
- Confirmed that the feature requirements (F-2.3.1–F-2.3.20) demand OpenAPI 3.0 REST, GraphQL, API key/OAuth authentication, rate limiting, and SDKs for Rust/Python/TypeScript plus C ABI bindings.

## Findings

- The API gateway will be implemented atop `axum`/Axum's `Router`/middleware pattern, with OpenAPI spec generation and GraphQL schema/resolvers as documented in the design; this will guide research into existing OpenAPI tooling (e.g., `utoipa`) and GraphQL server frameworks (e.g., `async-graphql`) before code is written.
- SDK generation requires templates per language, leveraging the OpenAPI spec plus grammar for C ABI bindings; early research should gather best practices for packaging Rust crates (with async clients), Python `asyncio` libraries, and npm packages with typed definitions.
- Authentication/rate-limiting research must cover API key storage, OAuth handling, JWT issuance, and per-client throttling strategies to satisfy requirements F-2.3.3–F-2.3.6 while ensuring monitoring hooks (F-2.3.12) are also planned.
