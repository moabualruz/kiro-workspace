# Technology Standards

## Core Technology Stack

### Development Environment
- **VS Code + Kiro IDE**: Primary development environment with integrated AI assistance
- **Language Toolchains**: Use latest stable versions with appropriate linting and formatting tools
- **Cross-platform Support**: Windows-first with consideration for Linux/macOS compatibility
- **Git**: Version control with conventional commit messages and branch protection

### Configuration Languages
- **YAML**: Human-readable configuration files and specifications
- **JSON**: Programmatic configuration and data exchange
- **Language-Specific**: Use standard configuration formats for each language (TOML, package.json, etc.)

## Architecture Standards

### Module Organization
- **Domain-Driven Structure**: Organize code by business domains, not technical layers
- **Public API Design**: Clean, minimal public interfaces with comprehensive documentation
- **Error Handling**: Use language-native error handling patterns with explicit error types
- **Async Patterns**: Use language-appropriate async patterns for non-blocking operations

### Configuration Management
- **Hierarchical Configuration**: Runtime → Project → User → Defaults priority
- **Schema Validation**: Validate configuration files against schemas
- **Hot Reload**: Support configuration changes without application restart where possible
- **Environment Variables**: Secure handling of secrets and deployment-specific values

### Testing Strategy
- **Testing Pyramid**: Unit tests (70%), Integration tests (20%), E2E tests (10%)
- **Property-Based Testing**: Use appropriate libraries for deterministic operations
- **Mocking**: Minimal mocking with dependency injection for testability
- **Coverage**: Minimum 80% unit test coverage, 60% integration test coverage

## Quality Assurance

### Code Quality Standards
- **Zero Warnings**: All code must compile and lint without warnings
- **Type Safety**: Leverage language type systems for compile-time correctness
- **Memory Safety**: Use safe patterns, justify any unsafe operations
- **Performance**: Profile critical paths, optimize for common use cases

### Security Standards
- **Input Validation**: Validate all external inputs at system boundaries
- **Secrets Management**: Never hardcode secrets, use environment variables or secret management tools
- **Dependency Scanning**: Regular security audits of dependencies across all languages
- **Least Privilege**: Minimal permissions for file system and network access

### Documentation Standards
- **API Documentation**: Comprehensive documentation for all public APIs using language-native tools
- **Usage Examples**: Practical examples in documentation and tests
- **Architecture Documentation**: High-level system design and decision rationale
- **Troubleshooting Guides**: Common issues and resolution steps

## Development Workflow

### Version Control
- **Conventional Commits**: Structured commit messages for automated changelog generation
- **Branch Protection**: Require PR reviews and CI checks before merge
- **Semantic Versioning**: Follow semver for all releases and API changes
- **Release Automation**: Automated releases with changelog generation

### Continuous Integration
- **Build Verification**: All platforms and configurations must build successfully
- **Test Execution**: Comprehensive test suite with coverage reporting
- **Code Quality**: Formatting, linting, and security checks for all languages
- **Documentation**: Ensure documentation builds and examples work

### Performance Monitoring
- **Benchmarking**: Regular performance benchmarks for critical operations
- **Profiling**: CPU and memory profiling for optimization opportunities
- **Metrics Collection**: Runtime metrics for performance monitoring
- **Regression Detection**: Automated detection of performance regressions

## Language Support

### Multi-Language Strategy
- **Language Idioms First**: Follow language-specific conventions and best practices
- **Consistent Patterns**: Apply workspace patterns while respecting language idioms
- **Toolchain Integration**: Use standard language tools (formatters, linters, test runners)
- **Cross-Language Standards**: Maintain consistent quality and security standards across languages

### Common Development Commands
Each language should support these conceptual operations:
- **Build**: Compile/prepare code for execution
- **Test**: Run automated test suites
- **Format**: Apply consistent code formatting
- **Lint**: Check code quality and style
- **Documentation**: Generate API documentation

## Platform Considerations

### Windows Development
- **Shell Support**: CMD and PowerShell compatibility
- **Path Handling**: Windows-specific path separators and conventions
- **File System**: NTFS permissions and Windows-specific file operations
- **Terminal**: Windows Terminal and legacy console support

### Cross-Platform Compatibility
- **Conditional Logic**: Use platform-specific code where necessary
- **Path Abstraction**: Use language-appropriate path handling libraries
- **Environment Variables**: Platform-agnostic environment variable handling
- **Process Management**: Cross-platform process spawning and management

## Conditional Loading

**When to Load Additional Guidance:**
- **Language-Specific Work**: Load language-specific detailed steering when working with that language
- **Architecture Decisions**: Load architecture and configuration-driven guidance when designing systems
- **Quality Issues**: Load quality and security guidance when reviewing code or fixing issues
- **Operations Tasks**: Load operations and observability guidance when deploying or monitoring

## See Also

### Core Steering
- **[Product Overview](./product.md)** - Workspace vision and development principles
- **[Project Structure](./structure.md)** - Workspace organization and architectural patterns

### Detailed Steering (Load Conditionally)
- **[Language Steering](../detailed-steering/language-steering.md)** - Language-specific conventions and idioms
- **[Quality Standards](../detailed-steering/quality-standards.md)** - Comprehensive code quality and testing standards
- **[Security and Compliance](../detailed-steering/security-compliance.md)** - Security practices and compliance requirements
- **[Operations](../detailed-steering/operations.md)** - Command execution, logging, and maintenance procedures
- **[Architecture Standards](../detailed-steering/architecture-standards.md)** - System design and module organization
- **[Configuration-Driven Architecture](../detailed-steering/configuration-driven-architecture.md)** - Extensible system patterns
- **[Observability](../detailed-steering/observability.md)** - Logging, metrics, and tracing standards

### Language-Specific Standards (Load When Working With Language)
- **[Rust Standards](../detailed-steering/rust-code-quality.md)** - Rust-specific implementation guidance
- **[TypeScript Standards](../detailed-steering/typescript-standards.md)** - TypeScript-specific implementation guidance
- **[Python Standards](../detailed-steering/python-standards.md)** - Python-specific implementation guidance
- **[Go Standards](../detailed-steering/go-standards.md)** - Go-specific implementation guidance
- **[Java Standards](../detailed-steering/java-standards.md)** - Java-specific implementation guidance

---

*This document defines language-agnostic technology standards. For language-specific guidance, see the detailed steering documents.*