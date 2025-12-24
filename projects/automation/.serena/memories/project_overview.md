# Project Overview

## Purpose
This project contains cross-platform automation tools for common workspace tasks. The tools are written in Rust and compiled to native binaries for maximum performance and cross-platform compatibility, working on Windows, Linux, and macOS (both x64 and ARM).

## Tech Stack
- **Language**: Rust 1.70+ (edition 2021)
- **Build System**: Cargo
- **Key Dependencies**:
  - clap (4.5) - Command line argument parsing
  - tokio (1.40) - Async runtime
  - serde (1.0) - Serialization
  - axum (0.7) - Web framework for MCP server
  - insta (1.34) - Snapshot testing
  - criterion (0.5) - Benchmarking
- **Testing**: Built-in Rust testing with insta for snapshots
- **Linting**: Clippy
- **Formatting**: rustfmt

## Rough Codebase Structure
- `src/application/` - Application layer with queries, services, command/query buses
- `src/cli/` - Command line interface with interactive components
- `src/core/` - Core entities and domain logic
- `src/utils/` - Utility functions for file system, execution, colors
- `src/website_generator/` - Static site generation
- `src/documentation/` - Documentation rendering and verification
- `tests/` - Integration tests
- `benches/` - Performance benchmarks

## Platform Support
- Windows (x64, ARM64)
- Linux (x64 glibc, ARM64 glibc)
- macOS (x64 Intel, ARM64 Apple Silicon)

## Key Features
- Project scaffolding from boilerplates
- Code generation from templates
- Multi-project test orchestration
- Linting across technologies
- Schema validation
- Dataset building for AI training
- Performance profiling
- MCP server mode for AI integration