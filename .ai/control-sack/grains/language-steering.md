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

- **Specific Language** (rust, python, typescript, go, java): Load {lang}-standards.md + ../../learning/style-guides/{lang}.md + ../../learning/knowledge-base/{lang}/comprehensive-guide.md
- **New Project** (new project, scaffold, create): Load ../../learning/boilerplates/{lang}-*/README.md + ../../learning/best-practices/project-structures/{lang}*
- **Deep Technical** (advanced, patterns, best practices): Load ../../learning/knowledge-base/{lang}/comprehensive-guide.md + ../../learning/best-practices/rust/ (for Rust only)

## Resources

**Language Standards**: [rust-code-quality](./rust-code-quality.md) | [typescript-standards](./typescript-standards.md) | [python-standards](./python-standards.md) | [go-standards](./go-standards.md) | [java-standards](./java-standards.md)

**Style Guides**: learning/style-guides/CODING-STANDARDS.md, learning/style-guides/file-naming.md, ../../learning/style-guides/rust.md, ../../learning/style-guides/typescript.md, ../../learning/style-guides/python.md, ../../learning/style-guides/go.md, ../../learning/style-guides/java.md, ../../learning/style-guides/kotlin.md, ../../learning/style-guides/dart.md, ../../learning/style-guides/php.md

**Boilerplates**: ../../learning/boilerplates/rust-workspace/README.md, ../../learning/boilerplates/rust-simple-cli/README.md, ../../learning/boilerplates/rust-plugin-system/README.md, ../../learning/boilerplates/rust-library/README.md, ../../learning/boilerplates/rust-gpui/README.md, ../../learning/boilerplates/rust-ecs-application/README.md, ../../learning/boilerplates/rust-event-driven/README.md, ../../learning/boilerplates/rust-complex-cli/README.md, ../../learning/boilerplates/rust-cli-with-config/README.md, ../../learning/boilerplates/rust-axum/README.md, ../../learning/boilerplates/rust-async-cli/README.md, ../../learning/boilerplates/rust-actix/README.md, ../../learning/boilerplates/typescript-nestjs/README.md, ../../learning/boilerplates/typescript-nestjs-enterprise/README.md, ../../learning/boilerplates/python-fastapi/README.md, ../../learning/boilerplates/python-fastapi-enterprise/README.md, ../../learning/boilerplates/python-django/README.md, ../../learning/boilerplates/python-flask/README.md, ../../learning/boilerplates/go-gin/README.md, ../../learning/boilerplates/go-fiber/README.md, ../../learning/boilerplates/go-echo/README.md, ../../learning/boilerplates/java-spring-boot/README.md, ../../learning/boilerplates/java-spring-boot-enterprise/README.md, ../../learning/boilerplates/java-quarkus/README.md, ../../learning/boilerplates/java-micronaut/README.md, ../../learning/boilerplates/kotlin-spring-boot/README.md, ../../learning/boilerplates/kotlin-spring-boot-enterprise/README.md, ../../learning/boilerplates/kotlin-ktor/README.md, ../../learning/boilerplates/flutter-dart/README.md, ../../learning/boilerplates/flutter-melos-monorepo/README.md, ../../learning/boilerplates/php-symfony/README.md

**Knowledge Base**: ../../learning/knowledge-base/rust/comprehensive-guide.md, ../../learning/knowledge-base/typescript/comprehensive-guide.md, ../../learning/knowledge-base/python/comprehensive-guide.md, ../../learning/knowledge-base/go/comprehensive-guide.md, ../../learning/knowledge-base/java/comprehensive-guide.md, ../../learning/knowledge-base/kotlin/comprehensive-guide.md, ../../learning/knowledge-base/php/comprehensive-guide.md
