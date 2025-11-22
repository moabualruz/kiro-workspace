# Rust Project Filesystem Structure Guide

## Overview

This guide provides comprehensive recommendations for organizing Rust projects at different scales. Proper filesystem structure is crucial for maintainability, testability, and team collaboration. This guide covers everything from simple single-crate CLI tools to complex multi-crate workspaces.

## Key Principles

1. **Clarity**: Structure should be immediately understandable to new team members
2. **Scalability**: Organization should support growth without major refactoring
3. **Separation of Concerns**: Different responsibilities in different modules/crates
4. **Discoverability**: Related code should be easy to find
5. **Testability**: Structure should facilitate comprehensive testing
6. **Convention**: Follow Rust ecosystem conventions

## When to Use Each Pattern

### Small Project Layout
- **Use when**: Building a simple CLI tool, small library, or prototype
- **Characteristics**: Single crate, flat module structure, minimal dependencies
- **Team size**: 1-3 developers
- **See**: [small-project-layout.md](./small-project-layout.md)

### Large Project Layout
- **Use when**: Building complex applications, multiple related tools, or libraries
- **Characteristics**: Multi-crate workspace, clear module boundaries, shared dependencies
- **Team size**: 4+ developers
- **See**: [large-project-layout.md](./large-project-layout.md)

### CLI-Specific Layout
- **Use when**: Building command-line applications with multiple commands
- **Characteristics**: Command-based module organization, shared utilities, configuration management
- **Examples**: Package managers, build tools, system utilities
- **See**: [cli-project-layout.md](./cli-project-layout.md)

### Monorepo Layout
- **Use when**: Managing multiple related projects in a single repository
- **Characteristics**: Workspace with multiple crates, coordinated versioning, shared infrastructure
- **Examples**: Microservices, plugin systems, multi-platform applications
- **See**: [monorepo-layout.md](./monorepo-layout.md)

## Testing Organization

Comprehensive guide on organizing tests at different levels:

- **Unit Tests**: Co-located with source code
- **Integration Tests**: Separate tests/ directory
- **Test Fixtures**: Shared test data and utilities
- **Test Organization**: Logical grouping and naming

**See**: [test-organization.md](./test-organization.md)

## Feature Flags and Conditional Compilation

Organizing code with feature flags for optional functionality:

- **Feature Definition**: Cargo.toml configuration
- **Conditional Modules**: #[cfg(feature = "...")] usage
- **Platform-Specific Code**: #[cfg(target_os = "...")] patterns
- **Optional Dependencies**: Managing feature-gated crates

**See**: [feature-flags.md](./feature-flags.md)

## Module Visibility and API Design

Managing public vs private modules and designing stable APIs:

- **Public API Surface**: What to expose, what to hide
- **Re-exports**: Using pub use for convenience
- **Internal Modules**: Conventions and patterns
- **Stability**: Maintaining backward compatibility

**See**: [internal-vs-external.md](./internal-vs-external.md)

## Quick Reference

| Pattern | Scale | Crates | Complexity | Best For |
|---------|-------|--------|-----------|----------|
| Small | Single | 1 | Low | CLI tools, simple libraries |
| Large | Multi | 3-10 | Medium | Complex applications |
| CLI | Single/Multi | 1-3 | Medium | Command-line tools |
| Monorepo | Multi | 5+ | High | Microservices, plugin systems |

## Common Mistakes to Avoid

- ❌ **Flat structure for large projects**: Becomes unmaintainable quickly
- ❌ **Over-modularization**: Too many small crates adds complexity
- ❌ **Inconsistent naming**: Makes code hard to discover
- ❌ **Circular dependencies**: Indicates poor module boundaries
- ❌ **Mixing concerns**: Business logic mixed with infrastructure
- ❌ **Ignoring test organization**: Tests become hard to maintain

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **Architecture Patterns**: [architecture-patterns/rust/modular-composition.md](../../architecture-patterns/rust/modular-composition.md)
- **Testing**: [testing/rust/test-organization.md](../../testing/rust/test-organization.md)
- **Style Guide**: [style-guides/rust.md](../../style-guides/rust.md)

## Next Steps

1. Choose the appropriate layout for your project scale
2. Review the specific layout guide
3. Check test organization patterns
4. Consider feature flags if needed
5. Refer to module visibility guidelines for API design

