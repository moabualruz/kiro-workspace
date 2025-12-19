# Specification-Driven Development Training Guide

## Overview

This guide provides a structured approach to training developers in Specification-Driven Development (SDD), focusing on breaking down features from requirements through design to implementation tasks.

## Training Objectives

By the end of this training, developers will be able to:

1. Write unambiguous requirements using EARS patterns
2. Create comprehensive technical designs
3. Break down designs into actionable implementation tasks
4. Trace all work back to requirements
5. Apply Work Breakdown Structure (WBS) principles
6. Conduct effective research before implementation

## Module 1: Requirements Engineering (4 hours)

### Learning Objectives

- Understand the purpose of requirements
- Master EARS (Easy Approach to Requirements Syntax) patterns
- Apply INCOSE quality rules
- Write user stories with acceptance criteria

### Key Concepts

**What Makes a Good Requirement?**

- **Unambiguous**: Only one interpretation possible
- **Measurable**: Can be verified objectively
- **Testable**: Can be validated through testing
- **Traceable**: Can be linked to design and implementation
- **Complete**: Fully describes the need
- **Consistent**: Doesn't contradict other requirements

### EARS Patterns Deep Dive

#### 1. Ubiquitous Requirements (Always True)

**Format**: THE [System] SHALL [action]

**When to Use**: For requirements that apply at all times

**Examples**:

```
✅ THE Authentication_Service SHALL encrypt passwords using bcrypt
✅ THE API SHALL respond within 200 milliseconds for 95% of requests
✅ THE Database SHALL maintain ACID properties for all transactions
```

**Common Mistakes**:

```
❌ The system should be fast (vague)
❌ Passwords must be secure (not measurable)
❌ It shall work properly (ambiguous)
```

#### 2. Event-Driven Requirements

**Format**: WHEN [trigger], THE [System] SHALL [response]

**When to Use**: For requirements triggered by specific events

**Examples**:

```
✅ WHEN a User submits invalid credentials, THE System SHALL display an error message
✅ WHEN a payment fails, THE System SHALL send a notification to the administrator
✅ WHEN disk space exceeds 90%, THE System SHALL trigger an alert
```

#### 3. State-Driven Requirements

**Format**: WHILE [condition], THE [System] SHALL [action]

**When to Use**: For requirements that apply during specific states

**Examples**:

```
✅ WHILE a User is authenticated, THE API SHALL include the JWT token in all requests
✅ WHILE the system is in maintenance mode, THE System SHALL display a maintenance page
✅ WHILE a transaction is in progress, THE Database SHALL lock the affected records
```

#### 4. Unwanted Event Requirements

**Format**: IF [undesired condition], THEN THE [System] SHALL [response]

**When to Use**: For error handling and recovery

**Examples**:

```
✅ IF database connection fails, THEN THE System SHALL retry up to 3 times with exponential backoff
✅ IF API rate limit is exceeded, THEN THE System SHALL return HTTP 429 status code
✅ IF file upload exceeds 10MB, THEN THE System SHALL reject the upload
```

#### 5. Optional Feature Requirements

**Format**: WHERE [feature option], THE [System] SHALL [action]

**When to Use**: For conditional or configurable features

**Examples**:

```
✅ WHERE premium subscription is active, THE System SHALL enable advanced analytics
✅ WHERE multi-factor authentication is enabled, THE System SHALL require a second factor
✅ WHERE debug mode is active, THE System SHALL log detailed error information
```

### INCOSE Quality Checklist

For each requirement, verify:

