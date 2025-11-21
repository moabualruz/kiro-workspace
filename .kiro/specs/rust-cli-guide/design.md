# Design Document: Rust CLI Best Practices and Architecture Guide

## Overview

This design document outlines comprehensive Rust programming standards and CLI best practices. The deliverable populates workspace-level folders with Rust-specific content organized by domain. Each folder receives complete, production-ready documentation, code examples, boilerplates, and sample projects. The architecture emphasizes practical patterns with clear guidance on when to apply each approach, with special attention to CLI applications and modern architectural paradigms.

## Architecture

The guide populates 12 workspace-level folders with Rust-specific content:

```
best-practices/rust/                    # Rust-specific best practices
boilerplates/rust-*/                    # Rust boilerplate projects
checklists/rust-*.md                    # Rust checklists
knowledge-base/rust/                    # Rust technical knowledge
operations/rust/                        # Rust build and release
projects/rust-*/                        # Rust sample projects
style-guides/rust.md                    # Rust style guide
templates/rust/                         # Rust code templates
architecture-patterns/rust/             # Rust architecture patterns
filesystem-structure/rust/              # Rust project organization
logging-and-observability/rust/         # Rust observability
testing/rust/                           # Rust testing strategies
.kiro/steering/rust-*.md                # Steering documents
```

## Components and Interfaces

### 1. Best Practices Component

**Location**: `best-practices/rust/`

**Purpose**: Provide idiomatic Rust patterns and recommendations

**Subcomponents**:

- `README.md` - Overview and navigation
- `ownership-and-borrowing.md` - Memory management patterns, Cow<T>, and borrowing strategies
- `error-handling.md` - Result/Option patterns, thiserror for libraries, anyhow for applications
- `pattern-matching.md` - Exhaustive matching, guards, destructuring, if-let/while-let
- `generics-and-traits.md` - Generic programming, trait bounds, associated types, monomorphization
- `lifetimes.md` - Lifetime management, elision rules, and async lifetime patterns
- `trait-based-design.md` - Polymorphism without inheritance, trait objects vs generics
- `functional-programming.md` - Iterators, closures, composition, and functional patterns
- `modular-design.md` - Code organization, module visibility, and dependency management
- `async-concurrency.md` - Tokio patterns, tokio::join!, tokio::select!, Arc<RwLock<T>>
- `performance-optimization.md` - Profiling with flamegraph, allocation patterns, SIMD
- `security.md` - Secure string handling with zeroize, input validation, cryptography
- `cli-design.md` - Command-line interface patterns and architecture
- `cli-argument-parsing.md` - Clap v4 derive macros, subcommands, shell completion
- `cli-output-formatting.md` - Colored output, progress bars, JSON/YAML formatting
- `cli-error-messages.md` - User-friendly error handling, exit codes, context
- `cli-interactive.md` - Interactive prompts with dialoguer/inquire, REPL with rustyline
- `cli-configuration.md` - Configuration management, environment variables, config files

**Interface**: Markdown documents with code examples, anti-patterns, and real-world scenarios from automation tool

### 2. Knowledge Base Component

**Location**: `knowledge-base/rust/`

**Purpose**: Deep technical explanations of Rust concepts

**Subcomponents**:

- `README.md` - Overview and navigation
- `traits/` - Trait system, trait objects, blanket implementations
  - `trait-system.md`
  - `trait-objects.md`
  - `blanket-implementations.md`
  - `advanced-trait-patterns.md`
- `generics/` - Generic programming, monomorphization, specialization
  - `generic-programming.md`
  - `monomorphization.md`
  - `specialization.md`
  - `generic-constraints.md`
- `pattern-matching/` - Pattern syntax, guards, exhaustiveness
  - `pattern-syntax.md`
  - `guards-and-conditions.md`
  - `exhaustiveness-checking.md`
- `async-rust/` - Futures, executors, async runtimes
  - `futures-and-async.md`
  - `executors-and-runtimes.md`
  - `async-patterns.md`
  - `concurrency-primitives.md`
- `memory-model/` - Ownership, borrowing, lifetimes, drop
  - `ownership-system.md`
  - `borrowing-rules.md`
  - `lifetime-system.md`
  - `drop-and-cleanup.md`
