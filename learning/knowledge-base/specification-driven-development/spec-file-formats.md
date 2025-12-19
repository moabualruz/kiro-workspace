# Spec File Formats Reference

## Quick Reference

This document provides templates and examples for each spec file format.

## Requirements Document Format

### Template

```markdown
# [Feature Name] — Requirements Specification

## Introduction

[Brief description of the feature/system and its purpose]

### System Purpose and Boundaries

**Purpose**: [What the system does]

**Primary Audience**: [Who uses it]

**Boundaries**: The system does NOT:
- [What it doesn't do]
- [What it doesn't do]

### High-Level Responsibility Model

**Human Responsibilities**:
- [Responsibility 1]
- [Responsibility 2]

**Tool/Automation Responsibilities**:
- [Responsibility 1]
- [Responsibility 2]

**Automation Responsibilities**:
- [Responsibility 1]
- [Responsibility 2]

---

## Glossary

- **Term_1**: Definition with underscores for multi-word terms
- **System_Name**: The name of the system being built
- **Component_Name**: A component within the system

---

## Requirements

### Requirement 1: [Requirement Title]

**User Story**: As a [role], I want [feature], so that [benefit]

**Acceptance Criteria**:

1. THE [System_Name] SHALL [action/response]
2. WHEN [trigger/event], THE [System_Name] SHALL [action/response]
3. WHILE [state/condition], THE [System_Name] SHALL [action/response]
4. IF [undesired event], THEN THE [System_Name] SHALL [action/response]
5. WHERE [optional feature], THE [System_Name] SHALL [action/response]

---

### Requirement 2: [Requirement Title]

**User Story**: As a [role], I want [feature], so that [benefit]

**Acceptance Criteria**:

1. [EARS pattern requirement]
2. [EARS pattern requirement]

---

[Continue with more requirements...]
```

### EARS Pattern Examples

**Ubiquitous** (always true):

```
THE User_Service SHALL validate email format before creating accounts
```

**Event-driven** (triggered by event):

```
WHEN a User submits a registration form, THE User_Service SHALL create a new account
```

**State-driven** (while in a state):

```
WHILE a User is authenticated, THE API_Gateway SHALL include authentication tokens in requests
```

**Unwanted event** (error handling):

```
IF database connection fails, THEN THE User_Service SHALL retry up to 3 times
```

**Optional feature** (conditional):

```
WHERE premium features are enabled, THE User_Service SHALL provide advanced analytics
```

**Complex** (multiple conditions):

```
WHERE premium features are enabled, WHILE a User is authenticated, WHEN a User requests analytics, THE Dashboard SHALL display advanced metrics
```

### INCOSE Quality Checklist

For each acceptance criterion, verify:

- [ ] Uses active voice (who does what)
- [ ] No vague terms ("quickly", "adequate", "sufficient")
- [ ] No escape clauses ("where possible", "if feasible")
- [ ] No negative statements ("SHALL not", "must not")
- [ ] One thought per requirement
- [ ] Explicit and measurable
- [ ] Consistent terminology (use Glossary terms)
- [ ] No pronouns ("it", "them", "they")
- [ ] No absolutes ("never", "always", "100%")
- [ ] Solution-free (what, not how)
- [ ] Realistic tolerances

## Design Document Format

### Template

```markdown
# [Feature Name] — Design Document

## Overview

[High-level description of the solution, key architectural decisions, and approach]

---

## 1. [Major Component/Aspect Name]

### [Subsection Title]

[Detailed description of this aspect]

**Key Points**:
- Point 1
- Point 2

**Example**:
```[language]
[code example if applicable]
```

### [Another Subsection]

[Content]

---

## 2. [Another Major Component]

[Continue with design sections...]

---

## Architecture

### System Architecture

[Describe overall architecture]

```mermaid
graph TD
    A[Component A] --> B[Component B]
    B --> C[Component C]
