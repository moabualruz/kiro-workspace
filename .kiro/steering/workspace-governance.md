---
inclusion: always
---

# Workspace Governance Steering

**Purpose**: High-level guidance for workspace organization, project isolation, and spec-driven execution. Ensures consistent governance across all projects and prevents cross-project coupling. For comprehensive details, see [Workspace Governance Guide](../../best-practices/workspace-governance/).

---

## Core Principles

1. **Project Isolation by Default**: Each project in `/projects/` is completely independent with its own codebase, specs, and standards. Never assume dependencies exist between projects. Treat each project as a separate entity unless explicitly documented otherwise.

2. **Spec-Driven Execution**: Always work from specs when available. Read phases in order: discovery → requirements → design → tasks. Never skip phases or work out of order. Specs define what to build and how to build it; follow them as the source of truth.

3. **Explicit Sharing Only**: Shared resources in `/shared/` are opt-in only. Default assumption is no sharing. Only create shared resources when explicitly requested. Document all sharing decisions in `/shared/README.md` with clear rationale.

4. **Per-Project Context**: Each project has its own `.kiro/specs/<project>/` directory, architecture decisions, and implementation standards. Never apply one project's patterns to another without explicit approval. Respect project-specific context and constraints.

5. **No Implicit Dependencies**: Cross-project dependencies must be explicitly documented in project READMEs. Never assume a project can use code from another project. Treat all projects as independent unless proven otherwise.

---

## Quick Reference

| Scenario | Action | When to Apply |
|----------|--------|---------------|
| **Starting work on a project** | Check if `.kiro/specs/<project>/` exists; read discovery → requirements → design → tasks in order | Before any implementation |
| **Sharing code between projects** | Document in `/shared/README.md` with rationale; only create shared resources when explicitly requested | When multiple projects need identical code |
| **Adding cross-project dependency** | Document in both project READMEs; get explicit approval; verify no circular dependencies | Only when absolutely necessary |
| **Creating new project** | Place in `/projects/<project-name>/`; create `.kiro/specs/<project-name>/` if needed; assume complete independence | When starting a new project |
| **Modifying existing project** | Check project-specific specs and standards first; never apply workspace-wide patterns without verification | Before making changes to any project |

---

## When to Apply

- ✅ **Always**: Treat projects as independent; verify no implicit dependencies
- ✅ **Always**: Follow spec phases in order when specs exist
- ✅ **Always**: Document sharing decisions explicitly
- ✅ **Before Implementation**: Read all spec phases (discovery, requirements, design, tasks)
- ❌ **Never**: Assume one project can use another's code without documentation
- ❌ **Never**: Skip spec phases or work out of order
- ❌ **Never**: Create shared resources without explicit request

---

## See Also

- **Workspace Governance Guide**: [best-practices/workspace-governance/](../../best-practices/workspace-governance/) - Comprehensive patterns and decision trees
- **Specification Process**: [.kiro/steering/specification-process.md](./specification-process.md) - Spec-driven development workflow
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns and module organization
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement and testing

---

**For detailed guidance, examples, implementation details, and best practices, see the [Workspace Governance Guide](../../best-practices/workspace-governance/).**

