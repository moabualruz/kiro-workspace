---
inclusion: always
---

# Architecture Standards Steering

**Purpose**: High-level guidance for architecture patterns, workspace organization, and system design standards. For comprehensive details, see [Architecture Standards Guide](../../knowledge-base/architecture/).

---

## Core Principles

1. **Project Isolation by Default**: Each project under `/projects/` is completely independent; shared resources only created when explicitly requested.
2. **Metadata-Driven Design**: Use metadata and configuration as source of truth; avoid implicit assumptions and magic behavior.
3. **Deterministic Generation**: All code generation must be reproducible. Same input → identical output, always.
4. **Governance Enforcement**: Enforce workspace rules consistently; make all constraints explicit and auditable.
5. **Rust-First Implementation**: Leverage Rust's type system, ownership model, and performance for core tools.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Project Structure** | `/projects/` for all code; each project independent | All new projects |
| **Shared Resources** | `/shared/` for opt-in sharing only; document in README | Only when explicitly requested |
| **Code Generation** | Deterministic output; no timestamps/random data; support all name cases | All generated code |
| **Module Organization** | Re-export public types in `mod.rs`; clean public APIs | All Rust projects |
| **Error Handling** | Explicit error types with `thiserror`; no generic `String` errors | All public APIs |
| **Configuration** | YAML format; runtime → project → user → defaults hierarchy | All configurable systems |
| **Dependency Boundaries** | Respect layering: Interfaces → Application → Domain | All multi-layer projects |
| **Testing** | Unit tests in `src/`, integration tests in `tests/` | All projects |

---

## Decision Criteria

### When to Create Shared Resources

✅ **Create shared resources when**:
- Multiple projects need identical code
- Explicitly requested by project owners
- No circular dependencies created
- Documented in `/shared/README.md`

❌ **Don't create shared resources for**:
- Code used by single project
- Language-specific implementations
- Project-specific utilities
- Experimental or unstable code

### When to Use Configuration

✅ **Use configuration for**:
- Language-specific behavior
- Runtime customization
- Multi-tenant settings
- Feature flags
- Deployment-specific values

❌ **Don't use configuration for**:
- Core business logic
- Security-critical decisions
- Performance-sensitive code paths
- Compile-time constants

---

## See Also

- **Architecture Patterns**: [knowledge-base/architecture/](../../knowledge-base/architecture/) - Comprehensive patterns and examples
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Agent Architecture**: [.kiro/steering/agent-architecture.md](./agent-architecture.md) - Agent design patterns
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Workspace organization
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement

---

**For detailed guidance, examples, implementation details, and best practices, see the [Architecture Standards Guide](../../knowledge-base/architecture/).**