```

### Component Relationships

[Describe how components interact]

---

## Components and Interfaces

### Component 1: [Name]

**Purpose**: [What it does]

**Responsibilities**:

- Responsibility 1
- Responsibility 2

**Interfaces**:

```[language]
interface ComponentInterface {
  method1(): ReturnType;
  method2(param: Type): ReturnType;
}
```

**Dependencies**:

- Dependency 1
- Dependency 2

---

## Data Models

### Entity 1: [Name]

```[language]
type Entity1 = {
  field1: Type;
  field2: Type;
  field3: Type;
}
```

**Relationships**:

- Entity1 has many Entity2
- Entity1 belongs to Entity3

**Validation Rules**:

- field1 must be unique
- field2 must match pattern [regex]

---

## Error Handling

### Error Categories

**Category 1: [Name]**

- Error type 1: [How handled]
- Error type 2: [How handled]

### Error Recovery

[Describe recovery strategies]

---

## Testing Strategy

### Unit Testing

[Approach to unit testing]

### Integration Testing

[Approach to integration testing]

### End-to-End Testing

[Approach to E2E testing]

---

## Security Considerations

[Security aspects of the design]

---

## Performance Considerations

[Performance aspects of the design]

---

## Deployment Strategy

[How the feature will be deployed]

```

### Design Section Numbering

Use numbered sections for major components:

```markdown
## 1. Core Architecture
## 2. Data Models
## 3. API Design
## 4. Security Model
## 5. Error Handling
```

This allows tasks to reference specific design sections:

```markdown
- Review Design Section 3 (API Design) for endpoint structure
```

## Tasks Document Format

### Template

```markdown
# [Feature Name] — Implementation Plan

## Overview

[Brief description of the implementation approach and organization]

## Current Implementation Status

[If applicable, describe what's already done]

---

## Phase 1: [Phase Name]

**Priority**: 🔴 HIGH | 🟡 MEDIUM | 🟢 LOW
**Milestone**: [MVP | v1.0.0 | v2.0.0]
**Dependencies**: [None | Phase X, Phase Y]

### 1. [Task Group Name]

- [ ] 1. [Task Group Name]
  - [Brief description of what this task group accomplishes]
  - _Requirements: Y, Z_
  
  - [ ] 1.1 [Sub-task description]
    - [Implementation detail]
    - [Implementation detail]
    - _Requirements: Y.1, Y.2_
  
  - [ ] 1.2 [Sub-task description]
    - [Implementation detail]
    - _Requirements: Z.1_
  
  - [ ]* 1.3 Write unit tests
    - [Test description]
    - _Requirements: Y, Z_

---

### 2. [Another Task Group Name]

- [ ] 2. [Another Task Group Name]
  - [Brief description of what this task group accomplishes]
  - _Requirements: A, B_
  
  - [ ] 2.1 [Sub-task]
    - [Details]
    - _Requirements: A.1_
  
  - [ ] 2.2 [Sub-task]
    - [Details]
    - _Requirements: A.2_

---

## Phase 2: [Phase Name]

[Continue with more phases...]
```

### Task Numbering Rules

**Parent tasks**: Required when you have sub-tasks

```markdown
### 1. Task Group Name

- [ ] 1. Task Group Name
  - Brief description of what this group accomplishes
  - _Requirements: X, Y_
  
  - [ ] 1.1 Create User model
    - Implementation details
    - _Requirements: X.1_
  
  - [ ] 1.2 Create Order model
    - Implementation details
    - _Requirements: X.2_
  
  - [ ] 1.3 Implement relationships
    - Implementation details
    - _Requirements: X.3_
  
  - [ ]* 1.4 Write unit tests
    - Test details
    - _Requirements: X_
```

**Key Points**:

- Sub-tasks are indented with 2 spaces under the parent
- Sub-task details are indented with 4 spaces total
- Optional tasks marked with `*` suffix (sub-tasks only)
- Parent tasks allow executing all sub-tasks together as a group

### Parent Task Format

Every task group with sub-tasks must have a parent task:

```markdown
### 8. Rules Engine Implementation

- [ ] 8. Rules Engine Implementation
  - Research rules engine patterns and implement rules engine with validation and precedence system
  - _Requirements: 11, 31, 71_
  - _Design Sections: 5, 8_

  - [ ] 8.1 Research rules engine patterns
    - Review Design Section 5 for engine requirements
    - Research validation and precedence patterns
    - Document implementation approach
    - _Requirements: 11, 31, 71_
    - _Design Sections: 5, 8_

  - [ ] 8.2 Create rule structure
    - Define rule schema
    - Implement rule parser
    - _Requirements: 11_
    - _Design Sections: 5_

  - [ ] 8.3 Implement validation
    - Add rule validation logic
    - Create validation error messages
    - _Requirements: 31_
    - _Design Sections: 8_

  - [ ] 8.4 Build precedence system
    - Implement rule ordering
    - Handle rule conflicts
    - _Requirements: 71_
    - _Design Sections: 8_
```

