# Architecture Configuration Steering

**Command**: Build configuration-driven systems. Support hot-reload. Validate schemas. Maintain hierarchy.

## Configuration Principles

**Hierarchy**: Runtime → Project → User → Defaults
**Formats**: YAML for human editing, JSON for programmatic
**Validation**: Schema validation, type safety
**Hot-Reload**: Runtime configuration updates without restart

## Implementation Patterns

**Provider Pattern**: Configuration providers for extensibility
**Schema Validation**: JSON Schema or language-native validation
**Environment Variables**: Secure secrets management
**Configuration Files**: Hierarchical loading and merging

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "configuration", "config", "extensible", "hot-reload"

**Configuration Validation**:
- Ensure hierarchical loading
- Validate schema compliance
- Check hot-reload capability
- Confirm security practices

## Conditional Loading

**Always Load**: When designing configurable systems, implementing extensibility

**Load When Needed** (trigger keywords in parentheses):
- **Schema Design** (schema, validation, types): ../../learning/best-practices/architecture/configuration-schema.md
- **Provider Pattern** (providers, extensibility, plugins): ../../learning/best-practices/architecture/provider-pattern.md
- **Security** (secrets, environment, secure): [security-steering.md](../security-steering.md)

## Resources

**Configuration Patterns**: ../../learning/best-practices/architecture/configuration-driven-architecture.md
**Schema Validation**: ../../learning/best-practices/architecture/schema-validation.md