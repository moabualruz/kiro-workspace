# Workspace Steering Index

**Purpose**: Central index of all workspace steering documents and guidance

**Last Updated**: December 4, 2025

**Status**: Active

---

## Quick Navigation

### Core Principles

- **[Workspace Governance](./workspace-governance.md)** - Project isolation, spec-driven execution, explicit sharing
- **[Architecture Standards](./architecture-standards.md)** - Module organization, code generation, configuration
- **[Quality Standards](./quality-standards.md)** - Code quality, testing, zero warnings
- **[Specification Process](./specification-process.md)** - Spec-driven development methodology

### Configuration-Driven Architecture (NEW)

- **[Configuration-Driven Architecture](./configuration-driven-architecture.md)** ⭐ **START HERE**
  - Core principles and patterns
  - Implementation checklist
  - Best practices and anti-patterns
  - Common patterns and examples
  
- **[Configuration-Driven Research Findings](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md)** 📚 **RESEARCH**
  - Industry best practices
  - Google SRE findings
  - Tool recommendations
  - Risk mitigation strategies

### Language and Code Quality

- **[Language Steering](./language-steering.md)** - Language-specific conventions and idioms
- **[Rust Code Quality](./rust-code-quality.md)** - Rust-specific standards
- **[Rust Module Organization](./rust-module-organization.md)** - Rust module patterns
- **[Rust Memory Safety](./rust-memory-safety.md)** - Memory safety patterns
- **[Rust CLI Patterns](./rust-cli-patterns.md)** - CLI application patterns
- **[Code Review Standards](./code-review-standards.md)** - Review criteria and severity levels

### Architecture and Design

- **[Agent Architecture](./agent-architecture.md)** - Agent design patterns for ricecoder
- **[Templates and Boilerplates](./templates-boilerplates.md)** - Project templates and code generation
- **[White-Labeling Standards](./white-labeling-standards.md)** - Multi-tenant branding

### Operations and Maintenance

- **[Operations](./operations.md)** - Command execution, logging, maintenance
- **[Observability](./observability.md)** - Logging, metrics, tracing
- **[Security and Compliance](./security-compliance.md)** - Security practices and compliance
- **[Validation Guide](./validation-guide.md)** - Documentation link validation
- **[Update Guide](./update-guide.md)** - Cross-reference updates

### RiceCoder Specific

- **[RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md)** - Wiki maintenance and updates
- **[RiceCoder Reuse](./ricecoder-reuse.md)** - Code reuse patterns in ricecoder

---

## By Use Case

### Starting a New Feature

1. Read: [Specification Process](./specification-process.md)
2. Read: [Workspace Governance](./workspace-governance.md)
3. Read: [Architecture Standards](./architecture-standards.md)
4. If supporting multiple languages: Read [Configuration-Driven Architecture](./configuration-driven-architecture.md)

### Implementing Configuration-Driven Features

1. Start: [Configuration-Driven Architecture](./configuration-driven-architecture.md)
2. Research: [Configuration-Driven Research Findings](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md)
3. Design: Review feature design documents
4. Implement: Follow implementation checklist in steering

### Code Review

1. Check: [Code Review Standards](./code-review-standards.md)
2. Language-specific: [Language Steering](./language-steering.md)
3. Rust-specific: [Rust Code Quality](./rust-code-quality.md)
4. Security: [Security and Compliance](./security-compliance.md)

### Maintaining Documentation

1. Read: [RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md)
2. Validate: [Validation Guide](./validation-guide.md)
3. Update: [Update Guide](./update-guide.md)

### Operations and Deployment

1. Read: [Operations](./operations.md)
2. Monitor: [Observability](./observability.md)
3. Secure: [Security and Compliance](./security-compliance.md)

---

## By Topic

### Architecture

- [Architecture Standards](./architecture-standards.md) - General architecture patterns
- [Agent Architecture](./agent-architecture.md) - Agent design for ricecoder
- [Configuration-Driven Architecture](./configuration-driven-architecture.md) - Configuration patterns
- [Templates and Boilerplates](./templates-boilerplates.md) - Project structure

### Code Quality

- [Quality Standards](./quality-standards.md) - General quality standards
- [Rust Code Quality](./rust-code-quality.md) - Rust-specific quality
- [Code Review Standards](./code-review-standards.md) - Review criteria
- [Language Steering](./language-steering.md) - Language conventions

### Configuration and Customization

- [Configuration-Driven Architecture](./configuration-driven-architecture.md) - Configuration patterns
- [Configuration-Driven Research Findings](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md) - Research and best practices
- [White-Labeling Standards](./white-labeling-standards.md) - Multi-tenant customization

### Operations

- [Operations](./operations.md) - Command execution and logging
- [Observability](./observability.md) - Logging, metrics, tracing
- [Security and Compliance](./security-compliance.md) - Security practices

### Maintenance

- [Validation Guide](./validation-guide.md) - Link validation
- [Update Guide](./update-guide.md) - Cross-reference updates
- [RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md) - Wiki maintenance

---

## Key Principles Summary

### 1. Configuration-Driven First

All language-specific and customizable behavior is defined in configuration files, not hardcoded in code.

**Documents**: 
- [Configuration-Driven Architecture](./configuration-driven-architecture.md)
- [Configuration-Driven Research Findings](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md)

