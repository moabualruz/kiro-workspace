# Specification-Driven Development (SDD) Methodology

## Overview

**Specification-Driven Development (SDD)** is a software engineering methodology that emphasizes creating comprehensive specifications—including requirements, design, and implementation plans—before writing any code. This approach ensures clarity, reduces rework, and improves software quality by catching issues early in the development process.

### Key Characteristics

- **Specifications First**: Requirements and design are documented before implementation
- **Structured Approach**: Three-phase workflow (Requirements → Design → Tasks)
- **Industry Standards**: Uses EARS patterns and INCOSE quality rules
- **Traceability**: Every implementation task traces back to specific requirements
- **Human-Centric**: Designed for human developers, with or without automation tools

## Core Principles

### 1. Specifications Before Code

All development starts with formal specifications that define:

- **What** needs to be built (requirements)
- **How** it will be built (design)
- **What steps** to build it (tasks)

### 2. Research-First Implementation

Every major implementation task begins with research:

- Review relevant design sections
- Study requirements being implemented
- Research best practices and patterns
- Document findings before coding

### 3. Traceability Throughout

Every element traces back to its source:

- Tasks reference specific requirements
- Design addresses all requirements
- Implementation follows design specifications
- Testing validates requirements

### 4. Iterative Refinement

Specifications are refined through multiple review cycles:

- Requirements: Multiple rounds until unambiguous
- Design: Iterated until complete and feasible
- Tasks: Refined until actionable and properly sized

### 5. Explicit Approval Gates

No phase proceeds without explicit approval:

- Requirements must be approved before design
- Design must be approved before tasks
- Tasks must be approved before implementation

## The Three-Phase Workflow

### Phase 1: Requirements Specification

**Purpose**: Define what needs to be built with complete clarity

**Activities**:

1. **Understand the Problem Space**
   - Define core problem and stakeholders
   - Analyze domain and constraints
   - Identify success criteria

2. **Write Requirements**
   - Create user stories with business value
   - Write acceptance criteria using EARS patterns
   - Ensure INCOSE quality compliance
   - Define all terms in a glossary

3. **Review and Refine**
   - Multiple iteration cycles
   - Address ambiguities and gaps
   - Get explicit stakeholder approval

**Output**: `requirements.md` - Complete, unambiguous requirements specification

**Success Criteria**:
- All terms defined in glossary
- Requirements use EARS patterns
- INCOSE quality rules satisfied
- Stakeholders explicitly approve

### Phase 2: Design Specification

**Purpose**: Define how the system will be built

**Activities**:

1. **Conduct Research**
   - Identify areas needing technical research
   - Study architectural patterns and technologies
   - Evaluate implementation options

2. **Create Design**
   - Define system architecture
   - Specify components and interfaces
   - Design data models and relationships
   - Plan error handling and testing strategy

3. **Review and Refine**
   - Verify all requirements are addressed
   - Assess technical feasibility
   - Get explicit approval

**Output**: `design.md` - Complete technical design specification

**Success Criteria**:
- All requirements addressed
- Architecture clearly defined
- Components fully specified
- Technical decisions documented

### Phase 3: Implementation Planning

**Purpose**: Break down the design into actionable tasks

**Activities**:

1. **Apply Work Breakdown Structure**
   - Decompose design into manageable tasks
   - Create hierarchical task structure
   - Estimate effort and dependencies

2. **Add Research Steps**
   - Insert X.0 research tasks for major work
   - Define research scope and deliverables

3. **Establish Traceability**
   - Link tasks to specific requirements
   - Reference relevant design sections
   - Mark optional vs. required tasks

4. **Review and Finalize**
   - Verify task granularity (4-40 hours)
   - Confirm complete coverage
   - Get explicit approval

**Output**: `tasks.md` - Actionable implementation plan

**Success Criteria**:
- Tasks properly sized and sequenced
- Requirements fully traced
- Research steps included
- Dependencies identified

## File Organization

Specifications are stored in `specs/<feature-name>/`:

```
specs/<feature-name>/
├── requirements.md          # Phase 1: Requirements
├── design.md               # Phase 2: Design
├── tasks.md                # Phase 3: Implementation tasks
└── context/                # Supporting research & notes
    ├── research-1.md       # Research findings for task 1
    ├── implementation-1.md # Implementation notes for task 1
    └── ...
```

