---
inclusion: always
---

# Templates and Boilerplates Steering

**Purpose**: High-level guidance for selecting and using project boilerplates, organizing code templates, and ensuring generated code is consistent, deterministic, and maintainable. For comprehensive details, see [Templates and Boilerplates Guide](../../best-practices/).

---

## Core Principles

1. **Boilerplate-Driven Development**: Always use appropriate boilerplates for new projects. Boilerplates provide consistent structure, enforce workspace standards, and reduce setup time.
2. **Template Reusability**: Code templates enable consistent implementation patterns across projects. Templates are organized by domain and language.
3. **Deterministic Generation**: All code generation must be reproducible. Same input always produces identical output. Never include timestamps, random data, UUIDs, or environment-dependent values.
4. **Placeholder Standardization**: Support all common name case variations in templates: `{{Name}}` (PascalCase), `{{name}}` (camelCase), `{{NAME}}` (UPPER_CASE), `{{name-kebab}}` (kebab-case), `{{name_snake}}` (snake_case).
5. **Automatic Correction**: When fixing generated code, fix both the generated file and its source template to prevent recurring issues.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Boilerplate Selection** | Choose by language/framework; use for new projects | Creating new projects |
| **Template Organization** | By domain and language; use for incremental updates | Adding new modules or components |
| **Placeholder Support** | Support all name case variations; normalize input | All templates with user-provided names |
| **Determinism** | Same input → identical output; no timestamps/random data | All code generation; validate in CI/CD |
| **Automatic Correction** | Fix both generated file and source template | When fixing generated code issues |

---

## Decision Criteria

### When to Use Boilerplates

✅ **Use boilerplates for**:
- Creating new projects in supported language/framework
- Establishing consistent project structure across team
- Ensuring workspace standards are applied from the start

❌ **Don't use boilerplates for**:
- Existing projects (use templates for incremental updates instead)
- Simple, one-off scripts
- Experimental prototypes

### When to Create Templates

✅ **Create templates for**:
- Repeated code patterns across projects
- Domain-specific implementations (entities, services, repositories)
- Language-specific idioms and conventions

❌ **Don't create templates for**:
- One-time implementations
- Framework boilerplate (use framework generators instead)
- Highly specialized code

---

## See Also

- **Templates and Boilerplates Guide**: [best-practices/](../../best-practices/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Module organization and project structure
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing standards
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions and patterns

---

**For detailed guidance, examples, implementation details, and best practices, see the [Templates and Boilerplates Guide](../../best-practices/).**