- `oop-vs-traits/` - Comparison of OOP patterns vs Rust idioms
  - `oop-patterns-in-rust.md`
  - `trait-based-polymorphism.md`
  - `when-to-use-each.md`
- `inheritance-patterns/` - Trait composition replacing inheritance
  - `composition-over-inheritance.md`
  - `trait-composition.md`
  - `mixin-patterns.md`
- `macros/` - Procedural and declarative macros
  - `declarative-macros.md`
  - `procedural-macros.md`
  - `derive-macros.md`
  - `macro-patterns.md`
- `unsafe-rust/` - Unsafe code, FFI, and safety contracts
  - `unsafe-code.md`
  - `ffi-and-bindings.md`
  - `safety-contracts.md`
  - `when-to-use-unsafe.md`
- `cli-specific/` - CLI-specific Rust patterns
  - `cli-architecture.md`
  - `command-dispatch.md`
  - `configuration-management.md`
  - `shell-integration.md`

**Interface**: Detailed technical articles with diagrams and examples

### 3. Architecture Patterns Component

**Location**: `architecture-patterns/rust/`

**Purpose**: Design patterns and architectural approaches

**Subcomponents**:

- `README.md` - Overview and navigation
- `trait-based-polymorphism.md` - Trait-based design patterns
- `event-driven-architecture.md` - Event systems and pub/sub
- `plugin-architecture.md` - Dynamic loading and extensibility
- `ecs-patterns.md` - Entity-component-system design
- `domain-driven-design.md` - DDD in Rust
- `modular-composition.md` - Layered and modular architectures
- `dependency-inversion.md` - Inversion of control patterns
- `command-bus.md` - Command pattern and command buses
- `state-machines.md` - State machine patterns
- `cli-architecture-patterns.md` - CLI-specific architectural patterns
- `microservice-patterns.md` - Microservice CLI workers

**Interface**: Pattern descriptions with implementation examples

### 4. Boilerplates Component

**Location**: `boilerplates/rust-*/`

**Purpose**: Ready-to-use starter projects

**Subcomponents**:

- `rust-simple-cli/` - Minimal CLI with argument parsing
- `rust-complex-cli/` - Modular CLI with plugins
- `rust-library/` - Library crate with public API
- `rust-workspace/` - Multi-crate workspace
- `rust-event-driven/` - Event-driven application
- `rust-plugin-system/` - Plugin architecture
- `rust-ecs-application/` - ECS-based application
- `rust-cli-with-config/` - CLI with configuration management
- `rust-async-cli/` - Async/concurrent CLI

**Interface**: Complete Cargo projects with Cargo.toml, src/, examples/, and tests/

### 5. Projects Component

**Location**: `projects/rust-*/`

**Purpose**: Complete working sample applications

**Subcomponents**:

- `rust-trait-polymorphism-demo/` - Trait-based design showcase
- `rust-event-driven-demo/` - Event bus and handlers
- `rust-plugin-loader-demo/` - Dynamic plugin loading
- `rust-layered-architecture-demo/` - Modular layered design
- `rust-ecs-demo/` - Entity-component-system
- `rust-microservice-worker-demo/` - Async microservice CLI
- `rust-ddd-demo/` - Domain-driven design example
- `rust-cli-tool-demo/` - Full-featured CLI tool

**Interface**: Full working applications with tests, documentation, and examples

### 6. Style Guides Component

**Location**: `style-guides/rust.md`

**Purpose**: Naming conventions and organization standards

**Subcomponents** (sections within rust.md):

- Naming conventions - Module, function, type, constant naming
- Module organization - Module hierarchy and visibility
- Trait design rules - Trait naming and API design
- Dependency boundaries - Managing dependencies
- Public API guidelines - Stable API design
- CLI-specific conventions - Command, flag, and argument naming
- Documentation standards - Doc comments and examples

**Interface**: Comprehensive style guide with examples and rationale

### 7. Templates Component

**Location**: `templates/rust/`

**Purpose**: Reusable code templates

**Subcomponents**:

