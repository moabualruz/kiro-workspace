# Configuration-Driven Architecture Steering

**Purpose**: High-level guidance for implementing configuration-driven architecture across ricecoder and workspace projects. Enables extensible, maintainable systems that support unlimited customizations through configuration instead of code changes. Applies to language support, feature flags, behavior customization, and any domain-specific logic. For comprehensive details, see [Configuration-Driven Architecture Guide](../../knowledge-base/configuration-driven-architecture/).

---

## Core Principles

1. **Configuration as Source of Truth**: All customizable and domain-specific behavior is defined in configuration files (YAML/JSON), not hardcoded in code. Enables runtime changes without recompilation.
2. **Generic First, Specific Second**: Implement generic, domain-agnostic functionality first. Domain-specific behavior is added through configuration and pluggable providers.
3. **Pluggable Providers**: Domain-specific logic is provided through trait implementations, not hardcoded match statements or enums. Enables unlimited extensibility.
4. **Graceful Degradation**: System provides basic functionality for unconfigured domains instead of failing. Improves user experience and enables progressive enhancement.
5. **Validation and Safety**: All configuration is validated before use. Invalid configuration is rejected with clear error messages.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Configuration Format** | YAML for human readability; JSON for programmatic use | All configuration files |
| **Domain Parameter** | Use `domain: &str` instead of enum (e.g., `language: &str`, `provider: &str`) | All domain-specific code |
| **Provider Registry** | Trait objects for pluggable providers; support hot-reload | All multi-domain systems |
| **Fallback Behavior** | Generic implementation for unconfigured domains | All domain-specific features |
| **Validation** | JSON Schema validation on load; clear error messages | All configuration loading |
| **Hot-Reload** | Support configuration changes without restart | All runtime-customizable systems |

---

## Decision Criteria

### When to Use Configuration-Driven Architecture

✅ **Use when**:
- Supporting multiple domains, languages, or variants
- Enabling runtime customization without restart
- Reducing code complexity through separation of concerns
- Supporting external extensions or plugins
- Improving maintainability by centralizing domain logic
- Need to add new variants frequently (languages, providers, rules, etc.)

❌ **Don't use when**:
- Simple, single-purpose systems with no variants
- Performance-critical code paths (use caching to mitigate)
- Embedded systems with limited resources
- Systems requiring compile-time guarantees
- Prototyping or proof-of-concept work

### When to Use Trait Objects vs Enums

✅ **Use trait objects for**:
- Unlimited domain support (languages, providers, rules, etc.)
- External provider registration
- Runtime provider selection
- Plugin systems
- Need to add new variants without code changes

❌ **Use enums for**:
- Fixed, small set of options (3-5 max)
- Compile-time exhaustiveness checking required
- Performance-critical code paths
- Variants are unlikely to change

---

## Architecture Pattern

```
Configuration Loader
  ↓ (Load & Validate)
Provider Registry
  ↓ (Query by domain: language, provider, rule type, etc.)
Generic Engine (with fallback)
```

**Generic Pattern**:
- Load domain definitions from configuration files (YAML/JSON)
- Validate configuration against schema
- Register providers for each domain
- Query provider registry at runtime by domain identifier
- Fall back to generic implementation if no provider found
- Support hot-reload of configuration and providers

---

## See Also

- **Configuration-Driven Architecture Guide**: [knowledge-base/configuration-driven-architecture/](../../knowledge-base/configuration-driven-architecture/) - Comprehensive patterns and examples
- **Configuration-Driven Research Findings**: [.kiro/steering/CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md](./CONFIGURATION_DRIVEN_RESEARCH_FINDINGS.md) - Industry best practices and research
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Testing and validation

---

**For detailed guidance, examples, implementation details, and best practices, see the [Configuration-Driven Architecture Guide](../../knowledge-base/configuration-driven-architecture/).**
