# Design Patterns and Guidelines

## Architecture Patterns
- **Layered Architecture**: Clear separation between CLI, Application, and Core layers
- **Command Query Responsibility Segregation (CQRS)**: Separate command and query buses
- **Domain-Driven Design (DDD)**: Entities, value objects, services
- **Dependency Injection**: Constructor injection for testability
- **Repository Pattern**: Abstract data access
- **Observer Pattern**: Pub/Sub for event handling

## Async Programming
- **Tokio Runtime**: Use tokio for async operations
- **Async Traits**: Use `async-trait` crate for async trait methods
- **Futures**: Handle futures properly, avoid blocking operations
- **Streams**: Use for handling sequences of async operations

## Error Handling
- **Custom Error Types**: Use `thiserror` for library errors
- **Application Errors**: Use `anyhow` for application-level errors
- **Error Propagation**: Use `?` operator for clean error handling
- **Result Types**: Prefer `Result<T, E>` over panics
- **Error Context**: Add context to errors for better debugging

## CLI Design
- **Clap Derive**: Use derive macros for CLI parsing
- **Interactive Mode**: Support both interactive and programmatic usage
- **Progress Indicators**: Use `indicatif` for progress bars
- **Color Output**: Use `colored` for colored terminal output
- **Help Integration**: Comprehensive help and error messages

## File System Operations
- **Safe Paths**: Validate paths to prevent directory traversal
- **Atomic Operations**: Use temporary files for safe writes
- **Permissions**: Check permissions before operations
- **Cross-Platform**: Handle Windows/Unix path differences

## Testing Patterns
- **Unit Tests**: Test individual functions/structs
- **Integration Tests**: Test component interactions
- **Snapshot Tests**: Use `insta` for output verification
- **Property Tests**: Use `proptest` for complex logic
- **Mocking**: Use dependency injection for test doubles

## Performance Guidelines
- **Zero-Allocation**: Minimize allocations where possible
- **Async I/O**: Non-blocking file and network operations
- **Memory Pooling**: Reuse buffers where appropriate
- **Benchmarking**: Regular performance testing with `criterion`

## Security Practices
- **Input Validation**: Validate all user inputs
- **Path Traversal**: Prevent directory traversal attacks
- **Secrets Management**: Never hardcode secrets
- **HTTPS**: Use HTTPS for network requests
- **Unsafe Code**: Forbidden (lint level forbid)

## Code Quality
- **DRY Principle**: Don't Repeat Yourself
- **Single Responsibility**: Each module/function has one purpose
- **SOLID Principles**: Follow SOLID design principles
- **Documentation**: Document public APIs
- **Type Safety**: Leverage Rust's type system

## Project Structure Guidelines
- **Modular**: Clear module boundaries
- **Testable**: Dependency injection for mocking
- **Maintainable**: Clear separation of concerns
- **Extensible**: Plugin architecture where appropriate

## Versioning
- **Semantic Versioning**: Follow semver for releases
- **Breaking Changes**: Careful consideration of API changes
- **Deprecation**: Use deprecation warnings for old APIs

## Internationalization
- **UTF-8**: All text handling in UTF-8
- **Unicode Support**: Proper Unicode handling
- **Locale Independence**: Avoid locale-specific assumptions