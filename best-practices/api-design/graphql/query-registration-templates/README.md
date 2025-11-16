# Query Registration Templates

This directory contains templates and workflows for registering GraphQL persisted queries.

## Contents

- **build-time-registration.md** - Build-time query registration workflow
- **runtime-registration.md** - Runtime query registration (APQ) workflow
- **manifest-format.md** - Persisted query manifest format specification
- **client-setup.md** - Client-side setup for persisted queries

## Quick Start

### Build-Time Registration

1. Extract queries from client code
2. Generate manifest with query hashes
3. Deploy manifest with application
4. Server loads manifest on startup

### Runtime Registration (APQ)

1. Client sends query with hash on first execution
2. Server validates hash and caches query
3. Subsequent requests use hash only
4. Automatic retry if query not found

## Manifest Format

```json
{
  "version": 1,
  "timestamp": "2025-01-15T10:30:00Z",
  "queries": {
    "a1b2c3d4e5f6...": {
      "query": "query GetUser($id: ID!) { ... }",
      "operationName": "GetUser",
      "complexity": 5
    }
  }
}
```

## Integration Points

- **Build Tools**: Extract queries during build
- **Client Libraries**: Generate hashes and send requests
- **Server**: Cache queries and validate hashes
- **CI/CD**: Validate manifest before deployment

## References

- [Persisted Queries Concept](../persisted-queries-concept.md)
- [Automatic Persisted Queries](../automatic-persisted-queries.md)
- [Query Whitelisting](../query-whitelisting.md)
