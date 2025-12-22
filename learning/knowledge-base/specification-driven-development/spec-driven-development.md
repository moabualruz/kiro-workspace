# Spec-Driven Development Methodology

## Overview

Spec-driven development is a structured approach to building complex features by creating requirements, design, and implementation plans before writing code. This methodology ensures clarity, consistency, and traceability throughout the development process.

## Core Principles

1. **Requirements First**: Define what needs to be built before deciding how to build it
2. **Design Before Implementation**: Create a comprehensive design that addresses all requirements
3. **Iterative Refinement**: Each phase requires explicit approval before proceeding
4. **Human-in-the-Loop**: Developers approve every major decision point
5. **Traceability**: Every implementation task traces back to specific requirements
6. **Research-Grounded**: Implementation is guided by design sections and requirements

## Three-Phase Workflow

### Phase 1: Requirements Gathering

**Purpose**: Transform a rough idea into structured, unambiguous requirements

**Format**: EARS (Easy Approach to Requirements Syntax) + INCOSE Quality Rules

**Structure**:

```markdown
# Requirements Document

## Introduction
[Summary of the feature/system]

## Glossary
- **Term**: Definition
- **System_Name**: Definition

## Requirements

### Requirement 1
**User Story**: As a [role], I want [feature], so that [benefit]

#### Acceptance Criteria
1. WHEN [event], THE [System] SHALL [response]
2. WHILE [state], THE [System] SHALL [response]
3. IF [condition], THEN THE [System] SHALL [response]
```

**EARS Patterns** (must use exactly one per criterion):

- **Ubiquitous**: THE <system> SHALL <response>
- **Event-driven**: WHEN <trigger>, THE <system> SHALL <response>
- **State-driven**: WHILE <condition>, THE <system> SHALL <response>
- **Unwanted event**: IF <condition>, THEN THE <system> SHALL <response>
- **Optional feature**: WHERE <option>, THE <system> SHALL <response>
- **Complex**: [WHERE] [WHILE] [WHEN/IF] THE <system> SHALL <response>

**INCOSE Quality Rules**:

- ✅ Active voice (who does what)
- ✅ No vague terms ("quickly", "adequate")
- ✅ No escape clauses ("where possible")
- ✅ No negative statements ("SHALL not...")
- ✅ One thought per requirement
- ✅ Explicit and measurable conditions
- ✅ Consistent, defined terminology
- ✅ No pronouns ("it", "them")
- ✅ No absolutes ("never", "always", "100%")
- ✅ Solution-free (focus on what, not how)

**Approval**: Developer must explicitly approve before moving to design

### Phase 2: Design Document

**Purpose**: Create a comprehensive technical design that addresses all requirements

**Structure**:

```markdown
# Design Document

## Overview
[High-level description of the solution]

## Architecture
[System architecture and component relationships]

## Components and Interfaces
[Detailed component descriptions]

## Data Models
[Data structures and schemas]

## Error Handling
[Error handling strategies]

## Testing Strategy
[Approach to testing, including TDD integration]
```

**Key Sections**:

1. **Overview**: High-level solution description
2. **Architecture**: System structure and relationships
3. **Components**: Detailed component specifications
4. **Data Models**: Schemas, types, and structures
5. **Error Handling**: How errors are managed
6. **Testing Strategy**: Testing approach, including TDD cycle and test descriptions for each component

**Design Principles**:

- Address all requirements from Phase 1
- Include diagrams when helpful (Mermaid format)
- Highlight design decisions and rationales
- Specify interfaces and contracts
- Define data flows and state management
- **Testing Integration**: Describe all tests for each component, with drafts and mocks if possible

**Approval**: Developer must explicitly approve before moving to tasks

### Phase 3: Implementation Tasks

**Purpose**: Break down the design into actionable coding tasks

**Format**: Numbered checkbox list with two-level hierarchy

**Structure**:

```markdown
# Implementation Plan

- [ ] 1. Set up project structure and core interfaces
  - Create directory structure
  - Define interfaces
  - _Requirements: 1.1, 1.2_

- [ ] 2. Implement data models
- [ ] 2.1 Create core data model interfaces
  - Write TypeScript interfaces
  - Implement validation
  - _Requirements: 2.1, 3.3_

- [ ] 2.2 Implement User model
  - Write User class
  - _Requirements: 1.2_

- [ ]* 2.3 Write unit tests
  - Create unit tests for User model
  - _Requirements: 2.1_
```

**Task Guidelines**:

