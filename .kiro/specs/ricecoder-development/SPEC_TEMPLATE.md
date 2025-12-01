# RiceCoder Spec Template

**Purpose**: Template for creating consistent RiceCoder feature specs

---

## How to Use This Template

1. Copy this template to `.kiro/specs/ricecoder-{feature}/`
2. Create three files:
   - `requirements.md` - User stories and acceptance criteria
   - `design.md` - Architecture and design decisions
   - `tasks.md` - Implementation tasks
3. Fill in each section with feature-specific content
4. Link to PROJECT_STRUCTURE.md for context
5. Reference OpenCode features where applicable

---

## requirements.md Template

```markdown
# {Feature Name} - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 1, 2025

**Purpose**: Define requirements for {feature description}

---

## Overview

{Brief description of the feature and its purpose}

**Related OpenCode Features**: {Link to OpenCode docs if applicable}

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Glossary

- **{Term}**: {Definition}

---

## Requirements

### Requirement 1

**User Story**: As a {role}, I want {feature}, so that {benefit}

#### Acceptance Criteria

1. WHEN {event} THEN the system SHALL {response}
2. WHILE {state} THEN the system SHALL {response}
3. IF {condition} THEN the system SHALL {response}

---

## Non-Functional Requirements

### Performance
- {Performance requirement}

### Reliability
- {Reliability requirement}

### Security
- {Security requirement}

### Usability
- {Usability requirement}

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **OpenCode Analysis**: `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
```

---

## design.md Template

```markdown
# {Feature Name} - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## Overview

{High-level design overview}

**Inspired by**: {OpenCode feature if applicable}

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

{Architecture diagram or description}

---

## Components and Interfaces

### Component 1
- **Purpose**: {Purpose}
- **Responsibilities**: {Responsibilities}
- **Dependencies**: {Dependencies}

---

## Data Models

{Data model descriptions}

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: {Property Name}
*For any* {input}, {property statement}
**Validates: Requirements {ref}**

---

## Error Handling

{Error handling strategy}

---

## Testing Strategy

### Unit Testing
- {Unit test approach}

### Property-Based Testing
- {Property test approach}

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-{feature}/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
```

---

## tasks.md Template

```markdown
# {Feature Name} - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 1, 2025

---

## Overview

{Implementation approach}

**Related Specs**: 
- Requirements: `.kiro/specs/ricecoder-{feature}/requirements.md`
- Design: `.kiro/specs/ricecoder-{feature}/design.md`

---

## Implementation Plan

- [ ] 1. {Epic/Phase}
  - [ ] 1.1 {Task}
    - {Subtask}
    - {Subtask}
    - _Requirements: {ref}_
  
  - [ ]* 1.2 {Optional Task}
    - {Subtask}
    - _Requirements: {ref}_

- [ ] 2. {Epic/Phase}
  - [ ] 2.1 {Task}
    - {Subtask}
    - _Requirements: {ref}_

---

## Checkpoint

- [ ] Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
```

---

## Key Guidelines

### For All Specs

1. **Link to PROJECT_STRUCTURE.md** - Every spec should reference the project structure
2. **Reference OpenCode** - When applicable, link to OpenCode features
3. **Use EARS Format** - Requirements should use WHEN/THEN format
4. **Include Glossary** - Define domain-specific terms
5. **Document Dependencies** - Show what other specs this depends on
6. **Add Correctness Properties** - Include testable properties in design
7. **Create Checkpoints** - Include validation checkpoints in tasks

### For Requirements

- Start with user stories (As a..., I want..., so that...)
- Use WHEN/THEN format for acceptance criteria
- Include non-functional requirements
- Reference related OpenCode features
- Define all domain-specific terms

### For Design

- Include architecture overview
- Document components and interfaces
- Define data models
- Include correctness properties
- Describe error handling
- Outline testing strategy

### For Tasks

- Use hierarchical structure (1, 1.1, 1.2, 2, 2.1, etc.)
- Mark optional tasks with * (e.g., `- [ ]* 1.2`)
- Include requirement references
- Add checkpoints for validation
- Estimate effort where possible

---

## Spec Checklist

Before finalizing a spec, verify:

- [ ] Requirements are EARS-compliant (WHEN/THEN format)
- [ ] Glossary defines all domain terms
- [ ] Design includes architecture overview
- [ ] Design includes correctness properties
- [ ] Design includes error handling strategy
- [ ] Design includes testing strategy
- [ ] Tasks are hierarchical (1, 1.1, 1.2, etc.)
- [ ] Tasks reference requirements
- [ ] Tasks include checkpoints
- [ ] All links are correct
- [ ] OpenCode references are accurate
- [ ] PROJECT_STRUCTURE.md is referenced

---

## Example: Complete Spec Structure

```
.kiro/specs/ricecoder-example/
├── requirements.md
│   ├── Overview
│   ├── Glossary
│   ├── Requirements (with user stories and acceptance criteria)
│   └── Non-Functional Requirements
├── design.md
│   ├── Overview
│   ├── Architecture
│   ├── Components and Interfaces
│   ├── Data Models
│   ├── Correctness Properties
│   ├── Error Handling
│   └── Testing Strategy
└── tasks.md
    ├── Overview
    ├── Implementation Plan (hierarchical tasks)
    └── Checkpoints
```

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **OpenCode Feature Analysis**: `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`

