---
inclusion: always
---

# Templates and Boilerplates

**Purpose**: Selecting and using project boilerplates, organizing code templates, ensuring generated code is consistent, deterministic, and maintainable.

## Core Principles

Always use appropriate boilerplates for new projects. Templates enable consistent implementation patterns. All code generation must be reproducible (same input → identical output). Support all name case variations. Fix both generated file and source template when correcting issues.

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Boilerplate Selection** | Choose by language/framework for new projects | Creating new projects |
| **Template Organization** | By domain and language for incremental updates | Adding modules/components |
| **Placeholder Support** | All case variations: `{{Name}}`, `{{name}}`, `{{NAME}}`, `{{name-kebab}}`, `{{name_snake}}` | All templates with user names |
| **Determinism** | Same input → identical output; no timestamps/random data | All code generation |
| **Automatic Correction** | Fix both generated file and source template | When fixing generated code |

## Decision Criteria

**Use Boilerplates For**: New projects in supported language/framework, consistent project structure, workspace standards from start

**Don't Use Boilerplates For**: Existing projects (use templates), simple scripts, experimental prototypes

**Create Templates For**: Repeated code patterns, domain-specific implementations, language-specific idioms

**Don't Create Templates For**: One-time implementations, framework boilerplate, highly specialized code

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "template", "boilerplate", "scaffold", "generate", "new project", "code generation", "placeholder"

**Template Enforcement**: 
- Use appropriate boilerplates for new projects
- Ensure deterministic code generation
- Support all name case variations
- Fix both generated code and source templates

## Conditional Loading

**Always Load When**: Creating new projects, scaffolding components, setting up project structure, generating code from templates

**Load When Needed** (trigger keywords in parentheses):

- **New Projects** (new project, create project): Language/framework boilerplates
- **Code Generation** (generate, template, scaffold): Domain-specific templates
- **Language Work** (rust, python, typescript): Language-specific resources
- **Architecture Setup** (architecture, structure): [architecture-standards.md](./architecture-standards.md)

## See Also

**Boilerplates**: [Rust](../../boilerplates/rust-*) | [TypeScript](../../boilerplates/typescript-*) | [Python](../../boilerplates/python-*) | [Go](../../boilerplates/go-*) | [Java](../../boilerplates/java-*) | [Kotlin](../../boilerplates/kotlin-*) | [Flutter](../../boilerplates/flutter-*) | [PHP](../../boilerplates/php-*)

**Templates**: [Rust](../../templates/rust/) | [Application](../../templates/application/) | [Domain](../../templates/domain/) | [Infrastructure](../../templates/infrastructure/) | [Interface](../../templates/interfaces/) | [Documentation](../../templates/documentation/)

**Best Practices**: [Project Structures](../../best-practices/project-structures/) | [Code Generation](../../best-practices/code-quality/code-generation.md)

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)
