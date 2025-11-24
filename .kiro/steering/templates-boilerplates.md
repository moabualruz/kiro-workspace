---
inclusion: always
---

# Templates and Boilerplates Steering

**Purpose**: High-level guidance for project boilerplates, code templates, and automatic correction of generated code. For comprehensive details, see [Templates and Boilerplates Guide](../../best-practices/).

---

## Core Principles

1. **Boilerplate-Driven Development**: Use appropriate boilerplates to quickly scaffold new projects with consistent structure and best practices
2. **Template Reusability**: Leverage code templates for consistent implementation patterns across projects; always validate generated code before writing
3. **Automatic Correction**: Fix both generated files and their sources to prevent recurring issues; corrections feed back into templates for continuous improvement
4. **Deterministic Generation**: All code generation must be reproducible; same input always produces identical output (no timestamps, random data, or environment-specific values)
5. **Consistency**: Maintain consistent patterns and standards across all generated code; follow language conventions and workspace standards

---

## Boilerplate Selection Guide

### By Language and Framework

| Language | Boilerplate Options | Use Case | Notes |
|----------|-------------------|----------|-------|
| **Rust** | `rust-simple-cli`, `rust-complex-cli`, `rust-async-cli`, `rust-library`, `rust-workspace`, `rust-actix`, `rust-axum`, `rust-ecs-application`, `rust-event-driven`, `rust-plugin-system`, `rust-gpui` | CLI tools, libraries, web services, desktop apps | Choose based on architecture pattern; see [rust-cli-patterns.md](./rust-cli-patterns.md) for CLI guidance |
| **TypeScript** | `typescript-nestjs`, `typescript-nestjs-enterprise`, `sveltekit-typescript` | Backend APIs, full-stack applications | NestJS for REST/GraphQL; SvelteKit for full-stack |
| **Python** | `python-fastapi`, `python-fastapi-enterprise`, `python-django`, `python-flask` | Web APIs, web applications | FastAPI for modern APIs; Django for full-featured apps |
| **Go** | `go-echo`, `go-fiber`, `go-gin` | Microservices, REST APIs | Echo/Fiber for lightweight; Gin for performance |
| **Java/Kotlin** | `java-spring-boot`, `java-spring-boot-enterprise`, `kotlin-spring-boot`, `kotlin-spring-boot-enterprise`, `java-quarkus`, `java-micronaut`, `kotlin-ktor` | Enterprise applications, microservices | Spring Boot for standard; Quarkus/Micronaut for lightweight |
| **PHP** | `php-symfony` | Web applications, REST APIs | Symfony for full-featured framework |
| **Dart/Flutter** | `flutter-dart`, `flutter-melos-monorepo` | Mobile applications, cross-platform UI | Flutter for mobile; Melos for monorepo management |

### Boilerplate Usage Workflow

1. **Identify requirements**: Language, framework, architecture pattern, deployment target
2. **Select boilerplate**: Match to requirements from table above
3. **Scaffold project**: Copy boilerplate structure to new project directory
4. **Customize**: Modify configuration, dependencies, and structure as needed
5. **Validate**: Ensure project builds, tests pass, and follows workspace standards
6. **Document**: Record any customizations or deviations from boilerplate

---

## Template Organization and Usage

### Template Categories

| Category | Purpose | Location | Examples |
|----------|---------|----------|----------|
| **Domain** | Entity, aggregate, value object templates | `templates/domain/` | Entity, aggregate root, value object patterns |
| **Application** | Service, use case, command/query templates | `templates/application/` | Application services, CQRS patterns, validation |
| **Infrastructure** | Repository, adapter, configuration templates | `templates/infrastructure/` | Database repositories, external service adapters |
| **Interfaces** | API, CLI, event handler templates | `templates/interfaces/` | REST endpoints, CLI commands, event handlers |
| **Rust-Specific** | Rust module, trait, macro templates | `templates/rust/` | Module organization, trait patterns, derive macros |
| **UI Compositions** | Component, layout, theme templates | `templates/ui-compositions/` | React components, Vue components, styling patterns |
| **Workflows** | Process, state machine, orchestration templates | `templates/workflows/` | Workflow definitions, state machines, orchestration |

### Template Placeholder Support

All templates must support these name case variations:

| Placeholder | Example | Use Case |
|------------|---------|----------|
| `{{Name}}` | `{{Name}}` → `User` | PascalCase (classes, types) |
| `{{name}}` | `{{name}}` → `user` | lowercase (variables, functions) |
| `{{NAME}}` | `{{NAME}}` → `USER` | UPPERCASE (constants, enums) |
| `{{name-kebab}}` | `{{name-kebab}}` → `user-service` | kebab-case (URLs, file names) |
| `{{name_snake}}` | `{{name_snake}}` → `user_service` | snake_case (database, Python) |
| `{{NamePascal}}` | `{{NamePascal}}` → `UserService` | PascalCase (classes) |
| `{{nameCamel}}` | `{{nameCamel}}` → `userService` | camelCase (JavaScript, Java) |

