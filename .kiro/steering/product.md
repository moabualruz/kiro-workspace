# Product Overview

Kiro Workspace is a comprehensive development environment that enables consistent, high-quality software development across multiple projects. It provides standardized patterns, governance, and tooling to accelerate development while maintaining code quality and architectural consistency.

## Core Features

- **Project Isolation**: Independent projects with clear boundaries and explicit sharing mechanisms
- **Specification-Driven Development**: Structured approach to feature development with discovery, requirements, design, and tasks phases
- **Configuration-Driven Architecture**: Extensible systems supporting unlimited customization through configuration rather than code changes
- **Quality Enforcement**: Automated code quality, testing, and review standards across all projects
- **Comprehensive Documentation**: Best practices, patterns, and detailed implementation guidance

## Development Philosophy

### Standards-First Approach

- **Consistent Patterns**: Uniform development patterns across all projects and team members
- **Language Idioms**: Follow language-specific conventions before workspace preferences
- **Zero Warnings**: All code must compile and lint without warnings in production
- **Explicit Over Implicit**: Make all assumptions, dependencies, and decisions visible and documented

### Governance and Isolation

- **Project Independence**: Each project is completely self-contained with its own specifications and standards
- **Explicit Sharing**: Shared resources are opt-in only and must be explicitly documented and justified
- **Spec-Driven Execution**: Always work from specifications when available, following structured phases
- **Traceability**: Every implementation decision traces back to requirements and specifications

### Quality and Maintainability

- **Comprehensive Testing**: Testing pyramid with unit, integration, and E2E tests for all public APIs
- **Configuration-Driven Design**: Extensible systems that support customization through configuration files
- **Security by Design**: Defense-in-depth security controls and input validation at all boundaries
- **Documentation as Code**: All guidance, patterns, and decisions are documented and version-controlled

## Target Audience

### Primary Users

- **Development Teams**: Teams seeking consistent development standards and patterns across projects
- **Technical Leaders**: Architects and leads establishing governance and quality standards
- **Individual Developers**: Developers working on multiple projects who need consistent tooling and patterns
- **Open Source Maintainers**: Project maintainers establishing contribution guidelines and code quality standards

### Use Cases

- **Multi-Project Development**: Managing multiple independent projects with consistent standards
- **Team Onboarding**: Providing clear guidance and patterns for new team members
- **Quality Standardization**: Establishing and enforcing code quality across all projects
- **Architecture Governance**: Ensuring consistent architectural patterns and decision-making processes

## Success Metrics

### Development Efficiency

- **Reduced Setup Time**: Faster project initialization with established patterns and boilerplates
- **Consistent Quality**: Uniform code quality across all projects and team members
- **Clear Guidance**: Developers can quickly find relevant patterns and best practices
- **Reduced Decision Fatigue**: Pre-established patterns for common architectural decisions

### Governance Effectiveness

- **Standards Compliance**: All projects follow established quality and architectural standards
- **Traceability**: Clear connection between requirements, design decisions, and implementation
- **Knowledge Sharing**: Documented patterns and decisions available to all team members
- **Maintainability**: Long-term sustainability of projects through consistent patterns and documentation

## Current Projects

- **[RiceCoder](../projects/ricecoder/)** - AI-powered development assistant demonstrating workspace patterns
- **[RiceCoder Wiki](../projects/ricecoder.wiki/)** - Comprehensive documentation and project status tracking

## Conditional Loading

**When to Load Additional Guidance:**
- **New Projects**: Load workspace governance and architecture standards when starting new projects
- **Team Onboarding**: Load onboarding and contributing guidelines when bringing new team members
- **Compliance Needs**: Load security and compliance guidance when dealing with regulatory requirements
- **Process Issues**: Load quality standards and operations guidance when addressing workflow problems

## See Also

### Core Steering
- **[Project Structure](./structure.md)** - Workspace organization and architecture patterns
- **[Technology Standards](./tech.md)** - Technical implementation guidelines and tool choices

### Detailed Steering (Load Conditionally)
- **[Workspace Governance](../detailed-steering/workspace-governance.md)** - Comprehensive project isolation and spec-driven execution
- **[Architecture Standards](../detailed-steering/architecture-standards.md)** - Module organization and system design patterns
- **[Quality Standards](../detailed-steering/quality-standards.md)** - Code quality, testing, and review standards
- **[Security and Compliance](../detailed-steering/security-compliance.md)** - Security practices and compliance requirements
- **[Operations](../detailed-steering/operations.md)** - Command execution, logging, and maintenance procedures
- **[Observability](../detailed-steering/observability.md)** - Logging, metrics, and tracing standards
- **[Specification Process](../detailed-steering/specification-process.md)** - Spec-driven development methodology

### Project-Specific Documentation (Load When Working on Specific Projects)
- **[RiceCoder Documentation](../detailed-steering/ricecoder-wiki-documentation.md)** - RiceCoder project documentation standards
- **[RiceCoder Reuse Patterns](../detailed-steering/ricecoder-reuse.md)** - Code reuse patterns in RiceCoder
- **[Agent Architecture](../detailed-steering/agent-architecture.md)** - Agent design patterns for RiceCoder

---

*This document defines the workspace vision and development principles. For detailed implementation guidance, see the linked steering documents.*