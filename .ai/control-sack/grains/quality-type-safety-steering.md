# Quality Type Safety Steering

**Command**: Enforce strict typing. Eliminate `any` types. Use language type systems effectively. Validate types at compile time.

## Standards

**Type Safety Requirements**:
- TypeScript: Strict mode enabled, no `any` types, explicit return types
- Python: Use type hints, mypy strict mode
- Rust: Leverage compiler type checking, avoid `unsafe`
- Go: Use interfaces, avoid `interface{}`
- Java: Generics, avoid raw types

**Enforcement**: CI type checking fails on errors. IDE shows type errors immediately.

## Rules

**Always Type**: Public APIs, function parameters, return values, data structures
**Never Use**: `any`, `Object`, raw types without justification
**Validation**: Compile-time type checking, runtime type guards where necessary
**Documentation**: Type definitions documented

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "types", "type safety", "typescript", "mypy", "type checking", "any types"

**Type Safety Enforcement**:
- Enable strict type checking in all languages
- Eliminate dynamic typing where possible
- Use appropriate type definitions
- Validate types in CI pipelines

## Conditional Loading

**Always Load**: When working with typed languages, setting up projects, establishing code quality

**Load When Needed** (trigger keywords in parentheses):
- **TypeScript Projects** (typescript, node, react): [typescript-standards.md](../typescript-standards.md) + ../../learning/knowledge-base/typescript/
- **Python Projects** (python, django, fastapi): [python-standards.md](../python-standards.md) + ../../learning/knowledge-base/python/
- **Rust Projects** (rust, cargo): [rust-code-quality.md](../rust-code-quality.md) + ../../learning/knowledge-base/rust/
- **CI/CD Setup** (CI, build, type checking): [operations.md](../operations.md) + ../../learning/operations/ci-examples/

## Resources

**Best Practices**: ../../learning/best-practices/code-quality/type-checking-standard.md
**Knowledge Base**: ../../learning/knowledge-base/typescript/comprehensive-guide.md, ../../learning/knowledge-base/python/comprehensive-guide.md, ../../learning/knowledge-base/rust/comprehensive-guide.md