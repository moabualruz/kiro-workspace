# Technology Standards

## Core Stack

**Development**: VS Code + Kiro IDE, latest stable toolchains, Windows-first cross-platform
**Configuration**: YAML (human), JSON (programmatic), language-native formats
**Version Control**: Git with conventional commits, branch protection, semantic versioning

## Architecture

**Module Organization**: Domain-driven structure, clean public APIs, language-native error handling
**Configuration**: Runtime → Project → User → Defaults hierarchy, schema validation, hot-reload
**Testing**: 70% unit, 20% integration, 10% E2E using language-native frameworks

## Quality Standards

**Code Quality**: Zero warnings, type safety, memory safety, performance profiling
**Security**: Input validation at boundaries, secrets in env vars, dependency scanning, least privilege
**Documentation**: API docs with examples, architecture decisions, troubleshooting guides

## Workflow

**CI/CD**: Build verification, comprehensive testing, code quality checks, automated releases
**Performance**: Regular benchmarks, profiling, metrics collection, regression detection
**Multi-Language**: Language idioms first, consistent patterns, standard toolchains

## Platform Support

**Windows**: CMD/PowerShell compatibility, NTFS permissions, Windows Terminal support
**Cross-Platform**: Conditional logic, path abstraction, platform-agnostic env vars

## Conditional Loading

**Always Load**: This file (core technology standards)

**Load When Needed** (trigger keywords in parentheses):
- **Language Work** (rust, python, typescript, go, java, language-specific): [language-steering.md](../grains/language-steering.md) + language-specific detailed steering
- **Architecture** (architecture, system design, patterns): [architecture-steering.md](../grains/architecture-steering.md)
- **Quality Issues** (warnings, errors, lint, test coverage, quality): [quality-steering.md](../grains/quality-steering.md)
- **Operations** (deploy, CI/CD, ops, build, release): [operations-steering.md](../grains/operations-steering.md)
- **Security** (security, auth, permissions, vulnerability): [security-steering.md](../grains/security-steering.md)

## See Also

**Core**: [product.md](./product.md) | [structure.md](./structure.md)

**Detailed** (conditional): [language-steering](../grains/language-steering.md) | [quality-steering](../grains/quality-steering.md) | [security-steering](../grains/security-steering.md) | [operations-steering](../grains/operations-steering.md) | [architecture-steering](../grains/architecture-steering.md)