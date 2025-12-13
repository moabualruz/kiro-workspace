# Specification Process

**Command**: Sequential phases. Requirements before design. Human approval required. Acceptance criteria define success.

## Process

| Phase | Purpose | Deliverable | Time | Output |
|-------|---------|-------------|------|--------|
| **Discovery** | Understand problem | `context/discovery-and-hierarchy.md` | 20-40% | Feature hierarchy, MVP scope |
| **Requirements** | Define what to build | `requirements.md` | 30% | User stories, acceptance criteria |
| **Design** | Design how to build | `design.md` | 30% | Architecture, data models, algorithms |
| **Tasks** | Break into tasks | `tasks.md` | 15% | Hierarchical tasks, exit criteria |
| **Execution** | Implement & validate | Working code | Varies | All criteria satisfied |

## Structure

**Location**: `.kiro/specs/<feature-name>/`
**Files**: context/discovery-and-hierarchy.md, requirements.md, design.md, tasks.md, README.md (optional)
**Traceability**: Every task → requirement → discovery finding

## Naming Conventions

**Project-Specific Specs**: Use project name as prefix (e.g., `ricecoder-tui-improvement`, `ricecoder-lsp-integration`)
**Generic Specs**: No prefix for workspace improvements (e.g., `workspace-consolidation`, `steering-optimization`)
**Project-Specific Detailed-Steering**: Use project name as prefix (e.g., `ricecoder-reuse.md`, `ricecoder-wiki-documentation.md`)
**Generic Detailed-Steering**: No prefix for workspace-wide guidance (e.g., `architecture-standards.md`, `quality-standards.md`)

## Usage Rules

**Use Specs For**: New features, architecture changes, new projects, feature enhancements, major refactoring
**Don't Use For**: Bug fixes, minor refactoring, performance optimizations, maintenance tasks

**Proceed When**: Phase complete, deliverables ready, human approval obtained, no open questions
**Don't Proceed When**: Phase incomplete, missing deliverables, pending approval, open questions

## AI Assistant Guidelines

**Automatic Recognition**: Load this file immediately when detecting: "plan", "design", "architect", "implement", "build", "create", "develop", "add feature", "new functionality", "enhancement", "spec"

**Phase Validation**: Before proceeding to next phase, verify:

- Current phase deliverable exists and is complete
- All acceptance criteria are defined
- No unresolved questions or dependencies
- Human approval received (if required)

**File Creation**: Always create spec files in `.kiro/specs/<feature-name>/` directory structure

## Conditional Loading

**Always Load**: When working with feature specifications, following spec-driven development

**Load When Needed**:

- **Architecture Phase**: architecture-standards.md + learning/best-practices/architecture/
- **Quality Phase**: quality-standards.md + learning/best-practices/testing/
- **Governance**: workspace-governance.md + learning/templates/documentation/

## Resources

**Knowledge Base**: learning/knowledge-base/specification-driven-development/

**Process**: [architecture-standards](./architecture-standards.md) | [quality-standards](./quality-standards.md) | [workspace-governance](./workspace-governance.md)
