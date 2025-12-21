# Development Process Steering

**Command**: Follow sequential phases. Require human approval (unless the user explicitly grants unattended mode). Define acceptance criteria. Execute specifications completely.

## Core Principles

Spec-driven development with sequential phases. Human approval required between phases unless the user authorizes unattended mode. Acceptance criteria define success. Complete deliverables before proceeding.

## Process Overview

| Phase | Purpose | Deliverable | Time | Specialized Guidance |
|-------|---------|-------------|------|---------------------|
| **Discovery** | Understand problem | `context/discovery-and-hierarchy.md` | 20-40% | [Discovery Process](./development-discovery-steering.md) |
| **Requirements** | Define what to build | `requirements.md` | 30% | [Requirements Definition](./development-requirements-steering.md) |
| **Design** | Design how to build | `design.md` | 30% | [Design Specification](./development-design-steering.md) |
| **Tasks** | Break into tasks | `tasks.md` | 15% | [Task Planning](./development-tasks-steering.md) |
| **Execution** | Implement & validate | Working code | Varies | [Implementation Execution](./development-execution-steering.md) |

## Structure Requirements

**Location**: `.kiro/specs/<feature-name>/`
**Files**: context/discovery-and-hierarchy.md, requirements.md, design.md, tasks.md, README.md
**Traceability**: Every task traces to requirement, every requirement to discovery finding

## Usage Rules

**Use Specs For**: New features, architecture changes, new projects, feature enhancements, major refactoring
**Don't Use For**: Bug fixes, minor refactoring, performance optimizations, maintenance tasks

**Proceed When**: Phase complete, deliverables ready, human approval obtained (or unattended mode explicitly granted), no open questions
**Don't Proceed When**: Phase incomplete, missing deliverables, pending approval, open questions

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "plan", "design", "architect", "implement", "build", "create", "develop", "add feature", "new functionality", "enhancement", "spec"

**Intent Escalation**: If request lacks clear intent but includes project/spec, load this file and prompt for phase-specific action (e.g., 'Do you want to start with Requirements Synthesizer for this spec?').

**Phase Validation**: Before proceeding to next phase, verify current phase deliverables and approvals (defer approvals only if unattended mode is active)

## Conditional Loading

**Always Load**: When following spec-driven development, planning features, implementing specifications

**Load When Needed** (trigger keywords in parentheses):
- **Discovery Phase** (discovery, understand, problem, scope): [development-discovery-steering.md](./development-discovery-steering.md)
- **Requirements Phase** (requirements, define, what): [development-requirements-steering.md](./development-requirements-steering.md)
- **Design Phase** (design, architecture, how): [development-design-steering.md](./development-design-steering.md)
- **Tasks Phase** (tasks, break down, plan): [development-tasks-steering.md](./development-tasks-steering.md)
- **Execution Phase** (implement, code, validate): [development-execution-steering.md](./development-execution-steering.md)
- **Governance** (workspace, project, isolation): [workspace-governance-steering.md](./workspace-governance-steering.md)

## Resources

**Knowledge Base**: ../../learning/knowledge-base/specification-driven-development/README.md, ../../learning/knowledge-base/specification-driven-development/training-guide.md, ../../learning/knowledge-base/specification-driven-development/spec-workflow-guide.md
**Templates**: ../../learning/templates/documentation/faq-example.md, ../../learning/templates/documentation/troubleshooting-guide-example.md

## Unattended Mode

If the user explicitly grants unattended mode:
- Execute all phases sequentially without pausing for intermediate approval.
- Record every decision, research artifact, and task status as work progresses.
- Defer the consolidated review/approval conversation to the end of the unattended run.
- When unattended mode ends, resume the normal approval cadence.