- `cli-command.rs` - Command implementation template
- `trait-implementation.rs` - Trait implementation template
- `error-type.rs` - Custom error type template
- `async-handler.rs` - Async function template
- `test-module.rs` - Test module template
- `plugin-interface.rs` - Plugin trait template
- `cli-app-main.rs` - CLI application main template
- `config-struct.rs` - Configuration struct template

**Interface**: Rust code templates with placeholders and comments

### 8. Filesystem Structure Component

**Location**: `filesystem-structure/rust/`

**Purpose**: Project organization recommendations

**Subcomponents**:

- `README.md` - Overview and navigation
- `small-project-layout.md` - Single-crate organization
- `large-project-layout.md` - Multi-crate workspace
- `test-organization.md` - Test folder structure
- `feature-flags.md` - Feature flag organization
- `internal-vs-external.md` - Module visibility patterns
- `cli-project-layout.md` - CLI-specific project structure
- `monorepo-layout.md` - Monorepo organization

**Interface**: Directory tree diagrams with explanations

### 9. Logging and Observability Component

**Location**: `logging-and-observability/rust/`

**Purpose**: Monitoring and debugging guidance

**Subcomponents**:

- `README.md` - Overview and navigation
- `structured-logging.md` - Structured log formatting with tracing/log crates
- `log-rotation.md` - Log file management
- `metrics-collection.md` - Metrics and aggregation
- `tracing.md` - Distributed tracing with OpenTelemetry
- `debugging-workflows.md` - Debugging techniques and tools
- `profiling.md` - Performance profiling with flamegraph and perf
- `cli-logging.md` - CLI-specific logging patterns
- `observability-setup.md` - End-to-end observability setup

**Interface**: Implementation guides with code examples

### 10. Testing Component

**Location**: `testing/rust/`

**Purpose**: Testing strategies and patterns

**Subcomponents**:

- `README.md` - Overview and navigation
- `unit-testing.md` - Unit test organization and patterns
- `integration-testing.md` - Integration test structure
- `snapshot-testing.md` - Snapshot testing patterns
- `property-based-testing.md` - Property-based testing with proptest
- `async-testing.md` - Testing async code
- `test-fixtures.md` - Test data and fixtures
- `dependency-isolation.md` - Testing without mocks
- `cli-testing.md` - CLI-specific testing patterns
- `test-organization.md` - Test folder structure and best practices

**Interface**: Testing guides with examples

### 11. Operations Component

**Location**: `operations/rust/`

**Purpose**: Build, release, and deployment

**Subcomponents**:

- `README.md` - Overview and navigation
- `build-configuration.md` - Cargo.toml and build settings
- `cross-compilation.md` - Building for multiple platforms
- `ci-cd-pipelines.md` - GitHub Actions, GitLab CI
- `versioning-strategies.md` - Semantic versioning
- `packaging-distribution.md` - Creating installers and packages
- `release-automation.md` - Automated release workflows
- `cli-distribution.md` - Distributing CLI tools

**Interface**: Configuration examples and automation scripts

### 12. Checklists Component

**Location**: `checklists/rust-*.md`

**Purpose**: Quality assurance and compliance

**Subcomponents**:

- `rust-release-checklist.md` - Pre-release verification
- `rust-security-checklist.md` - Security review items
- `rust-performance-checklist.md` - Performance optimization
- `rust-pre-publish-checklist.md` - crates.io publishing
- `rust-static-analysis-checklist.md` - Code quality tools
- `rust-cli-checklist.md` - CLI-specific quality checks

**Interface**: Markdown checklists with explanations

## Data Models

### Document Structure

All markdown documents follow a consistent structure:

```markdown
# Title

## Overview
[Brief introduction]

## Key Concepts
[Terminology and definitions]

## Patterns and Examples
[Code examples with explanations]

## Best Practices
[Recommendations and guidelines]

## Common Pitfalls
[Anti-patterns and mistakes]

## Related Topics
[Links to related documents]
```

### Code Example Format

All code examples include:

- Language identifier (rust)
- Clear comments explaining intent
- Realistic, production-ready patterns
- Both correct and incorrect examples (marked)
- Output or expected behavior

### Boilerplate Structure

