---
inclusion: always
---

# Specification Process Steering

**Purpose**: High-level guidance for specification-driven development methodology and spec lifecycle management. For comprehensive details, see [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).

---

## Core Principles

1. **Discovery Before Requirements**: Research and understand problem space before writing requirements
2. **Requirements Before Design**: Define acceptance criteria and what must be built before designing how
3. **Design Before Tasks**: Create technical design and architecture before breaking into implementation tasks
4. **Human Approval Required**: Explicit approval at each phase before proceeding to next phase
5. **Traceability**: Every task must trace back to at least one requirement; every requirement must trace to discovery findings

---

## Spec File Structure

Specs are organized in `.kiro/specs/<project-name>/` with these core files:

| File | Purpose | Contains |
|------|---------|----------|
| `requirements.md` | Acceptance criteria and user stories | User stories with acceptance criteria, glossary, competitive context, priority levels |
| `design.md` | Technical architecture and approach | Architecture overview, design decisions, milestone structure, key activities, exit criteria |
| `tasks.md` | Actionable implementation plan | Hierarchical tasks with dependencies, time estimates, exit criteria, task checklists |
| `context/` | Discovery findings and research | Background research, problem analysis, decision rationale, context files |

### Requirements.md Structure

- **Introduction**: Problem statement and scope
- **Glossary**: Domain-specific terms and definitions
- **Requirements**: User stories with acceptance criteria (WHEN/THEN format)
  - Each requirement has: user story, acceptance criteria (numbered), competitive context, priority (MUST/SHOULD/COULD)
  - Acceptance criteria use WHEN/THEN format for clarity
  - Related context files linked for reference

### Design.md Structure

- **Overview**: High-level approach and philosophy
- **Architecture**: System design, component relationships, data flow
- **Milestones**: Sequential phases with dependencies and exit criteria
- **Detailed Design**: For each milestone: scope, key activities, exit criteria, design decisions

### Tasks.md Structure

- **Overview**: Implementation approach and time allocation
- **Milestone Dependencies**: Dependency graph showing sequential order
- **For Each Milestone**:
  - Duration, dependencies, status, context files
  - Exit criteria (checkboxes for validation)
  - Hierarchical tasks (1.1, 1.2, 1.3, etc.)
  - Each task has: description, adherence to standards, checklist items

---

## Spec Lifecycle

### Phase 1: Discovery (20-40% of total time)

**Goal**: Understand the problem space deeply before writing requirements.

**Activities**:
- Research existing solutions and patterns
- Analyze current state and pain points
- Identify constraints and dependencies
- Document findings in `context/discovery-and-hierarchy.md`
- Create glossary of domain terms

**Deliverable**: Discovery document with findings, context, and rationale for requirements

**AI Assistant Role**:
- Read existing documentation and codebase
- Identify patterns and standards that apply
- Research best practices for the domain
- Document findings with clear reasoning

### Phase 2: Requirements (30% of total time)

**Goal**: Define what must be built with clear acceptance criteria.

**Activities**:
- Transform discovery findings into user stories
- Write acceptance criteria in WHEN/THEN format
- Define glossary of terms
- Identify competitive context and priority
- Link to relevant standards and best practices

**Deliverable**: `requirements.md` with complete acceptance criteria

**AI Assistant Role**:
- Write user stories from discovery findings
- Create acceptance criteria that are testable and measurable
- Reference relevant standards and guidelines
- Ensure traceability to discovery findings

### Phase 3: Design (30% of total time)

**Goal**: Create technical design and architecture before implementation.

**Activities**:
- Design system architecture and components
- Plan milestone structure with dependencies
- Define exit criteria for each milestone
- Document design decisions and rationale
- Create detailed design for each milestone

**Deliverable**: `design.md` with architecture, milestones, and design decisions

**AI Assistant Role**:
- Design architecture based on requirements and standards
- Plan milestone sequence with clear dependencies
- Define measurable exit criteria (e.g., "cargo test passes")
- Document design decisions with rationale

### Phase 4: Tasks (15% of total time)

**Goal**: Break design into actionable implementation tasks.

**Activities**:
- Create hierarchical task structure (1.1, 1.2, 1.3, etc.)
- Estimate time for each task
- Define task dependencies
- Create checklists for each task
- Link tasks to requirements and design

**Deliverable**: `tasks.md` with complete implementation plan

**AI Assistant Role**:
- Break milestones into concrete tasks
- Create detailed checklists for each task
- Estimate realistic time for each task
- Ensure tasks are actionable and measurable

### Phase 5: Execution (varies)

**Goal**: Implement according to spec with human oversight.

**Activities**:
- Execute tasks in order, respecting dependencies
- Validate exit criteria after each milestone
- Get human approval before proceeding to next milestone
- Document any deviations from plan
- Update spec if requirements change

