---
inclusion: always
---

# Templates and Boilerplates Steering

**Purpose**: High-level guidance for selecting and using project boilerplates, organizing code templates, and ensuring generated code is consistent, deterministic, and maintainable. For comprehensive details, see [Templates and Boilerplates Guide](../../best-practices/).

---

## Core Principles

1. **Boilerplate-Driven Development**: Always use appropriate boilerplates for new projects. Boilerplates provide consistent structure, enforce workspace standards, and reduce setup time. Choose boilerplate by language and framework; never scaffold projects manually.

2. **Template Reusability**: Code templates enable consistent implementation patterns across projects. Templates are organized by domain (application, domain, infrastructure, interfaces) and language. Reuse templates to maintain consistency and reduce duplication.

3. **Deterministic Generation**: All code generation must be reproducible. Same input always produces identical output. Never include timestamps, random data, UUIDs, or environment-dependent values in generated code. This ensures generated code is predictable and testable.

4. **Placeholder Standardization**: Support all common name case variations in templates. Placeholders must handle `{{Name}}` (PascalCase), `{{name}}` (camelCase), `{{NAME}}` (UPPER_CASE), `{{name-kebab}}` (kebab-case), and `{{name_snake}}` (snake_case). Accept user input in any case and normalize internally.

5. **Automatic Correction**: When fixing generated code, fix both the generated file and its source template to prevent recurring issues. Document the fix in the template to prevent future occurrences. Never leave templates broken after fixing generated output.

---

## Boilerplate Selection

Choose boilerplate by language and framework:

- **Rust**: `rust-simple-cli`, `rust-async-cli`, `rust-complex-cli`, `rust-library`, `rust-workspace`, `rust-actix`, `rust-axum`, `rust-ecs-application`, `rust-event-driven`, `rust-plugin-system`, `rust-gpui`
- **TypeScript**: `typescript-nestjs`, `typescript-nestjs-enterprise`, `sveltekit-typescript`
- **Python**: `python-fastapi`, `python-fastapi-enterprise`, `python-django`, `python-flask`
- **Go**: `go-gin`, `go-fiber`, `go-echo`
- **Java/Kotlin**: `java-spring-boot`, `java-spring-boot-enterprise`, `java-quarkus`, `java-micronaut`, `kotlin-spring-boot`, `kotlin-spring-boot-enterprise`, `kotlin-ktor`
- **PHP**: `php-symfony`
- **Flutter/Dart**: `flutter-dart`, `flutter-melos-monorepo`

**When to Use**:
- ✅ Creating a new project in a supported language/framework
- ✅ Establishing consistent project structure across team
- ✅ Ensuring workspace standards are applied from the start
- ❌ Don't use for existing projects (use templates for incremental updates instead)

---

## Template Organization

Templates are organized by domain and language:

- **`templates/application/`**: Application layer templates (services, DTOs, use cases)
- **`templates/domain/`**: Domain layer templates (entities, value objects, aggregates)
- **`templates/infrastructure/`**: Infrastructure layer templates (repositories, adapters, config)
- **`templates/interfaces/`**: Interface layer templates (CLI, API, event handlers)
- **`templates/rust/`**: Rust-specific templates (modules, traits, macros)
- **`templates/documentation/`**: Documentation templates (README, API docs, guides)
- **`templates/legal/`**: Legal templates (LICENSE, CONTRIBUTING, CODE_OF_CONDUCT)
- **`templates/ui-compositions/`**: UI component templates (widgets, layouts)
- **`templates/workflows/`**: Workflow templates (CI/CD, automation)

**Template Naming Convention**:
- Use descriptive names: `entity-template.rs`, `service-template.ts`, `repository-template.py`
- Include language extension: `.rs`, `.ts`, `.py`, `.go`, `.java`, `.kt`
- Use kebab-case for multi-word names: `event-handler-template.rs`

---

## Placeholder Support

All templates must support name case variations:

| Placeholder | Example | Use Case |
|-------------|---------|----------|
| `{{Name}}` | `UserService` | PascalCase (classes, types, modules) |
| `{{name}}` | `userService` | camelCase (variables, functions, properties) |
| `{{NAME}}` | `USER_SERVICE` | UPPER_CASE (constants, environment variables) |
| `{{name-kebab}}` | `user-service` | kebab-case (file names, URLs, CLI args) |
| `{{name_snake}}` | `user_service` | snake_case (database tables, Python functions) |

**Implementation**:
- Accept user input in any case (e.g., "UserService", "user-service", "user_service")
- Normalize to canonical form (e.g., "UserService" → PascalCase)
- Provide all variations for template substitution
- Handle edge cases: numbers, special characters, acronyms

**Example Template**:
```rust
// src/{{name_snake}}/mod.rs
pub struct {{Name}} {
    // Implementation
}

impl {{Name}} {
    pub fn new() -> Self {
        // Constructor
    }
}
```

---

## Deterministic Generation

All generated code must be reproducible:

- ✅ **Do**: Use consistent formatting, sorted collections, deterministic ordering
- ✅ **Do**: Include only user-provided input in generated code
- ✅ **Do**: Document generation parameters in generated files
- ❌ **Don't**: Include timestamps, dates, or time-based values
- ❌ **Don't**: Use random data, UUIDs, or non-deterministic functions
- ❌ **Don't**: Include environment-dependent values (paths, usernames, hostnames)

**Validation**:
- Generate code twice with identical input
- Verify output is byte-for-byte identical
- Include in CI/CD to prevent non-deterministic regressions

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

## Common Patterns

### Pattern: Using a Boilerplate

```bash
# 1. Choose boilerplate by language and framework
# 2. Copy boilerplate to /projects/{project-name}/
# 3. Customize configuration (Cargo.toml, package.json, etc.)
# 4. Verify project builds and tests pass
# 5. Commit to version control
```

### Pattern: Creating a Template

```
templates/{domain}/{language}-{component}-template.{ext}

Example: templates/domain/rust-entity-template.rs
```

Template structure:
- Use `{{Name}}`, `{{name}}`, `{{NAME}}`, `{{name-kebab}}`, `{{name_snake}}` placeholders
- Include comments explaining what to customize
- Follow language conventions and workspace standards
- Add to appropriate domain directory

### Pattern: Fixing Generated Code

1. Identify the issue in generated code
2. Fix the generated file
3. Locate the source template
4. Apply the same fix to the template
5. Regenerate code to verify fix
6. Document the fix in template comments

---

## See Also

- **Templates and Boilerplates Guide**: [best-practices/](../../best-practices/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Module organization and project structure
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing standards
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions and patterns
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Review criteria for generated code

---

**For detailed guidance, examples, implementation details, and best practices, see the [Templates and Boilerplates Guide](../../best-practices/).**
