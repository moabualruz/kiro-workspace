# Task 18 Research: Create Steering Documents

## Design Sections Reviewed

From design.md, the Steering Documents Component (section 13) specifies:

- **Location**: `.kiro/steering/`
- **Purpose**: Integrate Rust best practices into workspace AI guidance
- **New Documents**:
  - `rust-code-quality.md` - Rust-specific code quality standards and clippy configuration
  - `rust-cli-patterns.md` - CLI-specific patterns with clap, configuration, and output formatting
- **Updates to Existing Documents**:
  - `.kiro/steering/architecture-patterns.md` - Add Rust-specific patterns section
  - `.kiro/steering/testing-strategies.md` - Add Rust testing guidance section
  - `.kiro/steering/security-compliance.md` - Add Rust security patterns section
  - `.kiro/steering/observability.md` - Add Rust observability patterns section

## Requirements Reviewed

From requirements.md, Requirement 21 (Steering Documents and Workspace Integration):

1. **21.1**: WHEN creating new Rust projects THEN steering documents SHALL provide guidance on project structure, dependencies, and initial setup
2. **21.2**: WHEN reviewing code THEN steering documents SHALL reference relevant best practices and patterns from the guide
3. **21.3**: WHEN making architectural decisions THEN steering documents SHALL link to architecture patterns and design guidance
4. **21.4**: WHEN implementing features THEN steering documents SHALL reference appropriate testing and security patterns
5. **21.5**: WHEN integrating with existing steering THEN steering documents SHALL be linked from and reference existing workspace steering files

## Best Practices Researched

### Steering Document Structure

From workspace steering rules (specification-driven-development.md), steering documents should:

- Include front-matter for inclusion rules (`inclusion: always` or `fileMatch` with pattern)
- Cross-reference guide sections
- Provide practical examples
- Link to boilerplates and templates
- Integrate with existing steering

### Clippy Configuration and Code Quality

Key findings:

1. **Clippy Lints**: Rust's official linter with 600+ lints organized by categories
   - `pedantic`: Warns on code that could be more idiomatic
   - `nursery`: Experimental lints not yet stable
   - `restriction`: Lints that restrict certain patterns
   - `style`: Code style suggestions
   - `correctness`: Likely bugs
   - `performance`: Performance issues
   - `complexity`: Code complexity

2. **Configuration**: Via `clippy.toml` or `Cargo.toml` `[lints.clippy]` section
   - Can allow/deny specific lints
   - Can set lint levels (allow, warn, deny)
   - Can configure lint-specific options

3. **Best Practices**:
   - Use `#![deny(clippy::all)]` for strict checking
   - Use `#![warn(clippy::pedantic)]` for idiomatic code
   - Suppress specific lints with `#[allow(clippy::lint_name)]` when justified
   - Document why lints are suppressed

### CLI Pattern Guidance

Key findings from existing CLI documentation:

1. **Clap v4 Patterns**:
   - Derive macros for command definition
   - Subcommand hierarchies
   - Argument validation
   - Shell completion generation

2. **Configuration Management**:
   - Environment variables
   - Config files (TOML, YAML, JSON)
   - Command-line overrides
   - Precedence rules

3. **Output Formatting**:
   - Structured output (JSON, YAML)
   - Colored output with `colored` crate
   - Progress indicators with `indicatif`
   - Error messages with context

### Integration with Existing Steering

From workspace steering files:

1. **Architecture Patterns Steering** (architecture-patterns.md):
   - Already covers DDD, Hexagonal, CQRS, Microservices
   - Needs Rust-specific section linking to trait-based design, event-driven patterns, plugin architecture, ECS

2. **Testing Strategies Steering** (testing-strategies.md):
   - Already covers testing pyramid, unit/integration/E2E tests
   - Needs Rust-specific section for #[test], #[tokio::test], proptest, insta, async testing

3. **Security Compliance Steering** (security-compliance.md):
   - Already covers authentication, data protection, HIPAA, input validation
   - Needs Rust-specific section for zeroize, input validation, cryptography, cargo-audit

4. **Observability Steering** (observability.md):
   - Already covers logging, metrics, tracing, dashboards
   - Needs Rust-specific section for tracing crate, prometheus client, OpenTelemetry, tokio-console

## Recommended Approach

1. **Create two new steering documents**:
   - `rust-code-quality.md`: Clippy configuration, code quality standards, linting best practices
   - `rust-cli-patterns.md`: CLI design patterns, clap usage, configuration management, output formatting

2. **Update four existing steering documents**:
   - Add Rust-specific sections to architecture-patterns.md, testing-strategies.md, security-compliance.md, observability.md
   - Link to relevant guide sections (best-practices/rust/, architecture-patterns/rust/, testing/rust/, etc.)
   - Provide practical examples from automation tool codebase

3. **Follow workspace conventions**:
   - Use front-matter for inclusion rules
   - Cross-reference guide sections
   - Link to boilerplates and templates
   - Maintain consistency with existing steering documents

## Implementation Considerations

- Steering documents should be concise but comprehensive
- Examples should be practical and from real use cases
- Links should reference existing guide sections created in previous tasks
- Documents should guide both developers and AI assistants
- Integration with existing steering should be seamless

## Sources

- Clippy documentation: <https://doc.rust-lang.org/clippy/>
- Clap v4 documentation: <https://docs.rs/clap/latest/clap/>
- Workspace steering conventions: `.kiro/steering/` existing files
- Rust best practices: Created in tasks 1-17
