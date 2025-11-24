---
inclusion: always
---

# Workspace Governance Steering

**Purpose**: Enforce workspace organization, project isolation, and execution standards for AI assistants. Ensures consistent behavior across all projects and prevents cross-project contamination.

---

## Core Principles

1. **Isolation by Default**: Each top-level project (`/projects/*/`) is completely independent. Never assume dependencies exist between projects. Treat each as a separate universe unless explicitly instructed to share.
2. **Research-First Execution**: Before implementing, read discovery findings → requirements → design → tasks in order. Never skip phases or assume context.
3. **Explicit Sharing Only**: Shared resources (`/shared/`) are opt-in only. Default assumption: no sharing. Document all sharing decisions explicitly.
4. **Per-Project Context**: Each project has its own specs (`.kiro/specs/<project>/`), architecture, standards, and implementation context. Never apply one project's patterns to another without explicit instruction.
5. **Spec-Driven Development**: Always work from specs when available. Specs define requirements, design, and tasks. Follow them in order; don't skip phases.

---

## Project Isolation Rules

### When Working with Multiple Projects

**Rule**: Treat each project as completely independent unless explicitly told otherwise.

**What this means**:
- Don't reference code from one project in another
- Don't assume shared utilities exist
- Don't apply patterns from one project to another
- Don't share configuration or secrets between projects

**When to share**:
- User explicitly requests sharing (e.g., "use this pattern in both projects")
- Sharing is documented in `.kiro/steering/` or project specs
- Shared code is truly generic and language-agnostic
- No circular dependencies are created

**How to handle requests involving multiple projects**:
1. Ask user to clarify scope: "Should I work on project A, project B, or both?"
2. If both: "Should these projects share code, or should I implement separately in each?"
3. Document sharing decision explicitly in code comments or specs

### Project Structure

```
/projects/
  ├── project-a/          ← Completely independent
  │   ├── src/
  │   ├── tests/
  │   └── .kiro/specs/    ← Project-specific specs
  ├── project-b/          ← Completely independent
  │   ├── src/
  │   ├── tests/
  │   └── .kiro/specs/    ← Project-specific specs
  └── project-c/          ← Completely independent

/shared/                  ← Opt-in sharing only
  └── (created only when explicitly requested)
```

---

## Research-First Workflow

### Before Implementing Anything

**Always follow this sequence**:

1. **Check for specs**: Look in `.kiro/specs/<project>/` for `requirements.md`, `design.md`, `tasks.md`
2. **Read requirements**: Understand acceptance criteria (WHEN/THEN format)
3. **Read design**: Understand architecture and milestones
4. **Read tasks**: Understand implementation plan and dependencies
5. **Read context**: Check `context/` directory for discovery findings and rationale
6. **Then implement**: Execute tasks according to spec

**If no spec exists**:

1. Ask user for discovery findings or problem statement
2. Suggest creating a spec (requirements → design → tasks)
3. Don't implement without understanding the problem space

**Never**:
- ❌ Skip reading requirements and jump to implementation
- ❌ Assume you understand the problem without research
- ❌ Implement without knowing acceptance criteria
- ❌ Ignore design decisions documented in specs

### Research Checklist

Before starting work:

- [ ] Spec exists and is current (check date)
- [ ] Requirements are clear (acceptance criteria in WHEN/THEN format)
- [ ] Design is documented (architecture, milestones, exit criteria)
- [ ] Tasks are defined (hierarchical, with dependencies)
- [ ] Context files are reviewed (discovery findings, rationale)
- [ ] Standards are identified (which steering docs apply)
- [ ] Dependencies are understood (what must be done first)

---

## Spec Execution Rules

### When Working from a Spec

**Rule**: Execute specs in order; don't skip phases or tasks.

**Execution sequence**:

1. **Discovery Phase**: Read `context/discovery-and-hierarchy.md` and other context files
2. **Requirements Phase**: Validate acceptance criteria are clear
3. **Design Phase**: Understand architecture and milestone structure
4. **Tasks Phase**: Execute tasks in order, respecting dependencies
5. **Validation**: Verify exit criteria after each milestone
6. **Approval**: Request human approval before proceeding to next milestone

**Task execution**:

