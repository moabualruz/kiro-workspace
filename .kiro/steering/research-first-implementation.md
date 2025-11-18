# Research-First Implementation Behavior

## Core Principle

**Every task execution begins with research that is grounded in the requirements and design documents.** Research is not free-form exploration—it is guided by specific design sections and requirements that define what needs to be researched and why.

## Research-First Workflow

When executing any task with a research step (X.0):

### Step 1: Read Design Sections (REQUIRED)

- Locate the `_Design Sections:` tag in the research step
- Read each referenced design section from `design.md`
- Understand the architectural intent and constraints
- Note any specific patterns or approaches recommended
- **Do not skip this step**

### Step 2: Read Requirements (REQUIRED)

- Locate the `_Requirements:` tag in the research step
- Read each referenced requirement from `requirements.md`
- Understand the business need and acceptance criteria
- Note any constraints or non-functional requirements
- **Do not skip this step**

### Step 3: Research Best Practices (GUIDED)

- Based on the design sections and requirements, identify what needs to be researched
- Research should answer: "How do we best implement this design in this context?"
- Research should NOT invent new approaches—it should validate the design approach
- Focus on industry best practices that align with the design intent
- Document findings with sources and rationale

### Step 4: Document Findings (REQUIRED)

- Create a research summary document
- Include:
  - Design sections reviewed and key insights
  - Requirements reviewed and key constraints
  - Best practices researched and findings
  - Recommended approach based on research
  - Any gaps or concerns identified
- Store findings in project context for future reference
- **Do not proceed to implementation without this**

### Step 5: Implement Based on Research (REQUIRED)

- Implementation must be grounded in:
  - The design sections reviewed
  - The requirements reviewed
  - The research findings documented
- Implementation should NOT deviate from the design without explicit approval
- Implementation should NOT ignore requirements
- Implementation should apply best practices discovered in research

## Research Guidance by Design Section

### Design Sections 1-5: Core Data Models

**Research Focus**: Data structure design, schema validation, type systems

- Review workspace identity model requirements
- Research metadata storage patterns
- Research schema validation approaches
- Research type system design

### Design Sections 6-10: Workflow and Approval

**Research Focus**: State machines, workflow orchestration, approval patterns

- Review workflow phase definitions
- Research state machine patterns
- Research approval workflow implementations
- Research error handling strategies

### Design Sections 11-15: Code Generation

**Research Focus**: Template engines, code generation, validation

- Review generation architecture
- Research template engine patterns
- Research code generation best practices
- Research validation strategies

### Design Sections 16-20: Advanced Features

**Research Focus**: Extensibility, interoperability, advanced patterns

- Review extension points
- Research plugin architectures
- Research interoperability patterns
- Research advanced feature implementations

### Design Sections 21-25: User Experience

**Research Focus**: CLI design, user interaction, notifications

- Review CLI command patterns
- Research interactive prompt design
- Research notification systems
- Research user experience best practices

### Design Sections 26-35: Governance and Security

**Research Focus**: Rules engines, security, compliance, sustainability

- Review governance rules
- Research security patterns
- Research compliance enforcement
- Research sustainability practices

## Research Documentation Template

When documenting research findings, use this structure:

```markdown
# Research Summary: [Task Name]

## Design Sections Reviewed
- Section X: [Key insights]
- Section Y: [Key insights]

## Requirements Reviewed
- Requirement N: [Key constraints]
- Requirement M: [Key constraints]

## Best Practices Researched
- [Practice 1]: [Finding and source]
- [Practice 2]: [Finding and source]
- [Practice 3]: [Finding and source]

## Recommended Approach
[Based on design, requirements, and research findings]

## Implementation Considerations
- [Consideration 1]
- [Consideration 2]
- [Consideration 3]

## Gaps or Concerns
- [Gap 1]
- [Concern 1]

## Sources
- [Source 1]
- [Source 2]
```

## Enforcement Rules

### Rule 1: Design Sections Are Mandatory

- Every research step must reference design sections
- Design sections must be read before research begins
- Design sections guide the scope and focus of research
- **Violation**: Proceeding to research without reading design sections

### Rule 2: Requirements Are Mandatory

- Every research step must reference requirements
- Requirements must be read before research begins
- Requirements define constraints and acceptance criteria
- **Violation**: Proceeding to research without reading requirements

### Rule 3: Research Must Be Documented

- Research findings must be documented before implementation
- Documentation must reference design sections and requirements
- Documentation must include sources and rationale
- **Violation**: Implementing without documented research findings

### Rule 4: Implementation Must Be Grounded

- Implementation must follow the design sections reviewed
- Implementation must satisfy the requirements reviewed
- Implementation must apply the research findings documented
- **Violation**: Deviating from design or ignoring requirements

### Rule 5: No Free-Form Research

- Research is not exploration—it is validation
- Research validates that the design approach is sound
- Research identifies best practices that align with design
- **Violation**: Researching approaches that contradict the design

## When Research Findings Conflict with Design

If research reveals that the design approach has issues:

1. **Document the conflict** clearly
2. **Explain the issue** with evidence and sources
3. **Propose alternatives** with trade-offs
4. **Request design review** before proceeding
5. **Do not implement** until design is clarified

This ensures design decisions are made consciously, not accidentally overridden by implementation.

## Regeneration and Refinement Safety

By anchoring research to design sections and requirements:

- **Design changes** automatically update research focus
- **Requirement changes** automatically update research scope
- **Research findings** are preserved in project context
- **Implementation decisions** are traceable to design and requirements
- **No context is lost** during document regeneration or refinement

## Summary

Research-first implementation means:

✓ Read design sections first
✓ Read requirements second
✓ Research best practices third (guided by design and requirements)
✓ Document findings fourth
✓ Implement based on all of the above

**Not**: Free-form research followed by implementation that may or may not align with design.
