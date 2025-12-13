# Workspace Steering Index

**Purpose**: Central index of all workspace steering documents and guidance

## Quick Navigation

**Parent Steering Documents** (generic guidance with conditional links):
- [Development Process Steering](./development-process-steering.md) (spec-driven development phases)
- [Quality Steering](./quality-steering.md) (code quality, testing, zero warnings)
- [Operations Steering](./operations-steering.md) (command execution, logging, deployment)
- [Architecture Steering](./architecture-steering.md) (system design, configuration patterns)
- [Security Steering](./security-steering.md) (security practices, compliance)
- [RiceCoder Steering](./ricecoder-steering.md) (RiceCoder development, CLI patterns)
- [Workspace Governance Steering](./workspace-governance-steering.md) (project isolation, sharing rules)

**Specialized Steering Documents** (detailed implementations):
- **Development**: [Discovery](./development-discovery-steering.md), [Requirements](./development-requirements-steering.md), [Design](./development-design-steering.md), [Tasks](./development-tasks-steering.md), [Execution](./development-execution-steering.md)
- **Quality**: [Formatting](./quality-formatting-steering.md), [Linting](./quality-linting-steering.md), [Type Safety](./quality-type-safety-steering.md), [Testing](./quality-testing-steering.md), [Code Review](./quality-code-review-steering.md)
- **Operations**: [Command Execution](./operations-command-execution-steering.md), [Logging](./operations-logging-steering.md), [Process Management](./operations-process-management-steering.md), [Deployment](./operations-deployment-steering.md)
- **Architecture**: [System Architecture](./architecture-system-steering.md), [Configuration](./architecture-configuration-steering.md)
- **Security**: [Input Validation](./security-input-steering.md), [Authentication](./security-authentication-steering.md), [Data Protection](./security-data-steering.md), [Compliance](./security-compliance-steering.md), [Audit](./security-audit-steering.md)

**Language and Code Quality**: [Language Steering](./language-steering.md) (language-specific conventions), [Rust Code Quality](./rust-code-quality.md), [TypeScript Standards](./typescript-standards.md), [Python Standards](./python-standards.md), [Go Standards](./go-standards.md), [Java Standards](./java-standards.md)

**Legacy Documents** (being refactored - see parent/specialized above):
- [Quality Standards](./quality-standards.md) → [Quality Steering](./quality-steering.md)
- [Operations](./operations.md) → [Operations Steering](./operations-steering.md)
- [Architecture Standards](./architecture-standards.md) → [Architecture Steering](./architecture-steering.md)
- [Code Review Standards](./code-review-standards.md) → [Quality Code Review Steering](./quality-code-review-steering.md)
- [Security Compliance](./security-compliance.md) → [Security Steering](./security-steering.md)
- [Specification Process](./specification-process.md) → [Development Process Steering](./development-process-steering.md)
- [Workspace Governance](./workspace-governance.md) → [Workspace Governance Steering](./workspace-governance-steering.md)
- [RiceCoder Reuse](./ricecoder-reuse.md) → [RiceCoder Steering](./ricecoder-steering.md)
- [RiceCoder Wiki Documentation](./ricecoder-wiki-documentation.md) → [RiceCoder Steering](./ricecoder-steering.md)

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix for isolation and clarity

- **Specs**: `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*` (project-specific features)
- **Detailed-Steering**: `ricecoder-*.md`, `opencode-*.md` (project-specific guidance)

**Generic Resources**: No prefix for workspace-wide guidance

- **Specs**: `.kiro/specs/workspace-*`, `.kiro/specs/steering-*` (workspace improvements)
- **Detailed-Steering**: `*-steering.md` (parent documents), `*-*-steering.md` (specialized implementations)

**Development Process**: Always load [development-process-steering](./development-process-steering.md) when doing any speccing work

## By Use Case

**Starting New Feature**: [Development Process Steering](./development-process-steering.md) → [Workspace Governance Steering](./workspace-governance-steering.md) → [Architecture Steering](./architecture-steering.md) → If multi-language: [Architecture Configuration Steering](./architecture-configuration-steering.md)

**Implementing Configuration-Driven Features**: [Architecture Configuration Steering](./architecture-configuration-steering.md) → [LSP-First Architecture](./lsp-first-architecture.md) (if RiceCoder) → Review design docs → Follow implementation checklist

**Code Review**: [Quality Code Review Steering](./quality-code-review-steering.md) → [Language Steering](./language-steering.md) → [Rust Code Quality](./rust-code-quality.md) → [Security Steering](./security-steering.md)