1. **Active Voice**: "The system SHALL process" not "Processing shall be done"
2. **No Vague Terms**: Avoid "quickly", "easily", "user-friendly", "robust"
3. **No Escape Clauses**: Avoid "where possible", "if feasible", "as appropriate"
4. **No Negatives**: Use "SHALL" not "SHALL NOT" (state what it does, not what it doesn't)
5. **One Thought**: Each requirement addresses one specific need
6. **Explicit Conditions**: All conditions and criteria are clearly stated
7. **Consistent Terminology**: Use Glossary terms consistently
8. **No Pronouns**: Use specific names, not "it", "them", "they"
9. **No Absolutes**: Avoid "never", "always", "100%" unless truly absolute
10. **Solution-Free**: Focus on WHAT, not HOW

### Exercise 1: Requirements Writing (1 hour)

**Scenario**: You're building a user registration system.

**Task**: Write requirements for:

1. Email validation
2. Password strength requirements
3. Account activation
4. Duplicate email handling
5. Registration confirmation

**Expected Output**: 5 user stories with 2-3 acceptance criteria each using EARS patterns

### Exercise 2: Requirements Review (30 minutes)

**Task**: Review these requirements and identify issues:

```
1. The system should be secure
2. Users can register quickly
3. It must validate emails
4. The system will never lose data
5. Registration should work properly
```

**Expected Output**: Rewrite each requirement using EARS patterns and INCOSE rules

## Module 2: Design Specification (4 hours)

### Learning Objectives

- Translate requirements into technical design
- Define system architecture
- Specify components and interfaces
- Plan data models and error handling

### Key Concepts

**What Makes a Good Design?**

- **Complete**: Addresses all requirements
- **Coherent**: Components work together logically
- **Feasible**: Can be implemented with available technology
- **Maintainable**: Easy to understand and modify
- **Scalable**: Can grow with demand
- **Testable**: Can be validated

### Design Document Structure

#### 1. Overview Section

**Purpose**: High-level description of the solution

**Contents**:

- Problem statement
- Solution approach
- Key design decisions
- Technology choices

**Example**:

```markdown
## Overview

This design implements a user authentication system using JWT tokens
and bcrypt password hashing. The system follows a layered architecture
with clear separation between API, business logic, and data access layers.

Key decisions:
- JWT for stateless authentication (enables horizontal scaling)
- bcrypt for password hashing (industry standard, configurable cost)
- PostgreSQL for user storage (ACID compliance, proven reliability)
```

#### 2. Architecture Section

**Purpose**: System structure and component relationships

**Contents**:

- Architecture diagram
- Component descriptions
- Communication patterns
- Data flow

**Example**:

```markdown
## Architecture

### Layered Architecture

```

┌─────────────────────────────────────┐
│         API Layer                   │
│  (Controllers, Routes, Middleware)  │
└─────────────────────────────────────┘
           ↓
┌─────────────────────────────────────┐
│      Business Logic Layer           │
│  (Services, Domain Logic)           │
└─────────────────────────────────────┘
           ↓
┌─────────────────────────────────────┐
│      Data Access Layer              │
│  (Repositories, Database)           │
└─────────────────────────────────────┘

```

**Component Responsibilities**:
- API Layer: HTTP handling, request validation, response formatting
- Business Logic: Authentication logic, password hashing, token generation
- Data Access: User CRUD operations, database queries
```

#### 3. Components and Interfaces

**Purpose**: Detailed component specifications

**Contents**:

- Component responsibilities
- Public interfaces
- Dependencies
- Configuration

#### 4. Data Models

**Purpose**: Data structures and relationships

**Contents**:

- Entity definitions
- Relationships
- Validation rules
- Constraints

#### 5. Error Handling

**Purpose**: How errors are managed

**Contents**:

- Error categories
- Recovery strategies
- Logging approach
- User feedback

#### 6. Testing Strategy

**Purpose**: How the system will be tested

**Contents**:

- Unit testing approach
- Integration testing approach
- Test coverage goals
- Testing tools

### Design Principles

1. **Separation of Concerns**: Each component has a single, well-defined responsibility
2. **Dependency Inversion**: Depend on abstractions, not concrete implementations
3. **Interface Segregation**: Clients shouldn't depend on interfaces they don't use
4. **Single Responsibility**: Each class/module has one reason to change
5. **Open/Closed**: Open for extension, closed for modification

### Exercise 3: Design Creation (2 hours)

**Scenario**: Using the requirements from Exercise 1

**Task**: Create a design document including:

1. System architecture
2. Component specifications
3. Data models
4. Error handling strategy

**Expected Output**: Complete design.md file

### Exercise 4: Design Review (1 hour)

**Task**: Review a sample design and:

1. Verify all requirements are addressed
2. Identify missing components
3. Suggest improvements
4. Check for design smells

## Module 3: Work Breakdown Structure (4 hours)

### Learning Objectives

- Apply WBS principles to software development
- Break down design into implementation tasks
- Create actionable, traceable tasks
- Estimate task complexity

### Key Concepts

**Work Breakdown Structure (WBS)**

A hierarchical decomposition of work into smaller, manageable components. In software development, this means breaking down features into tasks that can be implemented incrementally.

**WBS Principles**:

1. **100% Rule**: WBS includes 100% of work, nothing more, nothing less
2. **Mutually Exclusive**: No overlap between tasks
3. **Outcome-Oriented**: Focus on deliverables, not activities
4. **Level of Detail**: Break down to actionable tasks (4-40 hours each)
5. **Hierarchical**: Organized in levels (epic → feature → task → sub-task)

### Task Breakdown Approach

#### Level 1: Epics (Top-Level)

Major implementation phases or components

**Example**:

```
1. Set up project structure and core interfaces
2. Implement authentication logic
3. Create API endpoints
4. Add database integration
5. Implement error handling
6. Add logging and monitoring
```

#### Level 2: Tasks

Specific implementation work within each epic

**Example** (for Epic 2):

```
2. Implement authentication logic
   2.1 Create password hashing service
   2.2 Implement JWT token generation
   2.3 Create token validation logic
   2.4 Implement session management
```

#### Level 3: Sub-Tasks

Detailed steps for each task

**Example** (for Task 2.1):

```
2.1 Create password hashing service
    - Define PasswordHasher interface
    - Implement bcrypt hashing
    - Add salt generation
    - Create hash verification method
    - Add configuration for cost factor
```

### Task Attributes

Each task MUST include:

1. **Clear Objective**: What needs to be accomplished
2. **MANDATORY Requirements Tracing**: `_Requirements: X, Y_` - which requirements it satisfies (MUST read these before implementing)
3. **MANDATORY Design References**: `_Design Sections: A, B_` - which design sections it implements (MUST read these before implementing)
4. **Dependencies**: What must be done first
5. **Acceptance Criteria**: How to know it's complete
6. **Estimated Effort**: Time estimate

**CRITICAL**: The requirements and design references are not optional - they define the task's success criteria and must be read before any implementation begins.

**MANDATORY Task Numbering Format**:
- Parent task: `X.` (e.g., `8. Task Name`)
- Research: `X.1` (always first - NO X.0!)
- Implementation: `X.2`, `X.3`, `X.4`... (continuing from research)
- **NEVER use .0 numbering anywhere - always start from .1!**

**If Links Are Missing**: When creating or executing tasks without proper linking, you must:
1. Read the full requirements and design documents
2. Identify relevant sections for the task
3. Update the task with proper `_Requirements:` and `_Design Sections:` references
4. Only then proceed with implementation

### Task Format

```markdown
- [ ] 2.1 Create password hashing service
  - Define PasswordHasher interface with hash() and verify() methods
  - Implement bcrypt algorithm with configurable cost factor
  - Add unit tests for hash generation and verification
  - _Requirements: 1.2, 3.1_
  - _Design Sections: 4, 7_
  - _Estimated: 4 hours_
```

### Research Steps

Every major task should start with a research step (X.0):

**Purpose**:

- Understand the problem domain
- Review relevant design sections
- Research best practices
- Document findings

**Format**:

```markdown
- [ ] 2.0 Research password hashing and JWT best practices
  - Review Design Section 4 (Authentication Architecture)
  - Review Requirements 1.2, 3.1 for security requirements
  - Research bcrypt vs argon2 vs scrypt
  - Research JWT token structure and claims
  - Research token expiration strategies
  - Document findings and recommendations
  - _Requirements: 1.2, 3.1_
  - _Design Sections: 4_
```

### Optional vs. Required Tasks

Mark tasks as optional (`*`) when they're not critical for MVP:

**Optional Tasks**:

- Unit tests (if time-constrained)
- Documentation (if can be added later)
- Performance optimization (if not critical initially)
- Additional logging (if basic logging suffices)

**Required Tasks**:

- Core functionality
- Security features
- Data integrity
- Error handling
- Integration points

**Example**:

```markdown
- [ ] 2.1 Implement password hashing
  - Core implementation
  - _Requirements: 1.2_

- [ ]* 2.2 Add comprehensive unit tests
  - Test all edge cases
  - _Requirements: 1.2_

- [ ]* 2.3 Add performance benchmarks
  - Measure hashing performance
  - _Requirements: 1.2_
```

### Exercise 5: Task Breakdown (2 hours)

**Scenario**: Using the design from Exercise 3

**Task**: Create a complete task list including:

1. Top-level epics (5-8)
2. Tasks for each epic (2-5 per epic)
3. Research steps (X.0)
4. Requirements tracing
5. Design section references

**Expected Output**: Complete tasks.md file

### Exercise 6: Task Estimation (1 hour)

**Task**: For each task in Exercise 5:

1. Estimate effort (hours)
2. Identify dependencies
3. Determine critical path
4. Create implementation timeline

## Module 4: Integration and Practice (4 hours)

### End-to-End Exercise

**Scenario**: Build a complete spec for a blog post management system

**Requirements**:

- Users can create, read, update, delete blog posts
- Posts have title, content, author, publish date
- Posts can be published or draft
- Users can comment on published posts
- Comments require moderation

**Deliverables**:

1. requirements.md (10-15 requirements)
2. design.md (complete design)
3. tasks.md (20-30 tasks)

**Time**: 3 hours

### Peer Review Exercise

**Task**: Exchange specs with another trainee and:

1. Review requirements for EARS compliance
2. Check design completeness
3. Verify task traceability
4. Provide constructive feedback

**Time**: 1 hour

## Best Practices Summary

### Requirements

1. Always use EARS patterns
2. Define all terms in Glossary
3. One requirement per acceptance criterion
4. Make requirements measurable
5. Avoid solution details

### Design

1. Address all requirements
2. Use diagrams for clarity
3. Document design decisions
4. Plan for error handling
5. Consider scalability

### Tasks

1. Start with research (X.0)
2. Break down to 4-40 hour tasks
3. Trace to requirements
4. Reference design sections
5. Mark optional tasks clearly

## Common Pitfalls

### Requirements

❌ Vague language ("user-friendly", "fast")
❌ Solution-focused ("using React")
❌ Missing acceptance criteria
❌ Ambiguous conditions
❌ Undefined terms

### Design

❌ Missing error handling
❌ No architecture diagram
❌ Incomplete component specs
❌ Ignoring requirements
❌ Over-engineering

### Tasks

❌ Tasks too large (>40 hours)
❌ Missing requirements tracing
❌ No research steps
❌ Unclear objectives
❌ Missing dependencies

## Assessment Criteria

### Requirements Quality (30%)

- EARS pattern compliance
- INCOSE quality rules
- Completeness
- Traceability

### Design Quality (35%)

- Addresses all requirements
- Clear architecture
- Complete specifications
- Feasibility

### Task Quality (35%)

- Appropriate granularity
- Requirements tracing
- Research steps included
- Clear objectives
- Realistic estimates

## Additional Resources

### Books

- "Writing Effective Use Cases" by Alistair Cockburn
- "Software Requirements" by Karl Wiegers
- "Design Patterns" by Gang of Four

### Online Resources

- INCOSE Guide to Writing Requirements
- EARS Notation Documentation
- Work Breakdown Structure Guide (PMI)

### Tools

- Requirements management: Jama, Doors, Visure
- Design tools: Lucidchart, Draw.io, PlantUML
- Task management: Jira, Azure DevOps, Linear

### Internal Resources

- [quick-reference.md](quick-reference.md) - Daily reference guide
- [spec-file-formats.md](spec-file-formats.md) - Complete templates
- [spec-workflow-guide.md](spec-workflow-guide.md) - Process workflows
- [requirements-discovery.md](requirements-discovery.md) - Research techniques
- [hierarchical-specs.md](hierarchical-specs.md) - Scaling guidance

## Continuous Improvement

After completing training:

1. **Practice regularly**: Create specs for all new features
2. **Seek feedback**: Have specs reviewed by peers
3. **Learn from examples**: Study well-written specs
4. **Iterate**: Refine your approach based on experience
5. **Share knowledge**: Help others learn SDD

## Certification

To be certified in Specification-Driven Development:

1. Complete all 4 modules
2. Pass the end-to-end exercise (80% or higher)
3. Successfully complete peer review
4. Demonstrate proficiency in:
   - EARS pattern usage
   - Design documentation
   - Task breakdown
   - Requirements tracing

---

**Training Duration**: 16 hours (2 days)
**Prerequisites**: Basic software development experience
**Format**: Hands-on with exercises and peer review
**Outcome**: Ability to create production-quality specifications
