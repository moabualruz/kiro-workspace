# RiceGrep Architecture

## Crate Location
`projects/ricecoder/crates/ricegrep/`

## Module Structure

### Core Modules
- **domain/**: Business entities, value objects, events, errors
- **application/**: Use cases, services, ports (interfaces)
- **infrastructure/**: Repository implementations (file, index, event)

### Feature Modules
- **api/**: HTTP/GraphQL API (auth, gateway, handlers)
- **lexical/**: Tantivy-based text indexing and search
- **vector/**: Vector embeddings, Qdrant integration
- **nlq/**: Natural language query parsing and enrichment
- **hybrid/**: Fusion of lexical + vector search
- **chunking/**: Code chunking with tree-sitter parsing
- **indexing_optimization/**: Delta indexing, hash caching, debouncing
- **search/**: Search coordination
- **metadata/**: File metadata extraction

### Entry Points
- **bin/ricegrep.rs**: CLI entry point
- **bin/mcp/**: MCP server for AI assistants
- **bin/installer/**: Plugin installation for Claude Code, OpenCode, etc.

## Key Dependencies
- `tantivy`: Full-text search engine
- `tree-sitter-*`: Multi-language parsing
- `rmcp`: MCP protocol implementation
- `qdrant-client`: Vector database
- `onnxruntime`: Embeddings
- `notify`: File watching
- `axum`: HTTP server
- `async-graphql`: GraphQL API

## Architecture Patterns

### Domain-Driven Design
```
domain/
├── aggregates.rs    # Aggregate roots
├── entities.rs      # Domain entities
├── value_objects.rs # Immutable value types
├── events.rs        # Domain events
└── errors.rs        # Domain-specific errors
```

### Hexagonal/Ports-and-Adapters
```
application/
├── ports.rs         # Interfaces (traits)
├── services.rs      # Application services
└── use_cases/       # Individual use cases
    ├── search_files.rs
    ├── edit_file.rs
    └── write_file.rs

infrastructure/
├── file_repository.rs  # FileRepository impl
├── index_repository.rs # IndexRepository impl
└── event_publisher.rs  # Event publishing
```

## MCP Server
- Starts with background file watcher by default
- Provides search, replace, index tools to AI assistants
- Plugin ecosystem for Claude Code, OpenCode, Codex, Factory Droid

## Performance Features
- Delta indexing (only changed files)
- Hash-based change detection
- Event debouncing for watch mode
- Parallel processing with Rayon
- Memory-mapped file I/O