- **Top-level tasks**: Major implementation steps (epics)
- **Sub-tasks**: Specific coding activities (numbered 1.1, 1.2, etc.)
- **Optional tasks**: Marked with `*` suffix (e.g., `- [ ]* 2.3 Write unit tests`)
- **Requirements tracing**: Each task references specific requirements
- **Incremental**: Each task builds on previous tasks
- **Code-focused**: Only tasks involving writing, modifying, or testing code
- **TDD Integration**: For implementation tasks, apply TDD cycle: write failing test first, then minimal code, then refactor

**Optional Task Pattern**:

- Testing tasks are marked optional (`*`) to focus on core functionality first
- Optional tasks can be skipped during execution
- Only sub-tasks can be optional, never top-level tasks
- Pattern: `- [ ]* 2.3 Write unit tests` ✅
- Wrong: `- [ ]* 2. Set up project structure` ❌

**Approval**: Developer chooses whether to keep optional tasks or make all required

## File Organization

Specs are stored in `specs/<feature-name>/`:

```
specs/<feature-name>/
├── requirements.md          # Phase 1: Requirements
├── design.md               # Phase 2: Design
├── tasks.md                # Phase 3: Implementation tasks
└── context/                # Supporting documents
    ├── research-*.md       # Research findings
    ├── implementation-*.md # Implementation notes
    └── *.md               # Other context files
```

## Test-Driven Development (TDD) within SSD

TDD is integrated into SSD to ensure quality and prevent regressions. While SSD provides the overall structure, TDD drives the implementation of individual components.

### TDD Cycle in SSD Context

1. **Red**: Write a failing test based on design specifications and requirements
2. **Green**: Write minimal code to pass the test
3. **Refactor**: Improve code while keeping tests passing, ensuring SOLID and SRP compliance

### TDD in SSD Phases

- **Requirements Phase**: Tests are described in acceptance criteria
- **Design Phase**: Test descriptions, drafts, and mocks are documented for each component
- **Tasks Phase**: Testing tasks are included, with TDD cycle applied to implementation tasks
- **Implementation Phase**: Use TDD for each task, writing tests first before code
- **Testing Phase**: Run all tests, including integration and manual verification

### TDD Benefits in SSD

- Ensures requirements are met through executable specifications
- Prevents regressions during refactoring
- Drives simple, focused designs
- Provides immediate feedback on implementation
- Integrates seamlessly with SSD's research-first approach

## Research-First Implementation

Every task begins with a research step (X.0) that is **grounded in requirements and design**:

### Research Step Structure

```markdown
- [ ] 8.0 Research rules engine patterns
  - Review Design Section 31 (Workspace Rules) for rule structure
  - Review Requirements 11, 31, 71 for governance requirements
  - Research rules engine design patterns
  - Research rule precedence algorithms
  - Document findings and apply to implementation
  - _Requirements: 11, 31, 71_
  - _Design Sections: 31_
```

### Research Workflow

1. **Read Design Sections**: Understand the intended architecture
2. **Read Requirements**: Understand the business needs
3. **Research Best Practices**: Investigate industry patterns
4. **Document Findings**: Create research summary
5. **Apply to Implementation**: Use findings to guide coding

### Research Documentation Template

```markdown
# Research Summary: [Task Name]

## Design Sections Reviewed
- Section X: [Key insights]

## Requirements Reviewed
- Requirement N: [Key constraints]

## Best Practices Researched
- [Practice 1]: [Finding and source]

## Recommended Approach
[Based on design, requirements, and research]

## Implementation Considerations
- [Consideration 1]

## Gaps or Concerns
- [Gap 1]

## Sources
- [Source 1]
```

## Execution Guidelines

### Starting a New Spec

1. **Identify the feature**: What are you building?
2. **Choose a feature name**: Use kebab-case (e.g., `user-authentication`)
3. **Create requirements**: Generate initial requirements document
4. **Iterate with user**: Refine until approved
5. **Create design**: Develop comprehensive design
6. **Iterate with user**: Refine until approved
7. **Create tasks**: Break down into implementation steps
8. **Iterate with user**: Refine until approved

### Executing Tasks

1. **Read the spec files**: Always read requirements.md, design.md, and tasks.md first
2. **Start with research**: Execute the X.0 research step
3. **Apply TDD**: For coding tasks, write failing tests first based on design specifications
4. **One task at a time**: Focus on a single task
5. **Follow sub-tasks**: Complete sub-tasks before parent task
6. **Skip optional tasks**: Unless explicitly requested
7. **Stop after completion**: Let user review before proceeding

### Task Status Management

Tasks use status markers:

- `- [ ]` Not started
- `- [-]` In progress
- `- [x]` Completed

Update task status as you work:

