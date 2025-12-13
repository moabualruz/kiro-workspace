# Workspace Steering Index

**Purpose**: Central index of all workspace steering documents and guidance

## Quick Navigation

**Core Principles**: [Workspace Governance](./workspace-governance.md) (project isolation, spec-driven execution), [Architecture Standards](./architecture-standards.md) (module organization, code generation), [Quality Standards](./quality-standards.md) (code quality, testing, zero warnings), [Specification Process](./specification-process.md) (spec-driven development methodology)

**Configuration-Driven Architecture**: [Configuration-Driven Architecture](./configuration-driven-architecture.md) ⭐ START HERE (core principles, implementation checklist, patterns), [LSP-First Architecture](./lsp-first-architecture.md) (LSP provider priority for RiceCoder)

**Language and Code Quality**: [Language Steering](./language-steering.md) (language-specific conventions), [Rust Code Quality](./rust-code-quality.md) (Rust standards), [Rust Module Organization](./rust-module-organization.md) (module patterns), [Rust Memory Safety](./rust-memory-safety.md) (memory safety), [Rust CLI Patterns](./rust-cli-patterns.md) (CLI applications), [TypeScript Standards](./typescript-standards.md) (TypeScript/JavaScript), [Python Standards](./python-standards.md) (Python development), [Go Standards](./go-standards.md) (Go development), [Java Standards](./java-standards.md) (Java/Spring Boot), [Code Review Standards](./code-review-standards.md) (review criteria)

**Architecture and Design**: [Agent Architecture](./agent-architecture.md) (agent design for ricecoder), [Templates and Boilerplates](./templates-boilerplates.md) (project templates), [White-Labeling Standards](./white-labeling-standards.md) (multi-tenant branding)

**Operations and Maintenance**: [Operations](./operations.md) (command execution, logging), [Observability](./observability.md) (logging, metrics, tracing), [Security and Compliance](./security-compliance.md) (security practices), [Validation Guide](./validation-guide.md) (documentation link validation), [Update Guide](./update-guide.md) (cross-reference updates)

**RiceCoder Specific**: [RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md) (wiki maintenance), [RiceCoder Reuse](./ricecoder-reuse.md) (code reuse patterns)

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix for isolation and clarity

- **Specs**: `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*` (project-specific features)
- **Detailed-Steering**: `ricecoder-*.md`, `opencode-*.md` (project-specific guidance)

**Generic Resources**: No prefix for workspace-wide guidance

- **Specs**: `.kiro/specs/workspace-*`, `.kiro/specs/steering-*` (workspace improvements)
- **Detailed-Steering**: `architecture-standards.md`, `quality-standards.md` (workspace-wide standards)

**Specification Process**: Always load [specification-process](./specification-process.md) when doing any speccing work

## By Use Case

**Starting New Feature**: [Specification Process](./specification-process.md) → [Workspace Governance](./workspace-governance.md) → [Architecture Standards](./architecture-standards.md) → If multi-language: [Configuration-Driven Architecture](./configuration-driven-architecture.md)

**Implementing Configuration-Driven Features**: [Configuration-Driven Architecture](./configuration-driven-architecture.md) → [LSP-First Architecture](./lsp-first-architecture.md) (if RiceCoder) → Review design docs → Follow implementation checklist

**Code Review**: [Code Review Standards](./code-review-standards.md) → [Language Steering](./language-steering.md) → [Rust Code Quality](./rust-code-quality.md) → [Security and Compliance](./security-compliance.md)

**Maintaining Documentation**: [RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md) → [Validation Guide](./validation-guide.md) → [Update Guide](./update-guide.md)

**Operations and Deployment**: [Operations](./operations.md) → [Observability](./observability.md) → [Security and Compliance](./security-compliance.md)

## Key Principles Summary

1. **Configuration-Driven First**: All language-specific and customizable behavior in configuration files, not hardcoded. Documents: [Configuration-Driven Architecture](./configuration-driven-architecture.md), [LSP-First Architecture](./lsp-first-architecture.md)

2. **Project Isolation**: Each project in `/projects/` completely independent with own codebase, specs, standards. Document: [Workspace Governance](./workspace-governance.md)

3. **Spec-Driven Development**: Always work from specs when available. Read phases in order: discovery → requirements → design → tasks. Document: [Specification Process](./specification-process.md)

4. **Zero Warnings**: All code must compile/lint without warnings. Warnings indicate potential bugs. Documents: [Quality Standards](./quality-standards.md), [Rust Code Quality](./rust-code-quality.md)

5. **Language Idioms First**: Follow language-specific conventions and idioms before workspace preferences. Document: [Language Steering](./language-steering.md)

## Document Relationships

```text
Workspace Governance
├── Architecture Standards
│   ├── Configuration-Driven Architecture
│   ├── LSP-First Architecture (RiceCoder)
│   ├── Agent Architecture (RiceCoder)
│   └── Templates and Boilerplates
├── Specification Process
├── Quality Standards
│   ├── Language Steering
│   ├── Rust Code Quality/Memory Safety/Module Organization/CLI Patterns
│   ├── TypeScript Standards
│   ├── Python Standards
│   ├── Go Standards
│   ├── Java Standards
│   └── Code Review Standards
├── Operations
│   ├── Observability
│   ├── Security and Compliance
│   ├── Update Guide
│   └── Validation Guide
├── White-Labeling Standards
└── RiceCoder Specific
    ├── RiceCoder Wiki Documentation
    └── RiceCoder Reuse
```

## How to Use This Index

**New Team Members**: [Workspace Governance](./workspace-governance.md) → [Architecture Standards](./architecture-standards.md) → Language-specific steering → [Quality Standards](./quality-standards.md) → [Specification Process](./specification-process.md)

**Feature Implementation**: [Specification Process](./specification-process.md) → If multi-language: [Configuration-Driven Architecture](./configuration-driven-architecture.md) → Feature design docs → Implementation checklist

**Code Review**: [Code Review Standards](./code-review-standards.md) → Language-specific standards → [Quality Standards](./quality-standards.md) → [Security and Compliance](./security-compliance.md)

**Operations**: [Operations](./operations.md) → [Observability](./observability.md) → [Security and Compliance](./security-compliance.md)

## Document Status

All documents: Active | Last Updated: Dec 4, 2025 | Applies To: All projects (unless specified: ricecoder features, Rust projects, ricecoder, multi-tenant systems, documentation)

*Last updated: December 4, 2025 | Status: Active | Maintained by: Workspace Governance Team*