### 2. Project Isolation

Each project in `/projects/` is completely independent with its own codebase, specs, and standards.

**Document**: [Workspace Governance](./workspace-governance.md)

### 3. Spec-Driven Development

Always work from specs when available. Read phases in order: discovery → requirements → design → tasks.

**Document**: [Specification Process](./specification-process.md)

### 4. Zero Warnings

All code must compile/lint without warnings. Warnings indicate potential bugs.

**Documents**:
- [Quality Standards](./quality-standards.md)
- [Rust Code Quality](./rust-code-quality.md)

### 5. Language Idioms First

Follow language-specific conventions and idioms before workspace preferences.

**Document**: [Language Steering](./language-steering.md)

---

## New Steering Documents (December 4, 2025)

### Configuration-Driven Architecture

Two new steering documents were added to guide configuration-driven architecture implementation:

1. **[configuration-driven-architecture.md](./configuration-driven-architecture.md)**
   - Core principles and patterns
   - Architecture diagram
   - Implementation checklist
   - Best practices and anti-patterns
   - Common patterns with code examples
   - Testing strategies
   - Migration guide

2. **[CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md)**
   - Research findings from industry sources
   - Google SRE best practices
   - Configuration format recommendations
   - Schema validation guidance
   - Plugin architecture patterns
   - Risk mitigation strategies
   - Recommendations for ricecoder

**Why**: To support language-agnostic, configuration-driven architecture for ricecoder features (LSP, Completion, Refactoring)

**Applies To**: 
- ricecoder-lsp
- ricecoder-completion
- ricecoder-refactoring
- All future ricecoder features supporting multiple languages

---

## Document Relationships

```
Workspace Governance
├── Architecture Standards
│   ├── Configuration-Driven Architecture ⭐ NEW
│   │   └── Configuration-Driven Research Findings ⭐ NEW
│   ├── Agent Architecture
│   └── Templates and Boilerplates
├── Specification Process
├── Quality Standards
│   ├── Rust Code Quality
│   ├── Language Steering
│   └── Code Review Standards
├── Operations
│   ├── Observability
│   └── Security and Compliance
└── RiceCoder Specific
    ├── RiceCoder Wiki Documentation
    └── RiceCoder Reuse
```

---

## How to Use This Index

### For New Team Members

1. Start with [Workspace Governance](./workspace-governance.md)
2. Read [Architecture Standards](./architecture-standards.md)
3. Read language-specific steering ([Language Steering](./language-steering.md), [Rust Code Quality](./rust-code-quality.md))
4. Read [Quality Standards](./quality-standards.md)
5. Read [Specification Process](./specification-process.md)

### For Feature Implementation

1. Read [Specification Process](./specification-process.md)
2. If supporting multiple languages: Read [Configuration-Driven Architecture](./configuration-driven-architecture.md)
3. Read feature-specific design documents
4. Follow implementation checklist

### For Code Review

1. Check [Code Review Standards](./code-review-standards.md)
2. Check language-specific standards
3. Check [Quality Standards](./quality-standards.md)
4. Check [Security and Compliance](./security-compliance.md)

### For Operations

1. Read [Operations](./operations.md)
2. Read [Observability](./observability.md)
3. Read [Security and Compliance](./security-compliance.md)

---

## Contributing to Steering

When adding new steering documents:

1. Create document in `.kiro/steering/`
2. Add entry to this index
3. Link from related documents
4. Update "New Steering Documents" section if applicable
5. Commit with message: "Add steering: [document name]"

---

## Feedback and Questions

For questions about steering:

1. Check this index for relevant documents
2. Read the specific steering document
3. Check related documents for context
4. Review research findings if applicable

---

## Document Status

| Document | Status | Last Updated | Applies To |
|----------|--------|--------------|-----------|
| Workspace Governance | Active | Dec 4, 2025 | All projects |
| Architecture Standards | Active | Dec 4, 2025 | All projects |
| Configuration-Driven Architecture | Active | Dec 4, 2025 | ricecoder features |
| Configuration-Driven Research Findings | Active | Dec 4, 2025 | ricecoder features |
| Quality Standards | Active | Dec 4, 2025 | All projects |
| Specification Process | Active | Dec 4, 2025 | All projects |
| Language Steering | Active | Dec 4, 2025 | All projects |
| Rust Code Quality | Active | Dec 4, 2025 | Rust projects |
| Code Review Standards | Active | Dec 4, 2025 | All projects |
| Operations | Active | Dec 4, 2025 | All projects |
| Observability | Active | Dec 4, 2025 | All projects |
| Security and Compliance | Active | Dec 4, 2025 | All projects |
| Agent Architecture | Active | Dec 4, 2025 | ricecoder |
| Templates and Boilerplates | Active | Dec 4, 2025 | All projects |
| White-Labeling Standards | Active | Dec 4, 2025 | Multi-tenant systems |
| Validation Guide | Active | Dec 4, 2025 | Documentation |
| Update Guide | Active | Dec 4, 2025 | Documentation |
| RiceCoder Wiki Documentation | Active | Dec 4, 2025 | ricecoder |
| RiceCoder Reuse | Active | Dec 4, 2025 | ricecoder |

---

*Last updated: December 4, 2025*
*Status: Active*
*Maintained by: Workspace Governance Team*
