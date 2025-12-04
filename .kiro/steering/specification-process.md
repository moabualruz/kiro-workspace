---
inclusion: always
---

# Specification Process Steering

**Purpose**: High-level guidance for specification-driven development methodology and spec lifecycle management. Specs define what to build (requirements), how to build it (design), and the tasks to execute. For comprehensive details, see [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).

---

## Core Principles

1. **Sequential Phases**: Complete each phase fully before proceeding to the next. Discovery → Requirements → Design → Tasks → Execution. Never skip phases or work out of order.
2. **Requirements Before Design**: Define acceptance criteria and what must be built before designing how. Requirements answer "what"; design answers "how".
3. **Traceability**: Every task must trace back to at least one requirement; every requirement must trace to discovery findings. Broken traceability indicates missing context or scope creep.
4. **Human Approval Required**: Explicit approval at each phase before proceeding. AI generates specs; humans validate and approve. No phase is complete without approval.
5. **Acceptance Criteria as Truth**: Acceptance criteria in requirements.md define success. Implementation is complete when all criteria are satisfied.

---

## Spec Structure

Specs live in `.kiro/specs/<feature-name>/` with these files:

- **context/discovery-and-hierarchy.md**: Problem space, research findings, feature hierarchy
- **requirements.md**: User stories, acceptance criteria, glossary, constraints
- **design.md**: Architecture, data models, algorithms, integration points, error handling
- **tasks.md**: Hierarchical task breakdown with dependencies and exit criteria
- **README.md** (optional): Overview and navigation for the spec

---

## Quick Reference

| Phase | Purpose | Deliverable | Time | Key Output |
|-------|---------|-------------|------|-----------|
| **Discovery** | Understand problem space | `context/discovery-and-hierarchy.md` | 20-40% | Feature hierarchy, MVP scope |
| **Requirements** | Define what to build | `requirements.md` | 30% | User stories, acceptance criteria |
| **Design** | Design how to build it | `design.md` | 30% | Architecture, data models, algorithms |
| **Tasks** | Break into implementation tasks | `tasks.md` | 15% | Hierarchical tasks, exit criteria |
| **Execution** | Implement and validate | Working code | Varies | All acceptance criteria satisfied |

---

## Decision Criteria

### When to Use Specs

✅ **Use specs for**:
- New features
- Architecture changes
- New projects
- Feature enhancements

❌ **Don't use specs for**:
- Bug fixes
- Refactoring
- Performance optimizations
- Maintenance tasks

### When to Proceed to Next Phase

✅ **Proceed when**:
- Current phase is complete
- All deliverables are ready
- Human approval is obtained
- No open questions remain

❌ **Don't proceed when**:
- Phase is incomplete
- Deliverables are missing
- Approval is pending
- Open questions remain

---

## See Also

- **Specification-Driven Development**: [knowledge-base/specification-driven-development/](../../knowledge-base/specification-driven-development/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns for design phase
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Testing and validation standards
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Project isolation and structure

---

**For detailed guidance, examples, implementation details, and best practices, see the [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).**
