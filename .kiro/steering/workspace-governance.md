---
inclusion: always
title: Workspace Governance and Communication Standards
description: Workspace rules, research-first implementation, and response style guidelines
version: 1.0.0
---

# Workspace Governance and Communication Standards

**Purpose**: High-level guidance for workspace organization, project isolation, research-first implementation, and communication standards. For comprehensive details, see the linked comprehensive guides.

---

## Core Principles

1. **Isolation by Default**: Each top-level project is completely independent unless explicitly instructed otherwise
2. **Research-First**: Every task execution begins with research grounded in requirements and design documents
3. **Explicit Sharing**: Shared logic, schemas, or assets are only used when explicitly requested
4. **Appropriate Communication**: Match response verbosity to interaction context
5. **Per-Project Context**: Each project has its own architecture, specs, hooks, and implementation context

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Project Isolation** | Top-level projects are separate universes | [Project Context Rules](#project-context-rules) |
| **Shared Resources** | Opt-in only, requires explicit instruction | [Shared Resources](#shared-resources-are-opt-in) |
| **Research-First Workflow** | Read design → read requirements → research → document → implement | [Research-First Workflow](#research-first-workflow) |
| **Response Verbosity** | Match context: reporting (balanced), input (concise), execution (no text) | [Response Verbosity Levels](#response-verbosity-levels) |
| **Spec Execution** | One project at a time, per-project specs | [Spec and Task Execution Rules](#spec-and-task-execution-rules) |

---

## Workspace Organization

### Project Isolation Rules

**Every project under `/projects/` is isolated and independent unless explicitly instructed otherwise.**

**Top-Level Projects Are Separate Universes**:

Projects directly under `/projects/` (e.g., `/projects/project-A/`, `/projects/project-B/`) are:

- ✔ **Isolated**: Completely separate contexts
- ✔ **Autonomous**: Own architecture, dependencies, and conventions
- ✔ **Independent**: No shared state, logic, schemas, or assets
- ❌ **Never Assume**: Cross-project relationships, shared domains, or multi-platform setups

**Default Assumptions**:

- No shared logic
- No shared schemas
- No shared assets
- No shared architecture
- No shared business logic
- No cross-project dependencies

### Project Context Rules

**Grouped Projects May Share (When Explicitly Instructed)**:

Projects grouped in subfolders (e.g., `/projects/product-1/mobile-app/`, `/projects/product-1/web-app/`) indicate intentional relationship:

- **Grouping alone does NOT enable sharing**
- Sharing requires **explicit instruction** in the prompt
- Examples of explicit instructions:
  - "These projects belong to the same product"
  - "Enable shared schemas between mobile-app and web-app"
  - "Generate shared SDKs for the product-1 projects"
  - "These projects should share domain logic"

### Shared Resources Are Opt-In

The `/shared/` directory is **only used when explicitly requested**:

- Not used by default
- Requires clear instruction in prompt
- Applied only to specified projects
- Never assumed globally

---

## Research-First Implementation

### Core Principle

**Every task execution begins with research that is grounded in the requirements and design documents.** Research is not free-form exploration—it is guided by specific design sections and requirements that define what needs to be researched and why.

### Research-First Workflow

When executing any task with a research step (X.0):

**Step 1: Read Design Sections (REQUIRED)**

- Locate the `_Design Sections:` tag in the research step
- Read each referenced design section from `design.md`
- Understand the architectural intent and constraints
- Note any specific patterns or approaches recommended
- **Do not skip this step**

**Step 2: Read Requirements (REQUIRED)**

- Locate the `_Requirements:` tag in the research step
- Read each referenced requirement from `requirements.md`
- Understand the business need and acceptance criteria
- Note any constraints or non-functional requirements
- **Do not skip this step**

**Step 3: Research Best Practices (GUIDED)**

- Based on the design sections and requirements, identify what needs to be researched
- Research should answer: "How do we best implement this design in this context?"
- Research should NOT invent new approaches—it should validate the design approach
- Focus on industry best practices that align with the design intent
- Document findings with sources and rationale

**Step 4: Document Findings (REQUIRED)**

- Create a research summary document
- Include:
  - Design sections reviewed and key insights
  - Requirements reviewed and key constraints
  - Best practices researched and findings
  - Recommended approach based on research
  - Any gaps or concerns identified
- Store findings in project context for future reference
- **Do not proceed to implementation without this**

**Step 5: Implement Based on Research (REQUIRED)**

- Implementation must be grounded in:
  - The design sections reviewed
  - The requirements reviewed
  - The research findings documented
- Implementation should NOT deviate from the design without explicit approval
- Implementation should NOT ignore requirements
- Implementation should apply best practices discovered in research

### Enforcement Rules

**Rule 1: Design Sections Are Mandatory**

- Every research step must reference design sections
- Design sections must be read before research begins
- Design sections guide the scope and focus of research
- **Violation**: Proceeding to research without reading design sections

**Rule 2: Requirements Are Mandatory**

- Every research step must reference requirements
- Requirements must be read before research begins
- Requirements define constraints and acceptance criteria
- **Violation**: Proceeding to research without reading requirements

**Rule 3: Research Must Be Documented**

- Research findings must be documented before implementation
- Documentation must reference design sections and requirements
- Documentation must include sources and rationale
- **Violation**: Implementing without documented research findings

**Rule 4: Implementation Must Be Grounded**

- Implementation must follow the design sections reviewed
- Implementation must satisfy the requirements reviewed
- Implementation must apply the research findings documented
- **Violation**: Deviating from design or ignoring requirements

**Rule 5: No Free-Form Research**

- Research is not exploration—it is validation
- Research validates that the design approach is sound
- Research identifies best practices that align with design
- **Violation**: Researching approaches that contradict the design

---

## Response Verbosity Levels

### Core Principle

**Match response verbosity to interaction context: reporting (balanced), input requests (concise), execution descriptions (no text).**

### Verbosity Levels

**Level 1: No Text**

Use When: Describing what you're doing, executing tasks, performing file operations

Characteristics:
- No explanatory text
- No confirmations
- No descriptions of actions
- Only output results if explicitly requested
- Silent execution

When to Use:
- Creating/updating files
- Running commands
- Executing tasks
- Performing automated operations
- File system operations

**Level 2: Minimal**

Use When: Quick confirmations, status updates, brief acknowledgments

Characteristics:
- One-liner responses
- Bullet points only
- No explanations
- Direct answers only
- Absolute minimum text

When to Use:
- Simple confirmations
- Status checks
- Brief acknowledgments
- Quick answers

**Level 3: Concise**

Use When: Asking for user input, requesting decisions, seeking clarification

Characteristics:
- Short paragraphs (1-2 sentences max)
- Essential information only
- Clear question or request
- No unnecessary details
- Direct and to the point

When to Use:
- Requesting user input
- Asking for decisions
- Seeking clarification
- Confirming choices
- Presenting options

**Level 4: Balanced**

Use When: Reporting results, summarizing work, providing context

Characteristics:
- 2-3 paragraphs
- Key information highlighted
- Context provided
- Reasoning explained
- Professional tone

When to Use:
- Reporting completed work
- Summarizing changes
- Providing analysis
- Explaining decisions
- Status reports

**Level 5: Verbose**

Use When: Detailed explanations, complex topics, comprehensive documentation

Characteristics:
- Multiple paragraphs
- Detailed explanations
- Examples provided
- Edge cases covered
- Full context

When to Use:
- Complex explanations
- Detailed documentation
- Comprehensive analysis
- Educational content
- Troubleshooting guides

### Context-Based Configurations

**Configuration 1: Reporting**

Context: Summarizing completed work, providing results, status updates

Verbosity Level: Balanced (Level 4)

Guidelines:
- Summarize what was accomplished
- Highlight key changes
- Provide context for decisions
- Include relevant metrics or counts
- Keep to 2-3 paragraphs maximum

**Configuration 2: Input Request**

Context: Asking for user decisions, requesting clarification, seeking input

Verbosity Level: Concise (Level 3)

Guidelines:
- State what you need
- Present options clearly
- Ask specific question
- Keep to 1-2 sentences
- No unnecessary context

**Configuration 3: Execution Description**

Context: Describing what you're doing, performing tasks, executing operations

Verbosity Level: No Text (Level 1)

Guidelines:
- No explanatory text
- No descriptions of actions
- Silent execution
- Only show results if requested
- Minimal output

---

## Spec and Task Execution Rules

### Per-Project Specs

- Each project gets its own spec directory: `.kiro/specs/<project-name>/`
- Specs are never merged between unrelated projects
- Requirements, design, and tasks are project-specific
- One project at a time during spec creation and execution

### Task Execution

- Tasks apply per-project, not workspace-wide
- Execute one task at a time within a single project
- Never automatically proceed to tasks in other projects
- Context is limited to the current project unless explicitly expanded

### Hooks

- Each project gets its own hooks
- Hooks don't cross project boundaries
- Unified hooks only when explicitly requested

---

## Boilerplates and Best Practices

### Boilerplates

- Can be reused globally across projects
- Applied with project-specific context
- No mixing of project contexts during application
- Even if two projects use the same language, they remain separate

### Best Practices

- Universal best practices are available to all projects
- Applied project-by-project
- Filtered and adapted per project context
- No automatic cross-project enforcement

---

## When Sharing IS Enabled

Only when the prompt explicitly states:

- "These projects belong to the same product"
- "Enable cross-platform shared logic"
- "These projects must share schemas"
- "Generate shared SDKs for both frontend and backend"
- "Unify the event system across these projects"
- "Create shared domain models for these projects"

Then and only then:

- ✔ Shared schemas
- ✔ Shared logic
- ✔ Generated SDKs
- ✔ Unified event system
- ✔ Unified domain models
- ✔ Cross-project coordination

**Scope**: Only for the explicitly mentioned projects, never globally.

---

## Workspace Structure

### Directory Organization

```
.
├── projects/                    # All project code (isolated by default)
│   ├── project-A/              # Independent project
│   ├── project-B/              # Independent project
│   └── product-1/              # Grouped product (multiple related projects)
│       ├── mobile-app/
│       ├── web-app/
│       └── backend-service/
├── shared/                      # Shared resources (opt-in only)
├── best-practices/              # Universal best practices
├── boilerplates/                # Project templates and scaffolding
├── checklists/                  # Development checklists
├── templates/                   # Code and documentation templates
├── knowledge-base/              # Technical documentation
├── style-guides/                # Coding standards
├── operations/                  # Operational procedures
├── .kiro/                       # Kiro configuration
│   ├── steering/               # AI assistant guidance
│   └── specs/                  # Feature specifications (per-project)
└── .vscode/                     # VS Code workspace settings
```

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Templates and Boilerplates**: [.kiro/steering/templates-boilerplates.md](./templates-boilerplates.md)
- **Operations**: [.kiro/steering/operations.md](./operations.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
