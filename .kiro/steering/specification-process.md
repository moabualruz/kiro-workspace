# Specification Process

**Purpose**: High-level guidance for specification-driven development methodology and spec lifecycle management. For comprehensive details, see the linked comprehensive guides.

---

## Core Principles

1. **Discovery Before Requirements**: Research and understand before writing
2. **Requirements Before Design**: Define what before how
3. **Design Before Tasks**: Plan before implementing
4. **Human Approval Required**: Explicit approval at each phase
5. **Traceability**: Every task traces to requirements
6. **Knowledge Transfer**: Specs feed insights into permanent documentation

---

## Quick Reference

| Phase | Duration | Purpose | Link |
|-------|----------|---------|------|
| **Discovery** | 20-40% | Understand problem space | [Discovery Guide](../../knowledge-base/specification-driven-development/requirements-discovery.md) |
| **Requirements** | 30% | Transform findings into requirements | [Requirements Format](../../knowledge-base/specification-driven-development/spec-file-formats.md) |
| **Design** | 30% | Create technical design | [Design Guide](../../knowledge-base/specification-driven-development/spec-file-formats.md) |
| **Tasks** | 15% | Break into implementation tasks | [Task Format](../../knowledge-base/specification-driven-development/spec-file-formats.md) |
| **Archive** | 1-2 days | Transfer knowledge to permanent docs | [Archive Process](#archival-process) |

---

## When to Use SDD

**Use SDD for**:
- ✅ New features (5+ user stories)
- ✅ Complex functionality
- ✅ Projects with multiple milestones
- ✅ Features requiring compliance
- ✅ Multi-team coordination

**Don't use SDD for**:
- ❌ Bug fixes
- ❌ Minor tweaks
- ❌ Urgent hotfixes
- ❌ Trivial updates
- ❌ Single-task changes

---

## SDD Workflow Phases

### Phase 0: Discovery (20-40% of time)

**Purpose**: Understand the problem space before writing requirements

**Key Activities**:
1. **Understand Problem Space**: Define core problem, identify stakeholders, analyze domain
2. **Competitive Analysis**: Identify competitors, analyze edges (theirs and ours), investigate open-source
3. **Research & Elicitation**: Conduct interviews, analyze documents, observe users, research technology
4. **Synthesize & Prioritize**: Create discovery document, prioritize with MoSCoW, validate findings

**Output**: Discovery document with problem analysis, competitive advantages, and prioritized features

**Approval Gate**: Present discovery findings, get user approval to proceed

### Phase 1: Requirements (30% of time)

**Purpose**: Transform findings into structured, unambiguous requirements

**Key Activities**:
- Use EARS patterns (Ubiquitous, Event-driven, State-driven, Unwanted event, Optional)
- Apply INCOSE quality rules (active voice, no vague terms, measurable, solution-free)
- Define glossary with all terms
- Create requirements.md with user stories and acceptance criteria

**Output**: requirements.md with EARS-formatted requirements, glossary, competitive context

**Approval Gate**: "Do the requirements look good? If so, we can move on to the design."

### Phase 2: Design (30% of time)

**Purpose**: Create comprehensive technical design addressing all requirements

**Key Activities**:
- Design system architecture
- Define data models and API contracts
- Document design decisions
- Address all requirements
- Leverage competitive advantages
- Plan error handling and testing

**Output**: design.md with architecture, components, data models, error handling, testing strategy

**Approval Gate**: "Does the design look good? If so, we can move on to the implementation plan."

### Phase 3: Tasks (15% of time)

**Purpose**: Break down design into actionable implementation tasks

**Key Activities**:
- Create parent tasks for task groups
- Define sub-tasks (1.1, 1.2, etc.)
- Mark optional tasks with `*`
- Trace all tasks to requirements
- Ensure incremental building

**Output**: tasks.md with implementation plan, parent tasks, sub-tasks, traceability

**Approval Gate**: "Keep optional tasks (faster MVP) or make all required (comprehensive)?"

### Phase 4: Hierarchical Organization (if needed)

**Use when**:
- ✅ 5+ features
- ✅ Multiple milestones/releases
- ✅ Complex dependencies
- ✅ Multiple teams
- ✅ Long-term projects (6+ months)

**Structure**:
```
specs/project-name/
├── requirements.md
├── design.md
├── tasks.md
└── milestones/
    └── milestone-name/
        ├── requirements.md
        ├── design.md
        ├── tasks.md
        └── features/
            └── feature-name/
                ├── requirements.md
                ├── design.md
                ├── tasks.md
```

---

## Spec Lifecycle Management

### Phase 1: Planning (1-2 weeks)

**Activities**: Conduct discovery, gather requirements, analyze competitive landscape
**Deliverables**: requirements.md, discovery findings, competitive analysis
**Knowledge Capture**: Document discovered patterns, competitive insights, domain learnings

### Phase 2: Design (1-2 weeks)

**Activities**: Design architecture, define data models, plan API contracts
**Deliverables**: design.md, architecture diagrams, data model specifications
**Knowledge Capture**: Document architectural patterns, design trade-offs, technology choices

### Phase 3: Implementation (2-4 weeks)

**Activities**: Break down design, execute implementation, conduct code review
**Deliverables**: tasks.md, working code, test coverage, code review feedback
**Knowledge Capture**: Document implementation patterns, performance insights, testing strategies

### Phase 4: Completion (1 week)

**Activities**: Validate against requirements, conduct security review, performance testing
**Deliverables**: Completion validation report, lessons learned document, performance metrics
**Knowledge Capture**: Document what worked, what didn't, unexpected challenges, security findings

### Phase 5: Archive (1-2 days)

**Activities**: Identify insights, categorize learnings, migrate to permanent documentation
**Deliverables**: Archived spec, updated steering files, updated best practices
**Knowledge Capture**: All insights transferred to permanent documentation

---

## Knowledge Transfer Process

### Step 1: Identify Valuable Insights

After spec completion, identify insights worth preserving:
- **Architectural Patterns**: New patterns, validated patterns, anti-patterns, trade-offs
- **Best Practices**: Effective approaches, ineffective approaches, optimizations, security considerations
- **Domain Knowledge**: Concepts clarified, business rules, integration points, constraints
- **Technology Insights**: Framework capabilities, library performance, tool effectiveness, compatibility issues

### Step 2: Categorize Learnings

Organize insights by category (patterns, practices, anti-patterns, technology insights)

### Step 3: Migrate to Permanent Documentation

Update permanent documentation:
- **Steering Files** (`.kiro/steering/`): Update architecture, security, quality standards
- **Best Practices** (`best-practices/`): Update architecture, security, testing guides
- **Knowledge Base** (`knowledge-base/`): Add patterns, insights, examples
- **Templates** (`templates/`): Create or update templates for discovered patterns

### Step 4: Update Steering Files

Systematically update steering files with new patterns, practices, and insights

### Step 5: Archive Spec

Mark spec as archived with reference to permanent docs and document lessons learned

---

## Archival Process

### Step 1: Create Archive Summary

Document key learnings:
- Patterns discovered
- Best practices identified
- Anti-patterns avoided
- Performance insights
- Security findings
- Technology evaluations

### Step 2: Update Permanent Documentation

Update all relevant permanent documentation with learnings

### Step 3: Move to Archive

Move spec to archive folder organized by date:
```
.kiro/specs/archive/
├── 2024-11/
│   ├── user-authentication/
│   └── payment-processing/
└── 2024-10/
    └── user-profile/
```

### Step 4: Update Index

Update spec index to reference archived specs with descriptions

---

## Spec Lifecycle Checklist

**Planning Phase**:
- [ ] Discovery research completed
- [ ] Requirements documented
- [ ] Competitive analysis done
- [ ] Constraints identified
- [ ] Risks assessed
- [ ] requirements.md created

**Design Phase**:
- [ ] Architecture designed
- [ ] Data models defined
- [ ] API contracts specified
- [ ] Design decisions documented
- [ ] design.md created

**Implementation Phase**:
- [ ] Tasks broken down
- [ ] Implementation completed
- [ ] Code reviewed
- [ ] Tests written
- [ ] tasks.md created

**Completion Phase**:
- [ ] Requirements validated
- [ ] Security reviewed
- [ ] Performance tested
- [ ] Lessons learned documented
- [ ] Completion summary created

**Archive Phase**:
- [ ] Valuable insights identified
- [ ] Learnings categorized
- [ ] Permanent documentation updated
- [ ] Steering files updated
- [ ] Spec archived
- [ ] Archive summary created

---

## Best Practices

### Discovery Phase
1. Spend 20-40% of time on discovery
2. Competitive analysis is mandatory
3. Identify edges explicitly
4. Investigate open-source
5. Document everything

### Requirements Phase
1. Always use EARS patterns
2. Define all terms in glossary
3. Keep requirements atomic
4. Make requirements measurable
5. Trace to discovery findings

### Design Phase
1. Address all requirements
2. Leverage competitive advantages
3. Mitigate competitor strengths
4. Use diagrams for clarity
5. Document design decisions

### Tasks Phase
1. Research first (always start with X.0)
2. Trace everything to requirements
3. Mark optional tasks clearly
4. Keep tasks 4-40 hours each
5. Build incrementally

---

## Common Pitfalls to Avoid

**Discovery**: Jumping to solutions, skipping competitive analysis, ignoring open-source, not identifying edges, insufficient research

**Requirements**: Vague language, solution-focused, missing glossary, ambiguous criteria, no traceability

**Design**: Missing requirements, no error handling, ignoring competitive context, over-engineering, no diagrams

**Tasks**: No research steps, missing traceability, tasks too large, no optional marking, unclear objectives

---

## Approval Gates

| Gate | Question | Wait For |
|------|----------|----------|
| **Discovery → Requirements** | "Based on discovery findings, shall we proceed to write requirements?" | Explicit approval |
| **Requirements → Design** | "Do the requirements look good? If so, we can move on to the design." | Explicit "yes", "approved", "looks good" |
| **Design → Tasks** | "Does the design look good? If so, we can move on to the implementation plan." | Explicit approval |
| **Tasks Finalization** | "Keep optional tasks (faster MVP) or make all required (comprehensive)?" | Explicit choice |

---

## File Organization

### Simple Feature (Flat Structure)
```
specs/feature-name/
├── requirements.md
├── design.md
├── tasks.md
└── context/
    ├── discovery.md
    ├── competitive-analysis.md
    └── research-*.md
```

### Complex Project (Hierarchical Structure)
```
specs/project-name/
├── requirements.md
├── design.md
├── tasks.md
├── dependencies.md
├── traceability-matrix.md
└── milestones/
    └── milestone-name/
        ├── requirements.md
        ├── design.md
        ├── tasks.md
        └── features/
            └── feature-name/
                ├── requirements.md
                ├── design.md
                ├── tasks.md
```

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)
- **Operations**: [.kiro/steering/operations.md](./operations.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