1. Mark task as in progress when starting
2. Mark task as completed when finished
3. Update parent task when all sub-tasks complete

## Benefits

### For Developers

- **Clarity**: Know exactly what to build
- **Confidence**: Design is validated before coding
- **Traceability**: Understand why each feature exists
- **Incremental Progress**: Build systematically
- **Reduced Rework**: Catch issues in design phase

### For Teams

- **Alignment**: Everyone understands the plan
- **Documentation**: Specs serve as living documentation
- **Review**: Easy to review before implementation
- **Onboarding**: New team members can understand features
- **Compliance**: Requirements are explicit and traceable

### For Projects

- **Quality**: Thoughtful design before coding
- **Consistency**: Structured approach across features
- **Maintainability**: Clear documentation of decisions
- **Testability**: Testing strategy defined upfront
- **Scalability**: Architecture planned for growth

## Common Patterns

### Simple Feature

```
Requirements: 5-10 user stories
Design: 3-5 pages
Tasks: 10-20 tasks
Timeline: 1-2 weeks
```

### Medium Feature

```
Requirements: 10-20 user stories
Design: 5-10 pages
Tasks: 20-40 tasks
Timeline: 2-4 weeks
```

### Complex Feature

```
Requirements: 20-35 user stories
Design: 10-20 pages
Tasks: 40-80 tasks
Timeline: 4-8 weeks
```

## Anti-Patterns to Avoid

❌ **Skipping requirements**: Jumping straight to design
❌ **Vague requirements**: Using ambiguous language
❌ **Design without approval**: Moving forward without user buy-in
❌ **Tasks without requirements**: Creating tasks that don't trace to requirements
❌ **Implementation without spec**: Coding before planning
❌ **Ignoring research**: Skipping the X.0 research steps
❌ **Auto-proceeding**: Moving to next task without user approval

## Integration with Development Workflow

### With Version Control

- Commit spec files before implementation
- Reference spec in commit messages
- Update specs as requirements evolve
- Tag releases with spec versions

### With CI/CD

- Validate requirements format
- Check task completion status
- Generate documentation from specs
- Track implementation progress

### With Project Management

- Import tasks into project management tools
- Track task completion
- Link code changes to tasks
- Report progress based on specs

## Example: Real-World Spec

See `specs/workspace-automation-workflows/` for a comprehensive example:

- **requirements.md**: 35 requirements with 100+ acceptance criteria
- **design.md**: 60+ design sections covering all aspects
- **tasks.md**: 80+ tasks organized into 13 phases
- **context/**: Research findings and implementation notes

This example demonstrates:

- EARS pattern usage
- INCOSE quality compliance
- Comprehensive design coverage
- Research-first implementation
- Traceability from requirements to tasks

## Tools and Automation

### your IDE Integration

- **Spec Creation**: Ask your development environment in chat to create a spec
- **Task Execution**: Click "Start task" in tasks.md
- **Status Tracking**: Automatic task status updates
- **Validation**: Real-time validation of spec format
- **Approval Gates**: your development environment asks for explicit approval at each phase

### Working with your development environment

**Creating a Spec**:

```
You: "Create a spec for user authentication"
your development environment: [Generates requirements.md]
      "Do the requirements look good?"
You: "Yes"
your development environment: [Generates design.md]
      "Does the design look good?"
You: "Approved"
your development environment: [Generates tasks.md]
      "Keep optional tasks or make all required?"
You: "Keep optional tasks"
your development environment: ✅ Spec complete, ready for implementation
```

**Executing Tasks**:

1. Open `specs/<feature-name>/tasks.md`
2. Click "Start task" next to a task
3. your development environment executes the task
4. Review and approve before next task

## Best Practices

1. **Start Small**: Begin with a simple feature to learn the process
2. **Iterate**: Expect multiple rounds of refinement
3. **Be Specific**: Use concrete, measurable criteria
4. **Trace Everything**: Link tasks to requirements
5. **Document Decisions**: Capture rationale in design
6. **Research First**: Ground implementation in best practices
7. **Apply TDD**: Write tests first for reliable, maintainable code
8. **One Task at a Time**: Focus on incremental progress
9. **Seek Approval**: Get explicit sign-off at each phase

## Conclusion

Spec-driven development provides a structured, systematic approach to building complex features. By separating requirements, design, and implementation into distinct phases with explicit approval gates, and integrating TDD for quality assurance, teams can build with confidence, clarity, and traceability.

The methodology scales from simple features to complex systems, and integrates seamlessly with modern development workflows including TDD practices. The key is discipline: resist the urge to jump straight to coding, invest time in thoughtful requirements and design first, and write tests before implementation to ensure reliability.