**AI Assistant Role**:
- Execute tasks according to spec
- Validate exit criteria (e.g., run tests, check compilation)
- Report status and blockers
- Request human approval before proceeding

### Phase 6: Archive (1-2 days after completion)

**Goal**: Transfer knowledge from spec to permanent documentation.

**Activities**:
- Extract key learnings and patterns
- Update relevant best practices guides
- Create or update architecture documentation
- Archive spec in version control
- Link from permanent docs to archived spec

**Deliverable**: Updated documentation and archived spec

**AI Assistant Role**:
- Identify reusable patterns and learnings
- Update best practices guides with new patterns
- Create architecture documentation
- Archive spec with completion summary

---

## Quick Reference: Spec Phases

| Phase | Duration | Purpose | Key Deliverable |
|-------|----------|---------|-----------------|
| **Discovery** | 20-40% | Understand problem space | `context/discovery-and-hierarchy.md` |
| **Requirements** | 30% | Define acceptance criteria | `requirements.md` with user stories |
| **Design** | 30% | Create technical design | `design.md` with architecture and milestones |
| **Tasks** | 15% | Break into implementation tasks | `tasks.md` with hierarchical tasks |
| **Execution** | Varies | Implement according to spec | Working code + validated exit criteria |
| **Archive** | 1-2 days | Transfer knowledge to permanent docs | Updated best practices and architecture docs |

---

## AI Assistant Decision Guide

### When Starting a New Spec

1. **Check if spec exists**: Look in `.kiro/specs/<project-name>/`
2. **If spec exists**: Read `requirements.md` → `design.md` → `tasks.md` in order
3. **If spec doesn't exist**: Ask user for discovery findings or start discovery phase
4. **Always read context files**: Check `context/` directory for background research

### When Reading a Spec

**Read in this order**:
1. `requirements.md` - Understand what must be built
2. `design.md` - Understand how it will be built
3. `tasks.md` - Understand the implementation plan
4. `context/` - Understand the reasoning and background

**Key things to extract**:
- Acceptance criteria (WHEN/THEN statements)
- Exit criteria (how to validate completion)
- Dependencies (what must be done first)
- Standards and best practices to follow
- Time estimates and milestone structure

### When Executing Tasks

1. **Validate dependencies**: Ensure all prerequisite tasks are complete
2. **Read task description**: Understand what needs to be done
3. **Check adherence requirements**: Follow referenced standards and guidelines
4. **Execute checklist items**: Complete each item in order
5. **Validate exit criteria**: Ensure task meets acceptance criteria
6. **Report status**: Document what was completed and any blockers

### When Requesting Approval

Before proceeding to next milestone:

1. **Validate all exit criteria**: Ensure all checkboxes are complete
2. **Run validation commands**: Execute tests, checks, builds as specified
3. **Document completion**: Summarize what was accomplished
4. **Report any deviations**: Note any changes from original plan
5. **Request human approval**: Ask user to approve before proceeding

---

## Spec Quality Checklist

### Requirements.md

- [ ] Introduction clearly states problem and scope
- [ ] Glossary defines all domain-specific terms
- [ ] Each requirement has a user story (As a..., I want..., so that...)
- [ ] Each requirement has numbered acceptance criteria
- [ ] Acceptance criteria use WHEN/THEN format
- [ ] Each requirement has competitive context
- [ ] Each requirement has priority (MUST/SHOULD/COULD)
- [ ] Related context files are linked
- [ ] Requirements are testable and measurable

### Design.md

- [ ] Overview explains high-level approach
- [ ] Architecture section shows system design
- [ ] Milestone structure is clear with dependencies
- [ ] Each milestone has scope, key activities, exit criteria
- [ ] Design decisions are documented with rationale
- [ ] Exit criteria are measurable (e.g., "cargo test passes")
- [ ] Design aligns with requirements
- [ ] Design follows relevant standards and best practices

### Tasks.md

- [ ] Overview explains implementation approach
- [ ] Milestone dependencies are clear
- [ ] Each milestone has duration, dependencies, status
- [ ] Each task has clear description
- [ ] Each task has "Adheres to" reference to standards
- [ ] Each task has detailed checklist items
- [ ] Tasks are actionable and measurable
- [ ] Time estimates are realistic
- [ ] Tasks trace back to requirements
- [ ] **Hierarchical task structure is correct** (see Task Hierarchy Pattern below)

---

## Task Hierarchy Pattern

All tasks.md files MUST follow a strict hierarchical structure where parent tasks exist for all subtasks. This ensures clear organization and dependency management.

### Hierarchy Rules

