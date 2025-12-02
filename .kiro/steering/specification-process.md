---
inclusion: always
---

# Specification Process Steering

**Purpose**: High-level guidance for specification-driven development methodology and spec lifecycle management. Specs define what to build (requirements), how to build it (design), and the tasks to execute. For comprehensive details, see [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).

---

## Core Principles

1. **Sequential Phases**: Complete each phase fully before proceeding to the next. Discovery → Requirements → Design → Tasks → Execution. Never skip phases or work out of order.

2. **Requirements Before Design**: Define acceptance criteria and what must be built before designing how. Requirements answer "what"; design answers "how". Mixing them causes rework.

3. **Traceability**: Every task must trace back to at least one requirement; every requirement must trace to discovery findings. Broken traceability indicates missing context or scope creep.

4. **Human Approval Required**: Explicit approval at each phase before proceeding. AI generates specs; humans validate and approve. No phase is complete without approval.

5. **Acceptance Criteria as Truth**: Acceptance criteria in requirements.md define success. Implementation is complete when all criteria are satisfied. Use criteria to validate exit conditions.

---

## Spec Structure and File Organization

Specs live in `.kiro/specs/<feature-name>/` with these files:

- **context/discovery-and-hierarchy.md**: Problem space, research findings, feature hierarchy
- **requirements.md**: User stories, acceptance criteria, glossary, constraints
- **design.md**: Architecture, data models, algorithms, integration points, error handling
- **tasks.md**: Hierarchical task breakdown with dependencies and exit criteria
- **README.md** (optional): Overview and navigation for the spec

Each file builds on previous phases. Requirements reference discovery findings. Design references requirements. Tasks reference design decisions.

---

## Phase Workflow

### Phase 1: Discovery (20-40% of spec time)

**Purpose**: Understand the problem space, research existing solutions, define scope.

**Deliverable**: `context/discovery-and-hierarchy.md`

**Key Activities**:
- Research similar products and existing solutions
- Identify user personas and use cases
- Define feature hierarchy (MVP → Phase 2 → Phase 3)
- Document constraints and dependencies
- Establish glossary of domain terms

**AI Assistant Guidance**:
- Ask clarifying questions about the problem space
- Research existing solutions and document findings
- Propose feature hierarchy with clear MVP scope
- Identify risks and dependencies early
- Wait for human approval before proceeding to requirements

### Phase 2: Requirements (30% of spec time)

**Purpose**: Define what must be built using acceptance criteria and user stories.

**Deliverable**: `requirements.md`

**Key Activities**:
- Write user stories in "As a [role], I want [feature], so that [benefit]" format
- Define acceptance criteria for each requirement (WHEN/THEN format)
- Document constraints, assumptions, and dependencies
- Create glossary of domain-specific terms
- Prioritize requirements (MUST/SHOULD/COULD)

**AI Assistant Guidance**:
- Generate user stories from discovery findings
- Create acceptance criteria that are testable and specific
- Ensure each requirement has clear success conditions
- Document assumptions and constraints explicitly
- Wait for human approval before proceeding to design

**Acceptance Criteria Format**:
```
WHEN [condition] THEN [expected outcome]
WHEN [condition] THEN [expected outcome]
```

### Phase 3: Design (30% of spec time)

**Purpose**: Create technical design and architecture to satisfy requirements.

**Deliverable**: `design.md`

**Key Activities**:
- Design system architecture and module structure
- Define data models and type definitions
- Specify algorithms and key logic
- Document integration points and dependencies
- Plan error handling and edge cases
- Design for testability

**AI Assistant Guidance**:
- Propose architecture that satisfies all requirements
- Define data models with clear ownership and lifecycle
- Specify algorithms with complexity analysis
- Document integration points and contracts
- Plan error handling for each acceptance criterion
- Wait for human approval before proceeding to tasks

**Design Validation**:
- Every acceptance criterion must map to design decisions
- Every design decision must trace back to requirements
- Error handling must cover all failure modes
- Integration points must be explicit and documented

### Phase 4: Tasks (15% of spec time)

**Purpose**: Break design into hierarchical implementation tasks.

**Deliverable**: `tasks.md`

**Key Activities**:
- Create hierarchical task breakdown (parent → child tasks)
- Define task dependencies and ordering
- Specify exit criteria for each task (how to validate completion)
- Estimate effort and identify critical path
- Identify testing requirements for each task

**AI Assistant Guidance**:
- Break design into concrete, implementable tasks
- Define clear dependencies between tasks
- Specify exit criteria that validate task completion
- Ensure each task has a single clear purpose
- Wait for human approval before proceeding to execution

**Task Structure**:
```
Task 1: [Parent Task]
  - Task 1.1: [Child Task]
    - Exit Criteria: [How to validate completion]
  - Task 1.2: [Child Task]
    - Exit Criteria: [How to validate completion]
```

### Phase 5: Execution (Varies)

**Purpose**: Implement according to spec and validate against acceptance criteria.

**Key Activities**:
- Implement tasks in dependency order
- Validate each task against exit criteria
- Run acceptance tests against requirements
- Document any deviations from spec
- Obtain approval when complete

**AI Assistant Guidance**:
- Implement tasks according to design
- Validate each task against exit criteria before moving to next
- Run acceptance tests to verify requirements are met
- Flag any issues or deviations from spec
- Request approval when all exit criteria are satisfied

---

## Quick Reference: When to Use Specs

| Scenario | Use Spec? | Why |
|----------|-----------|-----|
| **New feature** | ✅ Yes | Specs ensure alignment before implementation |
| **Bug fix** | ❌ No | Bugs are fixed directly; no spec needed |
| **Refactoring** | ❌ No | Refactoring maintains behavior; no spec needed |
| **Architecture change** | ✅ Yes | Major changes need discovery and design phases |
| **Performance optimization** | ❌ No | Optimizations are targeted; no spec needed |
| **New project** | ✅ Yes | Projects need full spec from discovery to execution |
| **Feature enhancement** | ✅ Yes | Enhancements need requirements and design |

---

## Common Pitfalls to Avoid

- ❌ **Skipping discovery**: Leads to incomplete requirements and rework
- ❌ **Mixing requirements and design**: Causes confusion about what vs. how
- ❌ **Vague acceptance criteria**: Makes it impossible to validate completion
- ❌ **No traceability**: Tasks don't connect to requirements; scope creep occurs
- ❌ **Proceeding without approval**: Wastes time on wrong direction
- ❌ **Changing spec during execution**: Causes rework and delays
- ❌ **No exit criteria**: Tasks are never truly complete; endless refinement

---

## See Also

- **Specification-Driven Development**: [knowledge-base/specification-driven-development/](../../knowledge-base/specification-driven-development/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns for design phase
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Testing and validation standards
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Project isolation and structure

---

**For detailed guidance, examples, implementation details, and best practices, see the [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).**