### Template Generation Workflow

1. **Select template**: Choose from `templates/` directory matching your needs
2. **Prepare context**: Gather all required information (name, type, language, etc.)
3. **Generate code**: Apply template with placeholder substitutions
4. **Validate syntax**: Ensure generated code compiles/lints without errors
5. **Validate schema**: Verify generated code matches expected structure and patterns
6. **Review and customize**: Adjust generated code as needed for specific use case
7. **Write to disk**: Save generated code to appropriate location
8. **Update imports**: Add necessary imports and module declarations
9. **Run tests**: Verify generated code works in context

---

## Automatic Correction and Self-Improvement

### When to Correct Generated Code

**Always correct**:
- Syntax errors or compilation failures
- Linting violations or style issues
- Missing documentation or type annotations
- Incorrect naming conventions for language
- Missing error handling or validation

**Document corrections**:
- Record what was corrected and why
- Update template if issue is recurring
- Link correction to template source
- Consider if correction should apply to all generated code

### Correction Workflow

1. **Identify issue**: Detect problem in generated code
2. **Fix generated file**: Correct the specific instance
3. **Analyze root cause**: Determine if issue is in template or generation logic
4. **Update template**: Fix template to prevent future occurrences
5. **Validate fix**: Regenerate code and verify correction applies
6. **Document change**: Record template update and rationale

### Self-Improving Workspace

- Track recurring issues in generated code
- Update templates when patterns emerge
- Share corrections across similar templates
- Maintain template quality metrics
- Review and refine templates quarterly

---

## Language-Specific Template Guidance

### Rust Templates

- Always use `Result<T, E>` for fallible operations; never use `unwrap()` in generated code
- Leverage type system for compile-time correctness
- Use trait-based design for abstraction
- See [rust-cli-patterns.md](./rust-cli-patterns.md) for CLI-specific guidance
- See [rust-module-organization.md](./rust-module-organization.md) for module structure

### TypeScript Templates

- Enable strict mode; never generate `any` types
- Use discriminated unions for type-safe patterns
- Generate async/await patterns, not promise chains
- Include proper error handling with custom error types

### Python Templates

- Include type hints on all function signatures
- Use dataclasses or Pydantic for data validation
- Generate custom exception classes for domain errors
- Follow PEP 8 naming conventions

### Go Templates

- Always include explicit error handling
- Use interfaces for abstraction; keep them small
- Generate idiomatic Go patterns (receivers, interfaces)
- Avoid global state; prefer dependency injection

---

## Decision Guide for AI Assistants

### When to Use a Boilerplate

**Use boilerplate when**:
- Starting a new project from scratch
- Need consistent project structure
- Want language/framework best practices included
- Scaffolding multiple similar projects

**Don't use boilerplate when**:
- Adding to existing project (use templates instead)
- Need highly customized structure
- Project has unique requirements

### When to Use a Template

**Use template when**:
- Adding new components to existing project
- Need consistent implementation patterns
- Generating similar code multiple times
- Want to enforce workspace standards

**Don't use template when**:
- Code is highly project-specific
- Template doesn't match your needs
- Customization would exceed template value

### When to Create New Templates

**Create template when**:
- Same pattern appears 3+ times across projects
- Pattern is language-agnostic or language-specific
- Pattern enforces workspace standards
- Pattern has clear placeholder requirements

**Document new template**:
- Purpose and use cases
- Placeholder variables and variations
- Language-specific considerations
- Example usage and customization

### When to Update Existing Templates

**Update template when**:
- Generated code has recurring issues
- Workspace standards change
- Language best practices evolve
- Template is missing placeholder variations

**Validate updates**:
- Regenerate existing code with updated template
- Verify no breaking changes
- Test in multiple projects
- Document changes and rationale

---

## Quality Assurance for Generated Code

### Before Writing Generated Code

- [ ] All placeholders are substituted correctly
- [ ] Generated code compiles/lints without errors
- [ ] Generated code follows language conventions
- [ ] Generated code includes proper error handling
- [ ] Generated code includes documentation/comments
- [ ] Generated code includes type annotations
- [ ] Generated code follows workspace standards

### After Writing Generated Code

- [ ] Code is readable and maintainable
- [ ] Code follows project structure conventions
- [ ] Code integrates properly with existing code
- [ ] Tests pass (if applicable)
- [ ] Documentation is complete
- [ ] No warnings or linting issues

---

## See Also

- **Available Boilerplates**: [boilerplates/](../../boilerplates/)
- **Code Templates**: [templates/](../../templates/)
- **Rust CLI Patterns**: [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **White-Labeling Standards**: [.kiro/steering/white-labeling-standards.md](./white-labeling-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Templates and Boilerplates Guide](../../best-practices/).**
