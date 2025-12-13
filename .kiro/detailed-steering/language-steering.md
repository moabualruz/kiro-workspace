# Language Steering

**Command**: Language idioms override workspace preferences. Use language-native patterns, error handling, and testing frameworks.

## Standards

| Language | Naming | Tools | Error Handling | Use Cases |
|----------|--------|-------|----------------|-----------|
| **Rust** | `snake_case`/`PascalCase` | `rustfmt`/`clippy` | `Result<T,E>` + `thiserror` | CLI, systems, performance-critical |
| **TypeScript** | `camelCase`/`PascalCase` | `prettier`/`ESLint` | Specific error classes | Web, Node.js, rapid iteration |
| **Python** | `snake_case`/`PascalCase` | `black`/`pylint` | Specific exceptions | Data, scripting, ML |
| **Go** | `camelCase`/`PascalCase` | `go fmt`/`golangci-lint` | Return `error` last | Microservices, concurrent systems |
| **Java/Kotlin** | `camelCase`/`PascalCase` | `google-java-format`/`ktfmt` | Specific exceptions | Enterprise, JVM, Android |

## Rules

**Override Workspace For**: Language idioms, native error handling, type systems, testing frameworks
**Never Override**: Governance rules, security standards, architecture principles, quality standards
**Testing**: 70% unit, 20% integration, 10% E2E using language-native frameworks

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "rust", "python", "typescript", "go", "java", "kotlin", "language-specific", "multi-language", "programming language"

**Language Selection**:

- Prioritize language idioms over workspace preferences
- Use language-native error handling patterns
- Recommend appropriate toolchains for each language
- Enforce language-specific quality standards

## Conditional Loading

**Always Load**: When working with any programming language

**Load When Needed** (trigger keywords in parentheses):

- **Specific Language** (rust, python, typescript, go, java): Load {lang}-standards.md + learning/style-guides/{lang}.md + learning/knowledge-base/{lang}/
- **New Project** (new project, scaffold, create): Load learning/boilerplates/{lang}-*+ learning/best-practices/project-structures/{lang}*
- **Deep Technical** (advanced, patterns, best practices): Load learning/knowledge-base/{lang}/ + learning/best-practices/{lang}/

## Resources

**Language Standards**: [rust-code-quality](./rust-code-quality.md) | [typescript-standards](./typescript-standards.md) | [python-standards](./python-standards.md) | [go-standards](./go-standards.md) | [java-standards](./java-standards.md)

**Style Guides**: learning/style-guides/{rust,typescript,python,go,java,kotlin,dart,php}.md

**Boilerplates**: learning/boilerplates/{rust,typescript,python,go,java,kotlin,flutter,php}-*

**Knowledge Base**: learning/knowledge-base/{rust,typescript,python,go,java,kotlin,php}/
