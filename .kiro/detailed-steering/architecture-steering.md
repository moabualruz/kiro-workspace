# Architecture Steering

**Command**: Design for maintainability. Follow established patterns. Document architectural decisions. Validate against requirements.

## Core Principles

Modular architecture with clean interfaces. Configuration-driven extensibility. Language-native patterns. Documented architectural decisions.

## Architecture Categories

| Category | Purpose | Specialized Guidance |
|----------|---------|---------------------|
| **System Architecture** | Overall system design and structure | [System Architecture](./architecture-system-steering.md) |
| **Configuration-Driven** | Extensible configuration patterns | [Configuration Architecture](./architecture-configuration-steering.md) |
| **LSP Integration** | Language server protocol integration | [LSP Architecture](./architecture-lsp-steering.md) |
| **Domain Modeling** | Business domain representation | [Domain Architecture](./architecture-domain-steering.md) |
| **Interface Design** | Component interfaces and contracts | [Interface Architecture](./architecture-interface-steering.md) |

## Standards

**Always Follow**: Domain-driven structure, clean public APIs, language-native error handling
**Configuration**: Runtime → Project → User → Defaults hierarchy, schema validation, hot-reload
**Documentation**: Architecture decision records, interface contracts, dependency diagrams

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "architecture", "design", "system design", "patterns", "structure"

**Architecture Enforcement**:
- Validate against established patterns
- Ensure clean interfaces and separation
- Document architectural decisions
- Maintain configuration-driven extensibility

## Conditional Loading

**Always Load**: When designing systems, defining component boundaries, establishing architectural patterns

**Load When Needed** (trigger keywords in parentheses):
- **System Design** (system, overall, structure): [architecture-system-steering.md](./architecture-system-steering.md)
- **Configuration** (config, extensible, hot-reload): [architecture-configuration-steering.md](./architecture-configuration-steering.md)
- **LSP Integration** (language server, protocol, integration): [architecture-lsp-steering.md](./architecture-lsp-steering.md)
- **Domain Modeling** (domain, business logic, entities): [architecture-domain-steering.md](./architecture-domain-steering.md)
- **Interface Design** (interfaces, contracts, apis): [architecture-interface-steering.md](./architecture-interface-steering.md)

## Resources

**Architecture Patterns**: ../../learning/best-practices/architecture/
**Standards**: ../../learning/best-practices/architecture/comprehensive-guide.md