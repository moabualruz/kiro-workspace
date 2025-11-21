# Research Findings: Rust Standards and CLI Best Practices

## Research Date

November 20, 2025

## Key Findings from Online Research

### 1. CLI Argument Parsing (2024-2025)

**Current State**:

- **clap v4** is the modern standard for CLI argument parsing in Rust
- **structopt** is now in maintenance mode; features are integrated into clap v3+
- **clap derive macros** are the recommended approach (not builder pattern)
- Rust 2024 edition stabilized async functions in traits, improving async API ergonomics

**Best Practice**:

- Use `clap` with derive macros for new projects
- Prefer declarative syntax over builder pattern
- Support shell completion generation
- Use `structopt` only for legacy projects

**Key Crates**:

- `clap` - Command-line argument parsing
- `clap_complete` - Shell completion generation
- `clap_derive` - Derive macros for clap

### 2. Error Handling (2024-2025)

**Current Consensus**:

- **thiserror** for libraries (custom error types with Display/Error trait)
- **anyhow** for applications (flexible error handling with context)
- **error-stack** emerging as alternative for complex error chains
- **snafu** for structured error handling with context

**Best Practice**:

- Libraries: Use `thiserror` for custom error types
- Applications: Use `anyhow` for flexible error handling
- Always add context with `.context()` or `.with_context()`
- Avoid `unwrap()` and `expect()` in production code
- Use `?` operator for error propagation

**Key Crates**:

- `thiserror` - Custom error types
- `anyhow` - Flexible error handling
- `error-stack` - Error chain tracking
- `snafu` - Structured error handling

### 3. Async/Await and Concurrency (2024-2025)

**Current State**:

- **tokio** is the dominant async runtime (1.0+ stable)
- Async functions in traits now stable in Rust 2024 edition
- Cancel safety is important consideration
- Arc + RwLock pattern for shared state in async contexts

**Best Practice**:

- Use tokio for most async applications
- Prefer `tokio::join!` for concurrent operations
- Use `tokio::select!` for racing operations
- Implement cancel-safe operations
- Use `Arc<RwLock<T>>` for read-heavy workloads
- Use `Arc<Mutex<T>>` for write-heavy workloads

**Key Crates**:

- `tokio` - Async runtime
- `async-trait` - Async trait methods (pre-2024 edition)
- `futures` - Future utilities
- `tokio-util` - Tokio utilities

### 4. Web Frameworks (2024-2025)

**Axum**:

- Modern, composable, built on Tower
- Excellent for microservices and APIs
- Strong type safety
- Excellent error handling patterns

**Actix-web**:

- High performance
- Mature ecosystem
- Actor-based architecture
- Good for traditional web applications

**Best Practice**:

- New projects: Use Axum
- Existing projects: Maintain Actix-web
- Both support async/await and modern Rust patterns

### 5. Testing Strategies (2024-2025)

**Unit Testing**:

- Standard `#[test]` attribute
- `#[tokio::test]` for async tests
- Arrange-Act-Assert pattern

**Property-Based Testing**:

- `proptest` is the modern standard
- `quickcheck` is older but still used
- Excellent for finding edge cases

**Snapshot Testing**:

- `insta` is the modern standard
- `snapbox` for CLI testing
- Excellent for regression testing

**Integration Testing**:

- Tests in `tests/` directory
- Use ephemeral databases (testcontainers)
- Mock external services

**Key Crates**:

- `tokio` - Async test runtime
- `proptest` - Property-based testing
- `insta` - Snapshot testing
- `snapbox` - CLI snapshot testing
- `testcontainers` - Ephemeral containers
- `mockall` - Mocking framework

### 6. Logging and Observability (2024-2025)

**Structured Logging**:

- `tracing` is the modern standard
- `log` is older but still widely used
- Structured logging with key-value pairs

**Metrics**:

- `prometheus` client library
- `metrics` crate for abstraction
- OpenTelemetry integration

**Tracing**:

- `tracing` with OpenTelemetry
- `jaeger` for distributed tracing
- `tokio-console` for async debugging

**Key Crates**:

- `tracing` - Structured logging and tracing
- `tracing-subscriber` - Tracing configuration
- `prometheus` - Metrics collection
- `opentelemetry` - Observability standards
- `tokio-console` - Async debugging

### 7. Architectural Patterns (2024-2025)

**Trait-Based Polymorphism**:

- Preferred over inheritance
- Trait objects for dynamic dispatch
- Generics for static dispatch
- Blanket implementations for extensibility

**Event-Driven Architecture**:

- Channels for communication
- Event buses for pub/sub
- Async/await for event handling

**Plugin Architecture**:

- Dynamic library loading with `libloading`
- Trait-based plugin interfaces
- Version management important

**Domain-Driven Design**:

- Entities, Value Objects, Aggregates
- Domain Events
- Repositories for persistence
- Type-driven domain modeling

**ECS (Entity-Component-System)**:

- Data-oriented design
- Cache-friendly layouts
- Excellent for performance-critical code
- `bevy_ecs` is popular standalone ECS

### 8. CLI-Specific Patterns (2024-2025)

**Command Dispatch**:

- Subcommand hierarchies
- Trait-based command handlers
- Enum-based command routing