**Maintaining Documentation**: [RiceCoder Steering](./ricecoder-steering.md) → [Validation Guide](./validation-guide.md) → [Update Guide](./update-guide.md)

**Operations and Deployment**: [Operations Steering](./operations-steering.md) → [Observability](./observability.md) → [Security Steering](./security-steering.md)

## Key Principles Summary

1. **Configuration-Driven First**: All language-specific and customizable behavior in configuration files, not hardcoded. Documents: [Architecture Configuration Steering](./architecture-configuration-steering.md), [LSP-First Architecture](./lsp-first-architecture.md)

2. **Project Isolation**: Each project in `/projects/` completely independent with own codebase, specs, standards. Document: [Workspace Governance Steering](./workspace-governance-steering.md)

3. **Spec-Driven Development**: Always work from specs when available. Read phases in order: discovery → requirements → design → tasks. Document: [Development Process Steering](./development-process-steering.md)

4. **Zero Warnings**: All code must compile/lint without warnings. Warnings indicate potential bugs. Documents: [Quality Steering](./quality-steering.md), [Rust Code Quality](./rust-code-quality.md)

5. **Language Idioms First**: Follow language-specific conventions and idioms before workspace preferences. Document: [Language Steering](./language-steering.md)

## Document Relationships

```text
Parent Steering Documents (Generic with Conditional Links)
├── Development Process Steering
│   ├── Development Discovery Steering
│   ├── Development Requirements Steering
│   ├── Development Design Steering
│   ├── Development Tasks Steering
│   └── Development Execution Steering
├── Quality Steering
│   ├── Quality Formatting Steering
│   ├── Quality Linting Steering
│   ├── Quality Type Safety Steering
│   ├── Quality Testing Steering
│   └── Quality Code Review Steering
├── Operations Steering
│   ├── Operations Command Execution Steering
│   ├── Operations Logging Steering
│   ├── Operations Process Management Steering
│   └── Operations Deployment Steering
├── Architecture Steering
│   ├── Architecture System Steering
│   └── Architecture Configuration Steering
├── Security Steering
│   ├── Security Input Steering
│   ├── Security Authentication Steering
│   ├── Security Data Steering
│   ├── Security Compliance Steering
│   └── Security Audit Steering
├── RiceCoder Steering
│   ├── RiceCoder Reuse Steering
│   ├── RiceCoder Documentation Steering
│   ├── RiceCoder CLI Steering
│   ├── RiceCoder Integration Steering
│   └── RiceCoder Quality Steering
└── Workspace Governance Steering
    ├── Workspace Isolation Steering
    ├── Workspace Spec Steering
    ├── Workspace Sharing Steering
    ├── Workspace Naming Steering
    └── Workspace Quality Steering

Language-Specific Documents
├── Language Steering
├── Rust Code Quality
├── TypeScript Standards
├── Python Standards
├── Go Standards
└── Java Standards

Legacy Documents (Being Refactored)
├── Quality Standards → Quality Steering
├── Operations → Operations Steering
├── Architecture Standards → Architecture Steering
├── Code Review Standards → Quality Code Review Steering
├── Security Compliance → Security Steering
├── Specification Process → Development Process Steering
├── Workspace Governance → Workspace Governance Steering
├── RiceCoder Reuse → RiceCoder Steering
└── RiceCoder Wiki Documentation → RiceCoder Steering
```

## How to Use This Index

**New Team Members**: [Workspace Governance Steering](./workspace-governance-steering.md) → [Architecture Steering](./architecture-steering.md) → Language-specific steering → [Quality Steering](./quality-steering.md) → [Development Process Steering](./development-process-steering.md)

**Feature Implementation**: [Development Process Steering](./development-process-steering.md) → If multi-language: [Architecture Configuration Steering](./architecture-configuration-steering.md) → Feature design docs → Implementation checklist

**Code Review**: [Quality Code Review Steering](./quality-code-review-steering.md) → Language-specific standards → [Quality Steering](./quality-steering.md) → [Security Steering](./security-steering.md)

**Operations**: [Operations Steering](./operations-steering.md) → [Observability](./observability.md) → [Security Steering](./security-steering.md)

## Document Status

All documents: Active | Last Updated: Dec 4, 2025 | Applies To: All projects (unless specified: ricecoder features, Rust projects, ricecoder, multi-tenant systems, documentation)

*Last updated: December 4, 2025 | Status: Active | Maintained by: Workspace Governance Team*
