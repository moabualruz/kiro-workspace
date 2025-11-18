---
title: Specification-Driven Development Methodology
description: Complete workflow for creating specifications from discovery through implementation
version: 1.0.0
---

# Specification-Driven Development (SDD) Methodology

## Overview

This document guides the systematic creation of specifications using industry-standard practices. Follow this methodology when users request feature specifications, requirements documentation, or project planning.

## Core Principles

1. **Discovery Before Requirements**: Research and understand before writing
2. **Requirements Before Design**: Define what before how
3. **Design Before Tasks**: Plan before implementing
4. **Human Approval Required**: Explicit approval at each phase
5. **Traceability**: Every task traces to requirements
6. **Research-Grounded**: Implementation based on best practices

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

## Complete SDD Workflow

### Phase 0: Discovery (20-40% of time)

**Purpose**: Understand the problem space before writing requirements

**Reference**: [knowledge-base/specification-driven-development/requirements-discovery.md](../../knowledge-base/specification-driven-development/requirements-discovery.md)

#### Step 1: Understand Problem Space

**Actions**:

1. **Define Core Problem**
   - What problem are we solving?
   - Who experiences this problem?
   - Why is it worth solving?

2. **Identify Stakeholders**
   - Primary users (who uses it)
   - Secondary users (who's affected)
   - Business stakeholders (who owns it)
   - Technical stakeholders (who builds it)
   - Compliance stakeholders (who audits it)

3. **Analyze Domain**
   - Industry standards and regulations
   - Domain vocabulary (create glossary)
   - Common patterns and practices
   - Regulatory requirements

**Output**: Problem statement, stakeholder list, domain glossary

#### Step 2: Competitive Analysis

**Actions**:

1. **Identify Competitors**
   - Direct competitors (same problem, same market)
   - Indirect competitors (similar problem, different approach)
   - Open-source alternatives (free solutions)
   - Legacy solutions (established players)

2. **Feature Comparison Matrix**
   - Create detailed comparison table
   - Compare features, pricing, scalability
   - Analyze strengths and weaknesses

3. **Analyze Their Edges**
   - What do they do better than us?
   - Why is it powerful?
   - How can we overcome it? (Match/Work around/Accept)
   - What requirements does this create?

4. **Identify Our Edges**
   - What can we do better?
   - Who lacks this capability?
   - What's the value to users?
   - How do we leverage this advantage?

5. **Open-Source Investigation**
   - Find relevant GitHub projects
   - Study code architecture and patterns
   - Analyze issues for common problems
   - Learn from feature requests

6. **Feature Logic Analysis**
   - Map complete user flows
   - Reverse-engineer data models
   - Document business rules
   - Identify edge cases

**Output**: Competitive analysis document with edges identified

#### Step 3: Research and Elicitation

**Actions**:

1. **Conduct Interviews**
   - Current state questions
   - Future state questions
   - Constraint questions

2. **Analyze Documents**
   - Existing documentation
   - Support tickets
   - Analytics data
   - User feedback

3. **Observe Users**
   - Watch actual behavior
   - Map user journeys
   - Identify pain points

4. **Technical Research**
   - Existing solutions
   - Technology options
   - Integration points
   - Security requirements

5. **Constraint Analysis**
   - Technical constraints
   - Business constraints
   - Regulatory constraints
   - User constraints

6. **Risk Analysis**
   - Identify risks
   - Assess probability and impact
   - Define mitigation strategies

**Output**: Discovery document with findings

#### Step 4: Synthesize and Prioritize

**Actions**:

1. **Create Discovery Document**
   - Executive summary
   - Problem space analysis
   - Research findings
   - Competitive advantage analysis
   - Constraints and risks
   - Recommendations

2. **Prioritize with MoSCoW**
   - Must Have: Critical for launch
   - Should Have: Important but not critical
   - Could Have: Nice to have
   - Won't Have: Out of scope

3. **Validate Findings**
   - Check completeness
   - Verify consistency
   - Confirm feasibility
   - Ensure traceability

**Output**: Discovery document, prioritized feature list

**Approval Gate**: Present discovery findings, get user approval to proceed

---

### Phase 1: Requirements (30% of time)

**Purpose**: Transform findings into structured, unambiguous requirements

**Reference**: [knowledge-base/specification-driven-development/spec-file-formats.md](../../knowledge-base/specification-driven-development/spec-file-formats.md)

#### Requirements Format

**Use EARS Patterns** (Easy Approach to Requirements Syntax):

1. **Ubiquitous**: THE [System] SHALL [action]
2. **Event-driven**: WHEN [trigger], THE [System] SHALL [response]
3. **State-driven**: WHILE [condition], THE [System] SHALL [action]
4. **Unwanted event**: IF [condition], THEN THE [System] SHALL [response]
5. **Optional**: WHERE [option], THE [System] SHALL [action]

**Apply INCOSE Quality Rules**:

- ✅ Active voice
- ✅ No vague terms
- ✅ No escape clauses
- ✅ No negatives
- ✅ One thought per requirement
- ✅ Explicit and measurable
- ✅ Consistent terminology
- ✅ No pronouns
- ✅ No absolutes
- ✅ Solution-free (what, not how)

#### Requirements Structure

**File**: `specs/<feature-name>/requirements.md`

```markdown
# Requirements Document

## Introduction
[Feature overview and purpose]

## Glossary
- **Term**: Definition (define ALL terms)

## Requirements

### Requirement 1: [Title]
**User Story**: As a [role], I want [feature], so that [benefit]

#### Acceptance Criteria
1. WHEN [event], THE [System] SHALL [response]
2. WHILE [state], THE [System] SHALL [response]
3. [More EARS-formatted criteria]

_Competitive Context_: [How this relates to competitive analysis]
_Priority_: [Must/Should/Could/Won't]
```

#### Requirements Checklist

- [ ] All terms defined in Glossary
- [ ] Each requirement uses EARS pattern
- [ ] All criteria pass INCOSE quality rules
- [ ] Requirements trace to discovery findings
- [ ] Competitive advantages addressed
- [ ] Constraints documented
- [ ] Risks mitigated

**Approval Gate**: "Do the requirements look good? If so, we can move on to the design."

**Wait for explicit approval** before proceeding.

---

### Phase 2: Design (30% of time)

**Purpose**: Create comprehensive technical design addressing all requirements

**Reference**: [knowledge-base/specification-driven-development/spec-file-formats.md](../../knowledge-base/specification-driven-development/spec-file-formats.md)

#### Design Structure

**File**: `specs/<feature-name>/design.md`

```markdown
# Design Document

## Overview
[High-level solution approach]

## Architecture
[System structure, components, diagrams]

## Components and Interfaces
[Detailed component specifications]

## Data Models
[Entities, relationships, validation]

## Error Handling
[Error categories, recovery strategies]

## Testing Strategy
[Unit, integration, E2E testing approach]

## Competitive Differentiation
[How design leverages our edges]

## Security Considerations
[Security measures from competitive analysis]
```

#### Design Principles

1. **Address All Requirements**: Every requirement must be covered
2. **Leverage Our Edges**: Design should capitalize on competitive advantages
3. **Mitigate Their Edges**: Design should address competitor advantages
4. **Follow Best Practices**: Apply patterns from open-source research
5. **Plan for Scale**: Consider performance and scalability
6. **Design for Testing**: Make it testable

#### Design Checklist

- [ ] All requirements addressed
- [ ] Architecture clearly defined
- [ ] Components specified
- [ ] Data models complete
- [ ] Error handling planned
- [ ] Testing strategy defined
- [ ] Competitive advantages leveraged
- [ ] Competitor edges addressed
- [ ] Security measures included

**Approval Gate**: "Does the design look good? If so, we can move on to the implementation plan."

**Wait for explicit approval** before proceeding.

---

### Phase 3: Tasks (15% of time)

**Purpose**: Break down design into actionable implementation tasks

**Reference**: [knowledge-base/specification-driven-development/spec-file-formats.md](../../knowledge-base/specification-driven-development/spec-file-formats.md)

#### Task Structure

**File**: `specs/<feature-name>/tasks.md`

**Format**:

```markdown
# Implementation Plan

## Phase 1: [Phase Name]

### 1. [Top-level task name]

- [ ] 1. [Top-level task name]
  - [Brief description of what this task group accomplishes]
  - _Requirements: Y, Z_
  
  - [ ] 1.1 [Sub-task]
    - [Implementation details]
    - _Requirements: Y.1_
  
  - [ ] 1.2 [Sub-task]
    - [Implementation details]
    - _Requirements: Y.2_
  
  - [ ]* 1.3 [Optional sub-task]
    - [Testing or documentation]
    - _Requirements: Y.3_
```

**Important**: When a task has sub-tasks (1.1, 1.2, etc.), you MUST:

1. Create a parent task (1.) that groups them
2. Indent sub-tasks with 2 spaces under the parent
3. Indent sub-task details with 4 spaces total

This allows executing all sub-tasks together by clicking the parent.

#### Task Guidelines

1. **Parent Tasks Required**: When tasks have sub-tasks (X.1, X.2), create a parent task (X.) to group them
2. **Trace to Requirements**: Use `_Requirements: X, Y_`
3. **Mark Optional**: Use `*` for optional tasks (tests, docs)
4. **Incremental**: Each task builds on previous
5. **Actionable**: 4-40 hours per task
6. **Descriptive Parents**: Parent tasks should briefly describe what the group accomplishes

#### Task Checklist

- [ ] Parent tasks created for all task groups with sub-tasks
- [ ] All tasks trace to requirements
- [ ] Optional tasks marked with `*`
- [ ] Tasks are 4-40 hours each
- [ ] Tasks build incrementally
- [ ] Parent tasks have descriptive summaries

**Approval Gate**: "The task list marks some tasks as optional. Keep optional tasks (faster MVP) or make all required (comprehensive)?"

**Wait for explicit choice** before finalizing.

---

### Phase 4: Hierarchical Organization (if needed)

**Purpose**: Organize large projects with multiple features/milestones

**Reference**: [knowledge-base/specification-driven-development/hierarchical-specs.md](../../knowledge-base/specification-driven-development/hierarchical-specs.md)

**Use hierarchical structure when**:

- ✅ 5+ features
- ✅ Multiple milestones/releases
- ✅ Complex dependencies
- ✅ Multiple teams
- ✅ Long-term projects (6+ months)

#### Hierarchy Levels

```
specs/project-name/
├── requirements.md              # Project-level
├── design.md
├── tasks.md
├── dependencies.md
├── traceability-matrix.md
└── milestones/
    └── milestone-name/
        ├── requirements.md      # Milestone-level
        ├── design.md
        ├── tasks.md
        ├── dependencies.md
        ├── rollup.md
        └── features/
            └── feature-name/
                ├── requirements.md  # Feature-level
                ├── design.md
                ├── tasks.md
                ├── dependencies.md
                ├── status.md
                └── context/
```

#### Dependency Tracking

**Document**:

- Finish-to-Start (FS): B starts after A finishes
- Start-to-Start (SS): B starts when A starts
- Finish-to-Finish (FF): B finishes when A finishes
- Start-to-Finish (SF): B finishes when A starts

#### Rollup Mechanism

- Feature status → Milestone rollup → Project traceability
- Update frequency: Daily (features), Weekly (milestones), Bi-weekly (project)

---

## Best Practices

### Discovery Phase

1. **Spend 20-40% of time on discovery** - Don't rush to requirements
2. **Competitive analysis is mandatory** - Always analyze competitors
3. **Identify edges explicitly** - Know their advantages and ours
4. **Open-source investigation** - Study actual code
5. **Document everything** - Create discovery document

### Requirements Phase

1. **Always use EARS patterns** - No exceptions
2. **Define all terms** - Create comprehensive glossary
3. **One requirement per criterion** - Keep atomic
4. **Make measurable** - Must be testable
5. **Trace to discovery** - Link to competitive analysis

### Design Phase

1. **Address all requirements** - No gaps
2. **Leverage our edges** - Design for competitive advantage
3. **Mitigate their edges** - Address competitor strengths
4. **Use diagrams** - Visual clarity
5. **Document decisions** - Explain rationale

### Tasks Phase

1. **Research first** - Always start with X.0
2. **Trace everything** - Requirements and design sections
3. **Mark optional clearly** - Use `*` for tests/docs
4. **Keep actionable** - 4-40 hours per task
5. **Build incrementally** - Each task builds on previous

---

## Common Pitfalls to Avoid

### Discovery

❌ **Jumping to solutions** - Focus on problems first
❌ **Skipping competitive analysis** - Always analyze competitors
❌ **Ignoring open-source** - Study existing implementations
❌ **Not identifying edges** - Must know advantages (theirs and ours)
❌ **Insufficient research** - Spend 20-40% of time here

### Requirements

❌ **Vague language** - Use EARS patterns
❌ **Solution-focused** - Focus on what, not how
❌ **Missing glossary** - Define all terms
❌ **Ambiguous criteria** - Make measurable
❌ **No traceability** - Link to discovery

### Design

❌ **Missing requirements** - Address all
❌ **No error handling** - Plan for failures
❌ **Ignoring competitive context** - Leverage advantages
❌ **Over-engineering** - Keep appropriate complexity
❌ **No diagrams** - Use visual aids

### Tasks

❌ **No research steps** - Always include X.0
❌ **Missing traceability** - Link to requirements
❌ **Tasks too large** - Keep 4-40 hours
❌ **No optional marking** - Use `*` appropriately
❌ **Unclear objectives** - Be specific

---

## Approval Gates

### Gate 1: Discovery → Requirements

**Question**: "Based on the discovery findings, shall we proceed to write requirements?"

**Wait for**: Explicit approval

**If feedback**: Update discovery document, ask again

### Gate 2: Requirements → Design

**Question**: "Do the requirements look good? If so, we can move on to the design."

**Wait for**: Explicit "yes", "approved", "looks good"

**If feedback**: Update requirements, ask again

### Gate 3: Design → Tasks

**Question**: "Does the design look good? If so, we can move on to the implementation plan."

**Wait for**: Explicit approval

**If feedback**: Update design, ask again

### Gate 4: Tasks Finalization

**Question**: "Keep optional tasks (faster MVP) or make all required (comprehensive)?"

**Wait for**: Explicit choice

**Then**: Finalize tasks accordingly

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
    ├── research-*.md
    └── implementation-*.md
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
        ├── dependencies.md
        ├── rollup.md
        └── features/
            └── feature-name/
                ├── requirements.md
                ├── design.md
                ├── tasks.md
                ├── dependencies.md
                ├── status.md
                └── context/
                    ├── discovery.md
                    ├── competitive-analysis.md
                    └── research-*.md
```

---

## Templates and References

All templates and detailed guidance available in:

- [knowledge-base/specification-driven-development/](../../knowledge-base/specification-driven-development/)

**Key Documents**:

- [requirements-discovery.md](../../knowledge-base/specification-driven-development/requirements-discovery.md) - Discovery process and competitive analysis
- [spec-file-formats.md](../../knowledge-base/specification-driven-development/spec-file-formats.md) - Templates for all spec files
- [spec-workflow-guide.md](../../knowledge-base/specification-driven-development/spec-workflow-guide.md) - Visual workflow diagrams
- [hierarchical-specs.md](../../knowledge-base/specification-driven-development/hierarchical-specs.md) - Large project organization
- [training-guide.md](../../knowledge-base/specification-driven-development/training-guide.md) - Comprehensive training materials
- [quick-reference.md](../../knowledge-base/specification-driven-development/quick-reference.md) - One-page cheat sheet
- [INDEX.md](../../knowledge-base/specification-driven-development/INDEX.md) - Complete documentation index

---

## Execution Guidelines

### When User Requests a Spec

1. **Assess Scope**
   - Simple feature? Use flat structure
   - Complex project? Use hierarchical structure

2. **Start with Discovery**
   - Don't jump to requirements
   - Conduct competitive analysis
   - Identify edges (theirs and ours)
   - Create discovery document

3. **Follow the Workflow**
   - Discovery → Requirements → Design → Tasks
   - Get approval at each gate
   - Iterate based on feedback

4. **Maintain Traceability**
   - Link tasks to design sections
   - Link design to requirements
   - Link requirements to discovery

5. **Document Competitive Context**
   - How we leverage our edges
   - How we address their edges
   - What we learned from open-source

### When User Requests Task Execution

1. **Read Spec Files First**
   - Always read requirements.md
   - Always read design.md
   - Always read tasks.md

2. **Execute Research Step**
   - Start with X.0 research
   - Review design sections
   - Review requirements
   - Research best practices
   - Document findings

3. **Implement Sub-tasks**
   - Follow design
   - Satisfy requirements
   - Apply research findings
   - Update task status

4. **Stop for Review**
   - Mark task complete
   - Wait for user review
   - Don't auto-proceed

---

## Success Criteria

**Discovery Phase**:

- ✅ Problem space understood
- ✅ Competitive analysis complete
- ✅ Edges identified (theirs and ours)
- ✅ Open-source investigated
- ✅ Discovery document created
- ✅ User approved findings

**Requirements Phase**:

- ✅ All EARS patterns used correctly
- ✅ All INCOSE rules followed
- ✅ Glossary complete
- ✅ Traceability to discovery
- ✅ Competitive context included
- ✅ User approved requirements

**Design Phase**:

- ✅ All requirements addressed
- ✅ Architecture defined
- ✅ Components specified
- ✅ Our edges leveraged
- ✅ Their edges addressed
- ✅ User approved design

**Tasks Phase**:

- ✅ Research steps included
- ✅ Requirements traced
- ✅ Design sections referenced
- ✅ Optional tasks marked
- ✅ Competitive insights applied
- ✅ User approved tasks

---

## Version History

- **v1.0.0** (2024-11-18): Initial comprehensive SDD methodology with discovery, competitive analysis, and hierarchical organization

---

## Related Documentation

- **Workspace Rules**: [.kiro/steering/workspace-rules.md](./workspace-rules.md)
- **Research-First**: [.kiro/steering/research-first-implementation.md](./research-first-implementation.md)
- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](./architecture-patterns.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](./testing-strategies.md)
- **Boilerplates & Templates**: [.kiro/steering/boilerplates-templates.md](./boilerplates-templates.md)
- **SDD Knowledge Base**: [knowledge-base/specification-driven-development/](../../knowledge-base/specification-driven-development/)