**Configuration Management**:

- `config` crate for configuration files
- `serde` for serialization
- Environment variables for overrides
- TOML/YAML for config files

**Output Formatting**:

- `colored` for colored output
- `prettytable` for tables
- `serde_json` for JSON output
- `indicatif` for progress bars

**Interactive Prompts**:

- `dialoguer` for interactive prompts
- `inquire` for modern prompts
- `rustyline` for REPL-like interfaces

**Shell Integration**:

- `clap_complete` for shell completion
- `shlex` for shell parsing
- `which` for finding executables

**Key Crates**:

- `clap` - Argument parsing
- `config` - Configuration management
- `colored` - Colored output
- `indicatif` - Progress bars
- `dialoguer` - Interactive prompts
- `inquire` - Modern prompts
- `rustyline` - REPL interface

### 9. Performance Optimization (2024-2025)

**Profiling Tools**:

- `flamegraph` for flame graphs
- `perf` for Linux profiling
- `cargo-flamegraph` for easy integration
- `criterion` for benchmarking

**Optimization Techniques**:

- Avoid unnecessary allocations
- Use `&str` instead of `String` when possible
- Use `Cow<str>` for conditional cloning
- Arena allocators for bulk allocations
- SIMD for data-parallel operations

**Compilation Optimization**:

- Link-time optimization (LTO)
- Codegen units for faster compilation
- Profile-guided optimization (PGO)

**Key Crates**:

- `criterion` - Benchmarking
- `flamegraph` - Flame graphs
- `perf-event` - Performance events

### 10. Security Best Practices (2024-2025)

**Secure String Handling**:

- `zeroize` for sensitive data
- `secrecy` for secret types
- Avoid logging sensitive data

**Input Validation**:

- `validator` crate for validation
- `regex` for pattern matching
- Type-driven validation

**Cryptography**:

- `ring` for cryptographic operations
- `rustls` for TLS
- `argon2` for password hashing

**Dependency Security**:

- `cargo-audit` for vulnerability scanning
- `cargo-deny` for policy enforcement
- Regular updates

**Key Crates**:

- `zeroize` - Secure memory handling
- `secrecy` - Secret types
- `ring` - Cryptography
- `rustls` - TLS
- `argon2` - Password hashing
- `validator` - Input validation

## Existing Project Analysis

### Automation Tool Structure

The automation tool demonstrates:

- **Modular architecture** with clear separation of concerns
- **CLI command dispatch** system with subcommands
- **Error handling** with custom error types
- **Testing infrastructure** including snapshot testing
- **Async/await** patterns with tokio
- **Structured logging** and observability
- **Configuration management** and standards enforcement

### Key Modules to Reference

- `src/cli/` - CLI command routing and parsing
- `src/commands/` - Command implementations
- `src/testing/` - Testing utilities and snapshot testing
- `src/document_management/` - Document lifecycle management
- `src/governance/` - Standards and compliance
- `src/standards/` - Standards validation and enforcement

## Recommendations for Spec

### 1. Expand CLI-Specific Content

The spec should include:

- Clap v4 derive macro patterns
- Shell completion generation
- Interactive prompt patterns
- Configuration management
- Output formatting and colors
- Progress indicators

### 2. Integrate with Existing Steering

The spec should reference and potentially update:

- `.kiro/steering/rust-code-quality.md` (if exists, or create)
- `.kiro/steering/testing-strategies.md` (add Rust section)
- `.kiro/steering/architecture-patterns.md` (add Rust patterns)
- `.kiro/steering/security-compliance.md` (add Rust security)

### 3. Leverage Automation Tool Examples

Use real examples from automation tool:

- CLI command dispatch patterns
- Error handling with thiserror
- Async patterns with tokio
- Testing with snapshot testing
- Standards validation

### 4. Focus on Modern Rust (2024 Edition)

- Async functions in traits (stable in 2024)
- Latest crate versions
- Modern error handling patterns
- Current best practices

### 5. Populate Existing Folders

Rather than creating new folders, populate existing workspace folders:

- `best-practices/rust/` - New folder for Rust-specific practices
- `style-guides/rust.md` - Already exists, may need expansion
- `knowledge-base/rust/` - New folder for technical deep dives
- `architecture-patterns/rust/` - New folder for patterns
- `testing/rust/` - New folder for testing strategies
- `operations/rust/` - New folder for build/release
- `checklists/rust-*.md` - New files for checklists
- `boilerplates/rust-*/` - New folders for starter projects
- `projects/rust-*/` - New folders for sample projects
- `templates/rust/` - New folder for code templates
- `filesystem-structure/rust/` - New folder for project layouts
- `logging-and-observability/rust/` - New folder for observability

## Conclusion

The Rust ecosystem has matured significantly. Modern best practices emphasize:

1. **Type safety** through Rust's type system
2. **Error handling** with Result/Option and context
3. **Async/await** with tokio for concurrent operations
4. **Trait-based design** for polymorphism
5. **Testing** with unit, integration, property-based, and snapshot tests
6. **Observability** with structured logging and tracing
7. **CLI patterns** with clap, configuration, and interactive prompts
8. **Security** through memory safety and secure libraries

The automation tool already demonstrates many of these patterns and can serve as a reference implementation.