1. **Parent tasks have no dots**: Parent tasks are numbered 1, 2, 3, etc. (no decimal points)
2. **Subtasks have dots**: Subtasks are numbered 1.1, 1.2, 2.1, 2.2, etc. (with decimal points)
3. **Every fractional task must have a parent**: Task 1.1 requires parent task 1; task 2.3.4 requires parents 2.3 and 2
4. **Parent tasks are containers**: Parent tasks contain a description and list all subtasks
5. **Subtasks are actionable**: Subtasks contain specific, actionable work items
6. **Consistent indentation**: Use markdown list indentation to show hierarchy (parent at level 1, subtasks at level 2)
7. **Clear descriptions**: Parent tasks describe the overall goal; subtasks describe specific work

### Hierarchy Structure Example

```markdown
- [ ] 1. Parent Task Title (no dot in number)
  - Description of what this parent task accomplishes
  
  - [ ] 1.1 First subtask (dot in number)
    - Specific work item 1
    - Specific work item 2
    - _Requirements: REQ-1.1_
  
  - [ ] 1.2 Second subtask (dot in number)
    - Specific work item 1
    - Specific work item 2
    - _Requirements: REQ-1.2_

- [ ] 2. Another Parent Task (no dot in number)
  - Description of what this parent task accomplishes
  
  - [ ] 2.1 First subtask (dot in number)
    - Specific work item 1
    - _Requirements: REQ-2.1_
  
  - [ ] 2.2 Second subtask (dot in number)
    - Specific work item 1
    - _Requirements: REQ-2.2_
```

**Numbering Convention**:
- Parent tasks: `1`, `2`, `3`, etc. (integers only, no dots)
- Subtasks: `1.1`, `1.2`, `2.1`, `2.2`, etc. (with dots)
- Nested subtasks: `2.3.1`, `2.3.2`, etc. (multiple dots for deeper nesting)

### When to Create Parent Tasks

**Always create parent tasks** when:
- You have 2+ subtasks (1.1, 1.2, etc.)
- Subtasks share a common goal or theme
- Subtasks should be grouped for clarity

**Parent task content** should include:
- Clear title describing the overall goal
- Brief description of what the parent task accomplishes
- List of all subtasks (indented as children)

### When to Mark Tasks as Optional

**Mark subtasks as optional** (with `*` suffix) when:
- Task is testing-related (unit tests, property tests, integration tests)
- Task is documentation-related (guides, examples, tutorials)
- Task is not required for core functionality
- Task can be deferred to later phases

**Never mark parent tasks as optional**: Only subtasks can be optional. Parent tasks are always required.

**Example**:
```markdown
- [ ] 4. Create Mock Implementations for Testing
  - Implement mock versions of trait abstractions...
  
  - [ ]* 4.1 Create mock implementations module
    - Create tests/mocks/mod.rs...
  
  - [ ]* 4.2 Create test utilities for DI setup
    - Create tests/test_utils.rs...
```

### Validation Checklist for Task Hierarchy

- [ ] Parent tasks are numbered without dots (1, 2, 3, etc.)
- [ ] Subtasks are numbered with dots (1.1, 1.2, 2.1, etc.)
- [ ] Every subtask (1.1, 1.2, 2.1, etc.) has a parent task (1, 2, etc.)
- [ ] Parent tasks have descriptions explaining their purpose
- [ ] Parent tasks are not marked as optional (only subtasks can be)
- [ ] Subtasks are indented under their parent tasks
- [ ] All subtasks reference specific requirements
- [ ] Hierarchy is consistent throughout the document
- [ ] No orphaned subtasks without parents
- [ ] Optional subtasks marked with `*` suffix (e.g., `- [ ]* 4.1`)

---

## Common Spec Patterns

### Milestone-Based Specs

Large projects broken into sequential milestones:
- Each milestone is 1-2 weeks of work
- Milestones have clear dependencies
- Exit criteria validated after each milestone
- Example: [automation-refactor spec](./../specs/automation-refactor/)

### Feature-Based Specs

Smaller projects focused on single feature:
- Single requirements.md with all acceptance criteria
- Single design.md with architecture
- Single tasks.md with implementation plan
- Example: [documentation-maintenance-expansion spec](./../specs/documentation-maintenance-expansion/)

### Research-Based Specs

Exploratory work with uncertain outcomes:
- Heavy discovery phase with research findings
- Requirements based on research outcomes
- Design may evolve during execution
- Example: [dataset-builder spec](./../specs/dataset-builder/)

---

## See Also

- **Specification-Driven Development**: [knowledge-base/specification-driven-development/](../../knowledge-base/specification-driven-development/)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)
- **Example Specs**: [.kiro/specs/](../../.kiro/specs/)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Specification-Driven Development Guide](../../knowledge-base/specification-driven-development/).**