All boilerplates include:

- `Cargo.toml` with dependencies
- `src/main.rs` or `src/lib.rs`
- `src/` module structure
- `examples/` directory with usage examples
- `tests/` directory with test examples
- `README.md` with setup instructions

### Sample Project Structure

All sample projects include:

- Complete working implementation
- Unit and integration tests
- Documentation comments
- Example usage
- Performance considerations
- Security considerations

## Error Handling

### Documentation Errors

- Missing or incomplete sections → Add placeholder with TODO
- Broken code examples → Provide corrected version
- Outdated patterns → Update with current best practices
- Unclear explanations → Provide additional examples

### Code Example Errors

- Compilation errors → Fix and verify compilation
- Logic errors → Correct and explain the fix
- Performance issues → Optimize and document trade-offs
- Security issues → Fix and explain vulnerability

### Boilerplate Errors

- Missing dependencies → Add to Cargo.toml
- Incorrect module structure → Reorganize
- Compilation failures → Fix and test
- Missing documentation → Add README and comments

## Testing Strategy

### Unit Testing

- Test each documentation section independently
- Verify code examples compile and run correctly
- Test boilerplate projects build without errors
- Verify sample projects execute successfully

### Integration Testing

- Test cross-references between documents
- Verify boilerplate projects integrate with examples
- Test sample projects with different configurations
- Verify all links are valid

### Documentation Testing

- Verify all code examples are syntactically correct
- Ensure all examples follow style guidelines
- Check that all examples are complete and runnable
- Validate that all examples demonstrate intended patterns

### Property-Based Testing

- Generate random code variations to test boilerplate flexibility
- Test that sample projects handle edge cases
- Verify that patterns work with different configurations

## Competitive Differentiation

This guide differentiates through:

1. **Practical Focus**: Emphasis on CLI applications with real-world examples
2. **Modern Patterns**: Coverage of trait-based design, event-driven, ECS, and plugin architectures
3. **Rust Idioms**: Clear guidance on when Rust idioms provide superior solutions to OOP patterns
4. **Complete Examples**: Working sample projects demonstrating each architectural style
5. **Production Ready**: All examples and boilerplates are production-quality code
6. **Comprehensive**: Covers full spectrum from basics to advanced patterns
7. **Automation Tool Integration**: Examples drawn from real automation tool codebase

## Security Considerations

- All code examples follow security best practices
- Sensitive data handling is demonstrated correctly
- Input validation patterns are shown
- Cryptographic usage is correct and safe
- No hardcoded secrets in examples
- Security checklists included

## Performance Considerations

- All examples demonstrate efficient patterns
- Allocation patterns are optimized
- Async/await usage is correct
- No unnecessary cloning or copying
- Performance trade-offs are explained
- Profiling guidance is provided

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Code Examples Compile

*For any* code example in the guide, running `rustc` or `cargo build` on the example SHALL produce a successful compilation with no errors.

**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4, 2.5, 3.1, 3.2, 3.3, 3.4, 3.5**

### Property 2: Boilerplate Projects Build

*For any* boilerplate project, running `cargo build --release` SHALL produce a successful build with no errors or warnings.

**Validates: Requirements 16.1, 16.2, 16.3, 16.4, 16.5**

### Property 3: Sample Projects Execute

*For any* sample project, running the compiled binary with example inputs SHALL execute successfully and produce expected output.

**Validates: Requirements 17.1, 17.2, 17.3, 17.4, 17.5**

### Property 4: Documentation Links Valid

*For any* cross-reference in the documentation, the referenced file SHALL exist and contain the referenced section.

**Validates: Requirements 1.1, 2.1, 3.1, 4.1, 5.1, 6.1, 7.1, 8.1, 9.1, 10.1, 11.1, 12.1, 13.1, 14.1, 15.1**

### Property 5: Style Consistency

*For any* code example in the guide, the code SHALL follow the style guidelines defined in the style-guides component.

**Validates: Requirements 18.1, 18.2, 18.3, 18.4, 18.5**

### Property 6: Tests Pass

*For any* sample project or boilerplate, running `cargo test` SHALL execute all tests successfully with no failures.