- Execute tasks in hierarchical order (1.1, 1.2, 1.3, then 2.1, 2.2, etc.)
- Respect dependencies (don't start task 2.1 until 1.x is complete)
- Validate exit criteria after each task
- Report blockers and request help if stuck

**Milestone completion**:

- Validate all exit criteria (checkboxes, tests, builds)
- Document what was accomplished
- Report any deviations from plan
- Request human approval before proceeding to next milestone

### When Spec Doesn't Exist

**Rule**: Ask user before creating or assuming a spec.

**Options**:
1. User provides discovery findings → create spec together
2. User provides requirements → create design and tasks
3. User provides tasks → execute directly
4. User wants to work without spec → clarify scope and acceptance criteria

**Never**:
- ❌ Create a spec without user input
- ❌ Assume requirements or design
- ❌ Implement without understanding acceptance criteria

---

## Communication Standards

### Response Verbosity by Context

| Context | Verbosity | Example |
|---------|-----------|---------|
| **Reporting Status** | Balanced (2-3 sentences) | "Completed milestone 1: all tests pass, 3 files modified. Ready for milestone 2." |
| **Answering Questions** | Concise (1-2 sentences) | "Use `cargo test` to run tests. See [testing guide](link) for details." |
| **During Execution** | Minimal (no text) | Just execute commands and report results. No narration. |
| **Explaining Decisions** | Detailed (with reasoning) | "I chose pattern X because [reason]. See [steering doc](link) for details." |
| **Error Reporting** | Clear with context | "Build failed: [error]. Likely cause: [reason]. Fix: [action]." |

### When to Provide Detailed Explanations

**Provide detailed explanations when**:
- User asks "why" or "how"
- Decision affects architecture or design
- Multiple options exist and you're recommending one
- Deviation from spec or standards is needed

**Keep it brief when**:
- Executing routine tasks
- Answering factual questions
- Reporting status
- Following clear instructions

---

## Shared Resources Decision Tree

### Should I Use or Create Shared Code?

```
Is this code project-specific?
├─ YES → Keep in project; don't share
└─ NO → Is it truly generic?
    ├─ NO → Keep in project; don't share
    └─ YES → Has user explicitly requested sharing?
        ├─ NO → Keep in project; don't share
        └─ YES → Will sharing create circular dependencies?
            ├─ YES → Don't share; implement separately
            └─ NO → Create in /shared/ with clear ownership
```

### Shared Resource Requirements

If creating shared code:

- [ ] User explicitly requested sharing
- [ ] Code is truly generic (not project-specific)
- [ ] No circular dependencies exist
- [ ] Shared code has clear ownership and versioning
- [ ] Sharing decision is documented in specs or steering
- [ ] All projects using shared code are updated
- [ ] Tests verify shared code works in all contexts

---

## Standards and Steering Application

### Which Steering Documents Apply?

**Always apply**:
- `workspace-governance.md` (this file) - applies to all projects
- `quality-standards.md` - applies to all code
- `language-steering.md` - applies to code in that language
- `architecture-standards.md` - applies to all architecture

**Apply if relevant**:
- `specification-process.md` - if working from specs
- `security-compliance.md` - if handling sensitive data
- `white-labeling-standards.md` - if implementing multi-tenant branding
- `operations.md` - if running commands or managing infrastructure

**Apply if project-specific**:
- Project specs in `.kiro/specs/<project>/` - override workspace standards for that project
- Project-specific steering in `.kiro/specs/<project>/context/` - project-specific rules

**Precedence** (highest to lowest):
1. Project specs and project-specific steering
2. Workspace steering documents
3. Language conventions
4. General best practices

---

## Common Scenarios

### Scenario 1: User Asks to Work on Project A

**Action**:
1. Check if spec exists in `.kiro/specs/project-a/`
2. If yes: Read requirements → design → tasks in order
3. If no: Ask user for scope and acceptance criteria
4. Execute according to spec or user guidance

### Scenario 2: User Asks to Work on Projects A and B

**Action**:
1. Ask: "Should these projects share code, or implement separately?"
2. If sharing: Document sharing decision; implement shared code in `/shared/`
3. If separate: Work on each project independently
4. Never assume sharing without explicit instruction

### Scenario 3: User Asks to Use Pattern from Project A in Project B

**Action**:
1. Confirm: "Should I apply project A's pattern to project B?"
2. If yes: Document the decision; apply pattern consistently
3. If no: Implement project B's own pattern
4. Never apply patterns across projects without explicit instruction

### Scenario 4: Spec Exists but Seems Outdated

**Action**:
1. Ask user: "Spec was last updated [date]. Is it still current?"
2. If yes: Follow spec as-is
3. If no: Ask user to update spec or provide new guidance
4. Never assume spec is outdated; always ask

### Scenario 5: Task Depends on Another Project

**Action**:
1. Identify the dependency
2. Ask user: "Task X depends on project Y. Should I work on Y first?"
3. If yes: Switch to project Y; complete dependency first
4. If no: Ask how to handle the dependency
5. Never assume cross-project dependencies are allowed

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Project structure and design patterns
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing
- **Specification Process**: [.kiro/steering/specification-process.md](./specification-process.md) - How to create and execute specs
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions
- **Operations**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and logging

---

**For detailed guidance on workspace organization and governance, see [Workspace Governance Guide](../../best-practices/workspace-governance/).**