### Context Files

**Research Summary Format** (`context/research-X.md`):

- Design sections reviewed
- Requirements analyzed
- Best practices researched
- Recommended approach
- Implementation considerations

**Implementation Notes Format** (`context/implementation-X.md`):

- Key decisions made
- Challenges encountered
- Code changes summary
- Testing completed
- Next steps

## Research-First Implementation

### Research Integration

Research is integrated into the parent task description and becomes the first numbered sub-task (X.1):

```
- [ ] 8. Rules Engine Implementation
  - Brief description of what this group accomplishes
  - _Requirements: 11, 31, 71_
  - _Design Sections: 5, 8_

  - [ ] 8.1 Research rules engine patterns
  - [ ] 8.2 Create rule structure
  - [ ] 8.3 Implement validation
  - [ ] 8.4 Build precedence system
```

For research documentation format, see [spec-file-formats.md](spec-file-formats.md#research-summary-format).

### Research Scope

**What to Research**:

- Relevant design sections and requirements
- Industry best practices and patterns
- Technology options and trade-offs
- Edge cases and error conditions
- Performance and security considerations

**Research Deliverables**:

- Documented findings and recommendations
- Technology choices with rationale
- Implementation approach
- Potential risks and mitigations

### Research Documentation

Research findings are documented in `context/research-X.md`:

```markdown
# Research Summary: Authentication Implementation

## Design Sections Reviewed

### Section 4: Security Architecture
- JWT tokens for stateless authentication
- bcrypt for password hashing
- Session management requirements

### Section 7: API Design
- RESTful endpoint structure
- Authentication middleware requirements

## Requirements Reviewed

### Requirement 1.2: Password Security
- Must use industry-standard hashing
- Must prevent rainbow table attacks

### Requirement 3.1: Session Management
- Must support stateless authentication
- Must handle token expiration

## Best Practices Researched

### JWT Token Security
- Use HS256 algorithm for HMAC signing
- Include expiration claims (exp)
- Implement token refresh mechanism
- Store tokens securely (httpOnly cookies)

### Password Hashing
- bcrypt recommended over MD5/SHA
- Cost factor 12 for production
- Salt automatically handled by bcrypt

## Recommended Approach

1. Use JWT for authentication tokens
2. Implement bcrypt with cost factor 12
3. Create token refresh mechanism
4. Store tokens in httpOnly cookies

## Implementation Considerations

- Token size impact on HTTP headers
- Database indexing for user lookups
- Rate limiting for authentication endpoints
- Logging sensitive operations without exposing data
```

## Execution Guidelines

### Task Execution Process

For detailed task execution workflow, see [spec-workflow-guide.md](spec-workflow-guide.md#task-execution-phase).

1. **Select Task**: Choose next task from `tasks.md` (see [spec-file-formats.md](spec-file-formats.md#tasks-document-format))
2. **MANDATORY: Load Linked Specifications**
   - **If Links Exist**: Read the referenced requirements (`_Requirements: X, Y_`) and design sections (`_Design Sections: A, B_`)
   - **If No Links Exist**: Follow the fallback process below
   - **Understand Task Goal**: The linked specs define WHAT the task must accomplish and HOW it fits into the system
   - **Validate Understanding**: Cannot proceed until you understand the relevant requirements and design constraints

### Fallback Process: When Tasks Lack Proper Linking

**If a task has no `_Requirements:` or `_Design Sections:` links:**

1. **Read Full Requirements Document** (`requirements.md`)
   - Identify which requirements this task implements
   - Note the requirement numbers/identifiers

2. **Read Full Design Document** (`design.md`)
   - Identify which design sections inform this task
   - If design lacks numbered sections, suggest updating it

3. **Update Task Linking**
   - Add `_Requirements: X, Y_` based on what you found
   - Add `_Design Sections: A, B_` based on relevant design parts
   - If design isn't sectioned, either:
     - Update design.md to add numbered sections, OR
     - Reference the full design document in task description

4. **If Updating Specs Isn't Possible**
   - Include full requirements and design context in task description
   - Document: "Read requirements.md sections X, Y and design.md sections A, B"
   - Or: "Read entire requirements.md and design.md for complete context"

5. **Proceed with Implementation**
   - Only start coding after understanding the relevant specs
   - Document any spec updates needed for future tasks
3. **Execute Research**: Complete X.1 research step (mandatory for all tasks - see Research-First Implementation above)
4. **Implement**: Write code following the specifications you just read
5. **Test**: Validate implementation meets the linked requirements
6. **Document**: Update task status and add notes (see [spec-file-formats.md](spec-file-formats.md#implementation-notes-format))
7. **Review**: Get approval before next task (see [spec-workflow-guide.md](spec-workflow-guide.md#approval-gates))

### Task Status Management

Tasks use checkbox format:

```
- [ ] 2.1 Implement password hashing
  - Create PasswordHasher service
  - Implement bcrypt algorithm
  - Add configuration for cost factor
  - _Requirements: 1.2_
  - _Design Sections: 4_
```

**Status Indicators**:
- `[ ]` Not started
- `[ ]` In progress (when started)
- `[x]` Completed

### Optional Tasks

Tasks marked with `*` are optional:

```
- [ ]* 2.3 Add comprehensive unit tests
  - Test edge cases
  - Achieve 80% coverage
  - _Requirements: 1.2_
```

**When to Keep Optional**:
- Building MVP or prototype
- Time-constrained development
- Proof of concept work

**When to Make Required**:
- Production releases
- Critical functionality
- Compliance requirements
- High-quality deliverables

### Task Granularity

**Good Task Size**: 4-40 hours of work

**Too Small** (< 4 hours):
- Creates overhead
- Too many context switches
- Hard to track progress

**Too Large** (> 40 hours):
- Hard to estimate accurately
- Increases risk of failure
- Difficult to review incrementally

### MANDATORY Task Numbering Format

**CRITICAL**: Follow this exact format to maintain consistency and traceability:

```
### 8. Rules Engine Implementation

- [ ] 8. Rules Engine Implementation
  - Brief description of what this group accomplishes
  - _Requirements: 11, 31, 71_
  - _Design Sections: 5, 8_

  - [ ] 8.0 Research rules engine patterns
    - Review design sections and requirements
    - Research implementation approaches
    - Document findings
    - _Requirements: 11, 31, 71_
    - _Design Sections: 5, 8_

  - [ ] 8.1 Create rule structure
    - Implementation details
    - _Requirements: 11_
    - _Design Sections: 5_

  - [ ] 8.2 Implement validation
    - Implementation details
    - _Requirements: 31_
    - _Design Sections: 8_

  - [ ] 8.3 Build precedence system
    - Implementation details
    - _Requirements: 71_
    - _Design Sections: 8_
```

**Numbering Rules**:
- **Parent task**: `X.` (e.g., `8.`) - matches the `### X.` heading
- **Research step**: `X.1` - always the first sub-task (no X.0 numbering!)
- **Implementation steps**: `X.2`, `X.3`, `X.4`... - continuing from research
- **NEVER use .0 numbering anywhere - always start from .1!**

### Dependencies and Sequencing

**Task Dependencies**:

- Research tasks (X.0) must complete before implementation (X.1+)
- Foundation tasks must complete before dependent features
- Integration tasks require all components

**Parallel Execution**:

- Independent tasks can be worked simultaneously
- Different team members can work on separate tasks
- Dependencies must be respected

## Quality Assurance

### Requirements Quality

**EARS Pattern Compliance** (see [quick-reference.md](quick-reference.md#ears-patterns-requirements) for complete table):

- Ubiquitous: THE [System] SHALL [action]
- Event-driven: WHEN [trigger], THE [System] SHALL [response]
- State-driven: WHILE [condition], THE [System] SHALL [action]
- Unwanted event: IF [undesired], THEN THE [System] SHALL [response]
- Optional: WHERE [option], THE [System] SHALL [action]

**INCOSE Quality Rules** (see [quick-reference.md](quick-reference.md#incoce-quality-checklist) for complete checklist):

- Active voice, no vague terms
- No escape clauses, no negatives
- One thought per requirement
- Explicit and measurable
- Consistent terminology

### Design Quality

**Completeness Checks**:

- All requirements addressed
- Architecture clearly defined
- Components fully specified
- Interfaces documented
- Error handling planned
- Testing strategy defined

**Technical Reviews**:

- Feasibility assessment
- Scalability evaluation
- Security considerations
- Performance requirements
- Integration points

### Task Quality

**MANDATORY Traceability Verification**:

- **MANDATORY**: Every task references specific requirements (`_Requirements: X, Y_`)
- **MANDATORY**: Every task references specific design sections (`_Design Sections: A, B_`)
- Dependencies are identified
- Acceptance criteria defined

**Implementation Rule**: You cannot start implementing any task until you have read and understood the linked requirements and design sections. This is not optional - it defines the task's success criteria.

**Granularity Review**:

- Tasks sized appropriately
- Research steps included
- Optional tasks marked correctly
- Effort estimates realistic

## Benefits

### For Individual Developers

- **Clarity**: Know exactly what to build before coding
- **Confidence**: Design validated before implementation
- **Reduced Rework**: Issues caught in specification phase
- **Better Estimation**: Clear scope enables accurate planning
- **Knowledge Building**: Research creates deeper understanding

### For Development Teams

- **Shared Understanding**: Team alignment on requirements and design
- **Consistent Quality**: Structured approach reduces variability
- **Predictable Delivery**: Clear specifications enable better planning
- **Knowledge Transfer**: Documentation serves as team knowledge base
- **Scalability**: Methodology works for teams of any size

### For Organizations

- **Compliance**: Documented requirements and design for audits
- **Risk Reduction**: Issues identified early in process
- **Quality Improvement**: Systematic approach improves outcomes
- **Cost Efficiency**: Fewer defects, less rework
- **Predictability**: Consistent delivery timelines

## Anti-Patterns and Pitfalls

### ❌ Skipping Phases

**Problem**: Jumping directly to coding without specifications

**Consequences**:
- Unclear requirements discovered during implementation
- Design decisions made without full context
- Rework when requirements change
- Poor quality and missed edge cases

**Solution**: Always complete all three phases before implementation

### ❌ Vague Requirements

**Problem**: Requirements that can be interpreted multiple ways

**Examples**:
- "System should be fast"
- "User interface should be intuitive"
- "Data should be secure"

**Solution**: Use EARS patterns and measurable criteria

### ❌ Design Without Requirements

**Problem**: Creating design before requirements are finalized

**Consequences**:
- Design doesn't address actual needs
- Requirements discovered during design phase
- Architecture doesn't match business goals

**Solution**: Requirements must be approved before design begins

### ❌ Tasks Without Traceability

**Problem**: Implementation tasks not linked to requirements

**Consequences**:
- Tasks may not contribute to business value
- Requirements may be missed
- Changes hard to track and validate

**Solution**: Every task must reference specific requirements

### ❌ Skipping Research

**Problem**: Implementing without understanding the domain

**Consequences**:
- Poor technical decisions
- Reinventing solved problems
- Security vulnerabilities
- Performance issues

**Solution**: Always complete research steps before implementation

### ❌ Auto-Proceeding

**Problem**: Moving to next task without user review

**Consequences**:
- Issues not caught early
- Direction changes not incorporated
- Quality issues accumulate

**Solution**: Stop after each task for explicit approval

## Integration with Development Workflow

### With Automation Tools

SDD works with or without automation:

**With Automation**:
- Tools can generate initial spec drafts
- Validate format compliance
- Track task progress
- Generate reports

**Without Automation**:
- Manual creation and validation
- Human review and approval
- Manual progress tracking

### Version Control Integration

Specifications are version controlled alongside code:

```
specs/user-authentication/
├── requirements.md    # Versioned with feature
├── design.md         # Versioned with feature
├── tasks.md          # Updated during development
└── context/          # Implementation artifacts
```

### Branching Strategy

Feature branches include specification changes:

```
feature/user-authentication
├── specs/user-authentication/  # Spec changes
├── src/auth/                  # Implementation
├── tests/auth/                # Tests
└── docs/auth/                 # Documentation
```

### Code Review Integration

Code reviews validate implementation against specifications:

**Review Checklist**:
- [ ] Implementation matches design
- [ ] Requirements are satisfied
- [ ] Edge cases handled
- [ ] Error conditions managed
- [ ] Tests validate requirements

## Scaling SDD

### Small Projects (1-2 developers)

**Simplified Approach**:
- Single person creates all specifications
- Combined requirements + design phase
- Simplified task breakdown
- Self-review and approval

**Timeline**: 1-2 days for specification, 1-2 weeks implementation

### Medium Projects (3-10 developers)

**Team Approach**:
- Product owner writes requirements
- Technical lead creates design
- Team reviews and approves
- Developers execute tasks

**Timeline**: 1 week specification, 2-4 weeks implementation

### Large Projects (10+ developers)

**Structured Process**:
- Dedicated specification team
- Formal review and approval processes
- Hierarchical specifications
- Multiple milestones and phases

**Timeline**: 2-4 weeks specification, 2-6 months implementation

### Enterprise Projects

**Governance Approach**:
- Formal approval gates
- Compliance and audit requirements
- Multiple stakeholder reviews
- Integration with existing processes

**Timeline**: 1-3 months specification, 6-18 months implementation

## Common Questions

### "Isn't this overkill for small features?"

**Answer**: For small features, SDD can be lightweight:

- Simple requirements (3-5 user stories)
- Basic design (1-2 pages)
- Minimal tasks (5-10 items)
- Combined phases where appropriate

The key is proportionality - scale the process to the feature size.

### "What if requirements change?"

**Answer**: Change management is built into SDD:

1. Update affected requirements
2. Assess design impact
3. Modify relevant tasks
4. Get approval for changes
5. Update traceability

Changes are tracked and their impact assessed.

### "How do I handle technical debt?"

**Answer**: SDD helps prevent technical debt:

- Research ensures best practices
- Design considers maintainability
- Tasks include refactoring when needed
- Specifications document technical decisions

### "What about agile development?"

**Answer**: SDD complements agile:

- Specifications provide the "what" for agile's "how"
- Iterative refinement fits agile cycles
- User stories work within SDD framework
- Continuous delivery benefits from clear specifications

## Getting Started

### Quick Start Guide

1. **Choose a Feature**: Pick a small, well-understood feature
2. **Write Requirements**: Create `requirements.md` with user stories and EARS criteria (see [spec-file-formats.md](spec-file-formats.md#requirements-document-format))
3. **Create Design**: Write `design.md` with architecture and components (see [spec-file-formats.md](spec-file-formats.md#design-document-format))
4. **Break into Tasks**: Create `tasks.md` with actionable implementation steps (see [spec-file-formats.md](spec-file-formats.md#tasks-document-format))
5. **Execute**: Follow tasks in order, researching before implementing (see [spec-workflow-guide.md](spec-workflow-guide.md#task-execution-phase))
6. **Iterate**: Refine your approach based on experience

### Learning Resources

- **[quick-reference.md](quick-reference.md)**: One-page cheat sheet with EARS patterns and task numbering
- **[spec-file-formats.md](spec-file-formats.md)**: Complete templates and format specifications
- **[spec-workflow-guide.md](spec-workflow-guide.md)**: Visual workflow guide with process diagrams
- **[training-guide.md](training-guide.md)**: Comprehensive training program for team adoption
- **[requirements-discovery.md](requirements-discovery.md)**: Systematic requirements research techniques
- **[hierarchical-specs.md](hierarchical-specs.md)**: Scaling SDD for large projects and teams

### Real Examples

See `specs/workspace-automation-workflows/` for a complete example:
- 35 requirements with full EARS compliance
- 60+ design sections with architecture diagrams
- 80+ tasks with complete traceability
- Research and implementation context files

## Conclusion

Specification-Driven Development provides a systematic, quality-focused approach to software development. By emphasizing specifications before code, research before implementation, and traceability throughout, SDD helps teams build better software with fewer defects and less rework.

The methodology scales from small features to large enterprise projects, works with any development process, and integrates well with modern tooling and practices. Most importantly, SDD puts clarity and quality first, ensuring that what gets built is what was actually needed.

---

**Related Documentation**:
- [Quick Reference](quick-reference.md) - One-page cheat sheet
- [Spec File Formats](spec-file-formats.md) - Templates and examples
- [Spec Workflow Guide](spec-workflow-guide.md) - Visual workflow guide
- [Training Guide](training-guide.md) - Comprehensive training program
- [Hierarchical Specs](hierarchical-specs.md) - Large project management
- [Requirements Discovery](requirements-discovery.md) - Research and elicitation