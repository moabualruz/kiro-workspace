---
inclusion: always
---

# Architecture Standards Steering

**Purpose**: High-level guidance for architecture patterns, workspace organization, and system design standards. For comprehensive details, see [Architecture Standards Guide](../../knowledge-base/architecture/).

---

## Core Principles

1. **Project Isolation by Default**: Each project under `/projects/` is completely independent; shared resources only created when explicitly requested. Never assume cross-project dependencies exist.
2. **Metadata-Driven Design**: Use metadata and configuration as source of truth; avoid implicit assumptions and magic behavior. All constraints should be explicit and discoverable.
3. **Deterministic Generation**: All code generation must be reproducible and produce consistent results across runs. Same input → identical output, always.
4. **Governance Enforcement**: Enforce workspace rules consistently; make all constraints explicit and auditable. Rules defined in `.kiro/steering/` apply uniformly.
5. **Rust-First Implementation**: Leverage Rust's type system, ownership model, and performance for core tools; prioritize safety and correctness over convenience.

---

## Workspace Architecture

| Aspect | Standard | Details |
|--------|----------|---------|
| **Project Structure** | `/projects/` for all project code | Each project is isolated; no implicit cross-project dependencies. Treat each project as independent unless explicitly instructed to share. |
| **Shared Resources** | `/shared/` for opt-in sharing | Only created when explicitly requested; document all sharing decisions. Default assumption: no sharing. |
| **Boilerplates** | `/boilerplates/` for scaffolding | Technology-specific project templates with consistent structure. Use to scaffold new projects; customize as needed. |
| **Templates** | `/templates/` for code generation | Language-specific code templates with placeholder support. Always validate generated code before writing. |
| **Configuration** | `.kiro/` for workspace config | Specs, steering, and settings; per-project specs in `.kiro/specs/<project>/`. Steering files apply workspace-wide. |
| **Documentation** | Distributed by type | Best practices, knowledge base, style guides, operations guides. Link to comprehensive guides; don't duplicate content in steering. |

---

## Rust Module Organization

| Pattern | Use Case | When to Apply |
|---------|----------|---------------|
| **Re-Export Public Types** | Every module's `mod.rs` re-exports public types from submodules | Always. Enables `use crate::generation::Template` instead of `crate::generation::templates::Template`. |
| **Simplified Imports** | Clean public API without exposing internal structure | Always for public modules. Internal modules can skip if not part of public API. |
| **Prelude Pattern** | Convenience imports for commonly-used types | Use for modules with 5+ commonly-imported types. Example: `pub mod prelude { pub use super::*; }` |
| **Error Types** | Always re-export at module level | Always. Enables `use crate::generation::Error` instead of `crate::generation::error::Error`. |
| **Leaf Modules** | Single file with no submodules | Use when module has <3 related items. Otherwise create submodules with re-exports. |

---

## Code Generation and Templates

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Placeholder Support** | Support all name case variations | `{{Name}}`, `{{name}}`, `{{NAME}}`, `{{name-kebab}}`, `{{name_snake}}`, `{{NamePascal}}`, `{{nameCamel}}`. Always provide all variations. |
| **Determinism** | Reproducible output, always | Same input → identical output. Never include timestamps, random data, or environment-specific values in generated code. |
| **Language Support** | Multi-language templates | TypeScript, Python, Rust, Kotlin, Java, Go, PHP, Dart. Choose template based on target language. |
| **Template Organization** | By domain and language | `templates/domain/entity/`, `templates/application/`, `templates/infrastructure/`. Organize for discoverability. |
| **Validation** | Validate before writing | Always validate generated code syntax and schema before writing to disk. Provide clear error messages with context. |
| **Idempotency** | Safe to run multiple times | Generating same template twice should produce identical results. Support overwrite and merge modes. |

---

## API and Interface Design

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **CLI Design** | User-friendly, composable | Support both interactive and parameter modes. Work well with pipes and other CLI tools. Provide sensible defaults. |
| **Error Messages** | Clear and actionable | Include context, suggestions, and links to documentation. Never output raw stack traces to users. |
| **Output Formats** | Multiple format support | JSON for automation, human-readable text for CLI, structured logs for analysis. Default to human-readable. |
| **Versioning** | Semantic versioning | Major.Minor.Patch; document breaking changes clearly. Maintain backward compatibility within major versions. |
| **Backward Compatibility** | Never remove/rename fields | Add new fields with defaults; provide migration guides for breaking changes. Deprecate before removing. |
| **Help and Documentation** | Comprehensive and discoverable | Every command should have `--help`. Include examples. Link to detailed documentation. |

---

## Governance and Constraints

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Audit Trail** | All operations auditable | Log all significant operations with timestamps and context. Enable compliance and debugging. Store logs persistently. |
| **Workspace Rules** | Explicit and enforced | Define in `.kiro/steering/`. Apply consistently across all projects. Never make implicit assumptions. |
| **Approval Workflow** | Human approval required | Significant changes require explicit developer approval before execution. Provide clear diffs and impact analysis. |
| **Security** | Defense in depth | Prevent cross-project contamination. Validate all inputs. Handle sensitive data carefully. Never log secrets. |
| **Extensibility** | Plugin-ready design | Support custom generators, validators, and pipelines. Document extension points clearly. Provide examples. |
| **Constraints** | Make explicit, not implicit | All workspace constraints should be discoverable in steering files or configuration. No magic behavior. |

---

## Decision Guide for AI Assistants

### When to Share Code Between Projects

**Default**: Don't share. Each project is independent.

**Share only when**:

- Explicitly requested by user
- Code is truly generic and language-agnostic
- Sharing is documented in `.kiro/steering/` or project specs
- No circular dependencies are created
- Shared code has clear ownership and versioning

**Never share**:

- Project-specific business logic
- Configuration or secrets
- Generated code (regenerate in each project)
- Language-specific implementations

### When to Create New Modules vs. Leaf Files

**Create a module** (directory with `mod.rs`) when:

- You have 3+ related items
- Items will have submodules
- You want to control public API with re-exports

**Use a leaf file** when:

- You have 1-2 related items
- No submodules needed
- Simple, self-contained functionality

### When to Use Templates vs. Boilerplates

**Use boilerplates** to:

- Scaffold new projects quickly
- Establish consistent project structure
- Provide language-specific setup

**Use templates** to:

- Generate code within existing projects
- Maintain consistency across similar components
- Support multiple languages/frameworks

### When to Add to Steering vs. Comprehensive Guides

**Add to steering** when:

- Guidance applies workspace-wide
- Decision criteria are needed
- Quick reference is valuable
- Guidance is stable and unlikely to change

**Link to comprehensive guides** for:

- Detailed implementation examples
- Step-by-step tutorials
- Language-specific patterns
- Troubleshooting and edge cases

---

## See Also

- **Architecture Patterns**: [knowledge-base/architecture/](../../knowledge-base/architecture/)
- **API Design**: [best-practices/api-design/](../../best-practices/api-design/)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)
- **Specification-Driven Development**: [.kiro/steering/specification-process.md](./specification-process.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Architecture Standards Guide](../../knowledge-base/architecture/).**
