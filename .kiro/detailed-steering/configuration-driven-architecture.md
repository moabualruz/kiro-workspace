# Configuration-Driven Architecture

**Purpose**: Implementing configuration-driven architecture across ricecoder and workspace projects. Enables extensible, maintainable systems supporting unlimited customizations through configuration instead of code changes.

## Core Principles

Configuration as source of truth (YAML/JSON, not hardcoded). Generic first, specific second. Pluggable providers through trait implementations. Graceful degradation for unconfigured domains. Validation and safety with clear error messages.

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Configuration Format** | YAML (human), JSON (programmatic) | All configuration files |
| **Domain Parameter** | `domain: &str` not enum | All domain-specific code |
| **Provider Registry** | Trait objects, hot-reload support | Multi-domain systems |
| **Fallback Behavior** | Generic implementation for unconfigured domains | All domain-specific features |
| **Validation** | JSON Schema validation, clear error messages | All configuration loading |

## Decision Criteria

**Use Configuration-Driven When**: Supporting multiple domains/languages/variants, enabling runtime customization, reducing code complexity, supporting plugins, improving maintainability, frequent new variants

**Don't Use When**: Simple single-purpose systems, performance-critical paths, embedded systems, compile-time guarantees required, prototyping

**Use Trait Objects For**: Unlimited domain support, external provider registration, runtime selection, plugin systems, variants without code changes

**Use Enums For**: Fixed small sets (3-5 max), compile-time exhaustiveness, performance-critical paths, unlikely to change

## Architecture Pattern

```
Configuration Loader → Provider Registry → Generic Engine (with fallback)
```

Load domain definitions from YAML/JSON → Validate against schema → Register providers → Query by domain → Fall back to generic → Support hot-reload

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "configuration-driven", "plugin", "provider", "extensible", "configurable", "multi-domain", "trait objects", "hot-reload"

**Architecture Enforcement**:

- Recommend configuration over code changes
- Validate provider pattern implementations
- Ensure graceful degradation for unconfigured domains
- Enforce YAML/JSON schema validation

## Conditional Loading

**Always Load When**: Building extensible systems, supporting multiple domains/languages/providers, implementing plugin architectures, designing configurable behavior

**Load When Needed** (trigger keywords in parentheses):

- **Architecture Design** (architecture, patterns, design): [architecture-standards.md](./architecture-standards.md)
- **Quality Implementation** (testing, validation): [quality-standards.md](./quality-standards.md)
- **Language Support** (multi-language, providers): [language-steering.md](./language-steering.md)
- **Provider Implementation** (templates, scaffolding): learning/templates/boilerplates/

## See Also

**Knowledge Base**: [Configuration-Driven Patterns](../../learning/knowledge-base/architecture/configuration-driven-patterns.md) | [Multi-Language Patterns](../../learning/knowledge-base/multi-language/configuration-patterns.md) | [Plugin Architecture](../../learning/knowledge-base/patterns/plugin-architecture.md)

**Best Practices**: [Configuration Management](../../learning/best-practices/architecture/configuration-management.md) | [Provider Patterns](../../learning/best-practices/architecture/provider-patterns.md) | [Hot-Reload Implementation](../../learning/best-practices/architecture/hot-reload-patterns.md)

**Templates**: [Provider Templates](../../learning/templates/rust/provider-templates/) | [Configuration Templates](../../learning/templates/application/configuration-templates/)

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)
