# Specification-Driven Development - Quick Reference

## Starting a New Spec

**Create these three documents**:

1. `requirements.md` - What needs to be built
2. `design.md` - How it will be built
3. `tasks.md` - Step-by-step implementation plan

## The Three Phases

### 1️⃣ Requirements

- **You write**: Structured requirements using EARS patterns
- **You review**: Check if requirements capture all needs
- **Approval**: Finalize before moving to design
- **Output**: `specs/<feature-name>/requirements.md`

### 2️⃣ Design

- **You write**: Technical design addressing all requirements
- **You review**: Check architecture and technical decisions
- **Approval**: Finalize before moving to tasks
- **Output**: `specs/<feature-name>/design.md`

### 3️⃣ Tasks

- **You write**: Actionable coding tasks with research steps
- **You review**: Check task breakdown and optional tasks
- **Approval**: Finalize before implementation
- **Output**: `specs/<feature-name>/tasks.md`

## Executing Tasks

1. Open `specs/<feature-name>/tasks.md`
2. Start with task 1
3. Complete the task following the spec
4. Mark task as complete
5. Move to next task

## EARS Patterns (Requirements)

| Pattern | Format | Example |
|---------|--------|---------|
| **Ubiquitous** | THE [System] SHALL [action] | THE User_Service SHALL validate email format |
| **Event-driven** | WHEN [event], THE [System] SHALL [action] | WHEN a User submits a form, THE System SHALL create an account |
| **State-driven** | WHILE [state], THE [System] SHALL [action] | WHILE authenticated, THE API SHALL include tokens |
| **Unwanted event** | IF [condition], THEN THE [System] SHALL [action] | IF connection fails, THEN THE System SHALL retry 3 times |
| **Optional** | WHERE [option], THE [System] SHALL [action] | WHERE premium enabled, THE System SHALL provide analytics |

## Task Numbering

```
### 1. Task Group Name

- [ ] 1. Task Group Name
  - Brief description of what this group accomplishes
  - _Requirements: X, Y_
  
  - [ ] 1.1 Sub-task
    - Implementation details
    - _Requirements: X.1_
  
  - [ ] 1.2 Sub-task
    - Implementation details
    - _Requirements: X.2_
  
  - [ ]* 1.3 Optional sub-task (marked with *)
    - Testing or documentation
    - _Requirements: X.3_
```

**Key Rules**:

- Create parent task when you have sub-tasks
- Indent sub-tasks 2 spaces under parent
- Indent details 4 spaces total

## File Structure

```
specs/<feature-name>/
├── requirements.md          # Phase 1
├── design.md               # Phase 2
├── tasks.md                # Phase 3
└── context/                # Research & notes
    ├── research-1.md
    ├── implementation-1.md
    └── ...
```

## Workflow

```
Requirements → Review → Finalize → Design → Review → Finalize → Tasks → Review → Finalize → Implement
     ↑____________↓              ↑________↓             ↑________↓
     Iterate until OK       Iterate until OK      Iterate until OK
```

## Key Principles

1. **Specifications First**: Write specs before code
2. **Research-First**: Research before implementing
3. **Traceability**: Every task traces to requirements
4. **Iterative**: Multiple rounds of refinement expected
5. **Incremental**: One task at a time

## What to Include

✅ Structured requirements (EARS format)
✅ Comprehensive design
✅ Actionable tasks
✅ Research findings
✅ Requirements tracing
✅ Design references
✅ Implementation notes

## What to Avoid

❌ Vague requirements
❌ Skipping phases
❌ Missing traceability
❌ Inventing requirements during implementation
❌ Ignoring the design
❌ Skipping research

## Optional Tasks

Tasks marked with `*` are optional:

```
- [ ]* 2.3 Write unit tests
```

**When to keep optional**:

- Building MVP
- Time constrained
- Prototyping

**When to make required**:

- Production release
- Critical features
- Compliance needed

## Research Steps

Every major task starts with X.0:

```
- [ ] 8.0 Research rules engine patterns
  - Review Design Section 31
  - Review Requirements 11, 31, 71
  - Research best practices
  - Document findings
```

## Design Sections

Designs are numbered for easy reference:

```
## 1. Core Architecture
## 2. Data Models
## 3. API Design
## 4. Security Model
## 5. Error Handling
```

Tasks reference these:

```
- Review Design Section 3 (API Design)
```

## Requirements Tracing

Every task references requirements:

```
- [ ] 2.1 Create User model
  - _Requirements: 1.2, 3.3, 5.1_
```

## Iteration Pattern

```mermaid
graph LR
    A[Write] --> B[Review]
    B --> C{OK?}
    C -->|No| D[Refine]
    D --> B
    C -->|Yes| E[Next Phase]
```

## Tips

### Do's

✅ Be specific in requirements
✅ Document all decisions
✅ Iterate until satisfied
✅ Take your time
✅ Research thoroughly

### Don'ts

❌ Rush through phases
❌ Skip documentation
❌ Make assumptions
❌ Start coding too early

## Example Workflow

```
Step 1: Write requirements.md
        - Define user stories
        - Write acceptance criteria
        - Create glossary

Step 2: Review and refine requirements
        - Check EARS patterns
        - Verify INCOSE quality
        - Iterate until complete

Step 3: Write design.md
        - Define architecture
        - Specify components
        - Plan error handling

Step 4: Review and refine design
        - Verify all requirements addressed
        - Check technical decisions
        - Iterate until complete

Step 5: Write tasks.md
        - Break down into tasks
        - Add research steps
        - Trace to requirements

Step 6: Review and refine tasks
        - Check task granularity
        - Verify traceability
        - Mark optional tasks

Step 7: Implement
        - Follow tasks in order
        - Complete research first
        - Document as you go
```

## Real Example

See `specs/workspace-automation-workflows/` for a complete example:

- 35 requirements
- 60+ design sections
- 80+ tasks
- Full context files

## Need Help?

1. Read [specification-driven-development.md](specification-driven-development.md) for detailed explanation
2. Check [spec-file-formats.md](spec-file-formats.md) for templates
3. Review [spec-workflow-guide.md](spec-workflow-guide.md) for visual guides
4. Study the real example in `specs/workspace-automation-workflows/`

## INCOSE Quality Checklist

For each requirement, verify:

- [ ] Uses active voice
- [ ] No vague terms
- [ ] No escape clauses
- [ ] No negative statements
- [ ] One thought per requirement
- [ ] Explicit and measurable
- [ ] Consistent terminology
- [ ] No pronouns
- [ ] No absolutes
- [ ] Solution-free (what, not how)

## Common Patterns

### Simple Feature

- Requirements: 5-10 user stories
- Design: 3-5 pages
- Tasks: 10-20 tasks
- Timeline: 1-2 weeks

### Medium Feature

- Requirements: 10-20 user stories
- Design: 5-10 pages
- Tasks: 20-40 tasks
- Timeline: 2-4 weeks

### Complex Feature

- Requirements: 20-35 user stories
- Design: 10-20 pages
- Tasks: 40-80 tasks
- Timeline: 4-8 weeks