**CRITICAL Task Numbering Rules**:

- **Parent tasks**: Always numbered as `X.` (e.g., `8.`, `10.`, `15.`)
- **Research steps**: Always numbered as `X.1` (always first sub-task - NO X.0!)
- **Implementation steps**: Always numbered as `X.2`, `X.3`, `X.4`... continuing from research
- **NEVER use .0 numbering anywhere - decimal numbers ALWAYS start from .1**
- **Parent task title** matches the `### X. Title` heading above it
- **All sub-tasks are indented** 2 spaces under the parent checkbox
- **Research step (X.1) always comes first** in each task group

### Requirements Tracing

**MANDATORY**: Every task MUST reference the specific requirements it implements. This is not optional - it defines the task's success criteria.

```markdown
- [ ] 2.1 Create User model
  - Implement User class with validation
  - Add email validation
  - _Requirements: 1.2, 3.3, 5.1_  ← MANDATORY: Read these before implementing
```

**How to Use Requirements Tracing**:
1. **MANDATORY - Before starting**: Read each referenced requirement from `requirements.md`
2. **Understand acceptance criteria**: Know exactly what "done" means
3. **Validate implementation**: Ensure your code satisfies these requirements
4. **Traceability**: Links implementation back to business needs

### Design Section References

**MANDATORY**: Every task MUST reference the specific design sections that inform the implementation approach.

```markdown
- [ ] 2.1 Create User model
  - Implement User class with validation
  - _Design Sections: 2, 4_  ← MANDATORY: Read these design sections before implementing
```

**How to Use Design Section References**:
1. **MANDATORY - Before starting**: Read each referenced design section from `design.md`
2. **Understand technical constraints**: Know the architectural decisions that apply
3. **Follow design patterns**: Implement according to the specified approach
4. **Maintain consistency**: Ensure your implementation aligns with the overall design

**Combined Requirement**: Both `_Requirements: X, Y_` and `_Design Sections: A, B_` are MANDATORY for every task. You cannot properly implement a task without understanding both WHAT it must do (requirements) and HOW it fits into the system (design).

**If Links Are Missing During Implementation**:
1. Read full `requirements.md` and `design.md`
2. Identify relevant sections for the task
3. Update task with proper linking: `_Requirements: X, Y_` and `_Design Sections: A, B_`
4. If specs need sectioning, update them to have numbered sections
5. Only then proceed with implementation

### Phase Organization

Group related tasks into phases:

```markdown
## Phase 1: Foundation (Tasks 1-7)
## Phase 2: Core Features (Tasks 8-15)
## Phase 3: Advanced Features (Tasks 16-20)
## Phase 4: Testing and Documentation (Tasks 21-25)
```

## Context Files

### Research Summary Format

```markdown
# Research Summary: [Task Name]

**Date**: [YYYY-MM-DD]
**Task**: [Task number and description]
**Researcher**: [Name]

---

## Design Sections Reviewed

### Section X: [Section Name]
- **Key Insight 1**: [Description]
- **Key Insight 2**: [Description]
- **Constraint**: [Any constraints identified]

### Section Y: [Section Name]
- **Key Insight**: [Description]

---

## Requirements Reviewed

### Requirement N: [Requirement Title]
- **Key Constraint**: [Description]
- **Acceptance Criteria**: [Relevant criteria]
- **Implication**: [What this means for implementation]

---

## Best Practices Researched

### Practice 1: [Practice Name]
- **Source**: [URL or reference]
- **Description**: [What the practice is]
- **Applicability**: [How it applies to our case]
- **Recommendation**: [Should we use it?]

### Practice 2: [Practice Name]
- **Source**: [URL or reference]
- **Finding**: [What was learned]

---

## Recommended Approach

Based on the design sections, requirements, and research findings:

[Detailed description of the recommended implementation approach]

**Rationale**:
- [Reason 1]
- [Reason 2]

---

## Implementation Considerations

1. **[Consideration 1]**: [Description and impact]
2. **[Consideration 2]**: [Description and impact]
3. **[Consideration 3]**: [Description and impact]

---

## Gaps or Concerns

1. **[Gap/Concern 1]**: [Description]
   - **Impact**: [What's the impact]
   - **Mitigation**: [How to address]

2. **[Gap/Concern 2]**: [Description]
   - **Resolution**: [How it was resolved]

---

## Sources

1. [Source 1 Title] - [URL]
2. [Source 2 Title] - [URL]
3. [Source 3 Title] - [URL]

---

## Next Steps

1. [Step 1]
2. [Step 2]
3. [Step 3]
```