**Validates: Requirements 11.1, 11.2, 11.3, 11.4, 11.5**

### Property 7: Documentation Complete

*For any* documented pattern, the documentation SHALL include overview, key concepts, examples, best practices, and common pitfalls.

**Validates: Requirements 1.1, 2.1, 3.1, 4.1, 5.1, 6.1, 7.1, 8.1, 9.1, 10.1, 12.1, 13.1, 14.1, 15.1**

### Property 8: Checklist Completeness

*For any* checklist, all items SHALL be actionable and verifiable with clear success criteria.

**Validates: Requirements 20.1, 20.2, 20.3, 20.4, 20.5**

### Property 9: Steering Document Integration

*For any* steering document created or updated, it SHALL be properly linked from existing workspace steering files and reference relevant guide sections.

**Validates: Requirements 21.1, 21.2, 21.3, 21.4, 21.5**

### 13. Steering Documents Component

**Location**: `.kiro/steering/`

**Purpose**: Integrate Rust best practices into workspace AI guidance

**Subcomponents** (new or updates):

- `rust-code-quality.md` - Rust-specific code quality standards and clippy configuration
- `rust-cli-patterns.md` - CLI-specific patterns with clap, configuration, and output formatting
- Updates to existing steering files:
  - `.kiro/steering/architecture-patterns.md` - Add Rust-specific patterns section
  - `.kiro/steering/testing-strategies.md` - Add Rust testing guidance section
  - `.kiro/steering/security-compliance.md` - Add Rust security patterns section
  - `.kiro/steering/observability.md` - Add Rust observability patterns section

**Interface**: Markdown steering documents following workspace conventions with:

- Front-matter for inclusion rules
- Cross-references to guide sections
- Practical examples from automation tool
- Links to boilerplates and templates
- Integration with existing steering

## Steering Document Structure

Each steering document follows this pattern:

```markdown
---
inclusion: always  # or fileMatch with pattern
---

# Title

## Overview
[Brief introduction and purpose]

## Key Principles
[Core principles for this domain]

## When to Apply
[Scenarios and decision criteria]

## Implementation Patterns
[Concrete patterns with examples]

## Related Resources
[Links to guide sections, boilerplates, templates]

## Quick Reference
[Summary table or checklist]
```

## Updates to Existing Generic Documents

The following existing documents need Rust-specific sections or links added:

### Architecture Patterns Steering

- Add "Rust-Specific Patterns" section linking to:
  - Trait-based polymorphism patterns
  - Event-driven with tokio channels
  - Plugin architecture with libloading
  - ECS patterns with bevy_ecs
  - DDD in Rust with type-driven modeling

### Testing Strategies Steering

- Add "Rust Testing" section covering:
  - Unit testing with #[test] and #[tokio::test]
  - Property-based testing with proptest
  - Snapshot testing with insta
  - Integration testing patterns
  - Async test patterns

### Security Compliance Steering

- Add "Rust Security" section covering:
  - Secure string handling with zeroize
  - Input validation patterns
  - Cryptography with ring/rustls
  - Dependency security with cargo-audit
  - Memory safety guarantees

### Observability Steering

- Add "Rust Observability" section covering:
  - Structured logging with tracing
  - Metrics with prometheus client
  - Distributed tracing with OpenTelemetry
  - Debugging with tokio-console
  - Performance profiling with flamegraph

### Best Practices Architecture Documents

- `ddd-tactical-patterns.md` - Add Rust DDD section with type-driven modeling
- `hexagonal-architecture.md` - Add Rust hexagonal patterns
- `cqrs-event-driven.md` - Add Rust event-driven with tokio
- `offline-first.md` - Add Rust offline-first patterns

### Best Practices Testing Documents

- `testing-strategy.md` - Add Rust testing pyramid section
- `offline-first-testing.md` - Add Rust offline testing patterns

## Related Documentation

- **Specification-Driven Development**: [.kiro/steering/specification-driven-development.md](../../.kiro/steering/specification-driven-development.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](../../.kiro/steering/testing-strategies.md)
- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](../../.kiro/steering/architecture-patterns.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](../../.kiro/steering/security-compliance.md)