### Implementation Notes Format

```markdown
# Implementation Notes: [Task Name]

**Date**: [YYYY-MM-DD]
**Task**: [Task number and description]
**Status**: [In Progress | Completed | Blocked]

---

## Implementation Summary

[Brief description of what was implemented]

---

## Key Decisions

1. **[Decision 1]**: [What was decided]
   - **Rationale**: [Why]
   - **Alternatives Considered**: [What else was considered]

2. **[Decision 2]**: [What was decided]
   - **Rationale**: [Why]

---

## Challenges Encountered

1. **[Challenge 1]**: [Description]
   - **Resolution**: [How it was resolved]
   - **Lessons Learned**: [What was learned]

---

## Code Changes

### Files Created
- `path/to/file1.ts` - [Purpose]
- `path/to/file2.ts` - [Purpose]

### Files Modified
- `path/to/file3.ts` - [What changed]

---

## Testing

### Tests Added
- [Test description]
- [Test description]

### Test Results
- [Results summary]

---

## Documentation Updates

- [What documentation was updated]

---

## Next Steps

1. [Next step 1]
2. [Next step 2]
```

## File Naming Conventions

### Spec Files (Required)

```
specs/<feature-name>/requirements.md
specs/<feature-name>/design.md
specs/<feature-name>/tasks.md
```

### Context Files (Optional)

```
specs/<feature-name>/context/research-<task-number>.md
specs/<feature-name>/context/implementation-<task-number>.md
specs/<feature-name>/context/<descriptive-name>.md
```

## Validation Checklist

### Requirements Document

- [ ] Has Introduction section
- [ ] Has Glossary with all terms defined
- [ ] Each requirement has a user story
- [ ] Each acceptance criterion uses EARS pattern
- [ ] All acceptance criteria pass INCOSE quality rules
- [ ] No vague or ambiguous language
- [ ] All terms are defined in Glossary

### Design Document

- [ ] Has Overview section
- [ ] Has Architecture section
- [ ] Has Components and Interfaces section
- [ ] Has Data Models section
- [ ] Has Error Handling section
- [ ] Has Testing Strategy section
- [ ] All design decisions have rationale
- [ ] Addresses all requirements

### Tasks Document

- [ ] Has Overview section
- [ ] Tasks are numbered correctly
- [ ] Each task has sub-tasks
- [ ] Research steps (X.0) are present
- [ ] **MANDATORY**: Requirements are traced (_Requirements: X, Y_) - defines WHAT the task must accomplish
- [ ] **MANDATORY**: Design sections are referenced (_Design Sections: X_) - defines HOW the task fits into the system
- [ ] Optional tasks marked with `*`
- [ ] Tasks build incrementally

## Examples

See `specs/workspace-automation-workflows/` for comprehensive examples of all three file formats in a real-world, complex feature specification.

## Working with your development environment

### Creating Specs

Simply ask your development environment in the chat:

- "Create a spec for [feature name]"
- "I want to build [feature description]"
- "Help me spec out [feature idea]"

Your development environment will guide you through the three-phase workflow (see [spec-workflow-guide.md](spec-workflow-guide.md) for detailed process).

### Executing Tasks

1. Open the `tasks.md` file in your IDE
2. Click "Start task" next to the task you want to work on
3. Your development environment will execute the task and update the status
4. Review the implementation before proceeding to the next task

For detailed task execution guidelines, see [specification-driven-development.md](specification-driven-development.md#execution-guidelines).

### Validation

Your development environment automatically validates:

- Requirements format (EARS patterns, INCOSE rules) - see [quick-reference.md](quick-reference.md#incoce-quality-checklist)
- Design completeness (all requirements addressed)
- Task traceability (requirements references) - see [quick-reference.md](quick-reference.md#requirements-tracing)
- Implementation correctness (against requirements)

## Tips

1. **Start with requirements**: Don't skip to design
2. **Use the Glossary**: Define all terms upfront
3. **Be specific**: Vague requirements lead to vague implementations
4. **Trace everything**: Link tasks to requirements
5. **Research first**: Ground implementation in best practices
6. **Iterate**: Expect multiple rounds of refinement
7. **Get approval**: Explicit sign-off at each phase
