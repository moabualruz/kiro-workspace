# Specification Process (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Development Process Steering](./development-process-steering.md) - Generic development guidance with conditional links
- **Specialized Documents**: Development discovery, requirements, design, tasks, and execution steering documents

---

# Specification Process (Original Content)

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

- **Architecture Phase**: architecture-standards.md + ../../learning/best-practices/architecture/comprehensive-guide.md, ../../learning/best-practices/architecture/hexagonal-implementation-guide.md, ../../learning/best-practices/architecture/multi-tenant-guide.md, ../../learning/best-practices/architecture/offline-first-guide.md, ../../learning/best-practices/architecture/offline-first-architecture.md, ../../learning/best-practices/architecture/plugin-architecture.md, ../../learning/best-practices/architecture/domain-driven-design.md, ../../learning/best-practices/architecture/hexagonal-architecture.md, ../../learning/best-practices/architecture/modular-monolith.md, ../../learning/best-practices/architecture/microservices-architecture.md, ../../learning/best-practices/architecture/cqrs-pattern.md, ../../learning/best-practices/architecture/service-layer.md, ../../learning/best-practices/architecture/repository-pattern.md, ../../learning/best-practices/architecture/dependency-injection.md, ../../learning/best-practices/architecture/layered-architecture.md, ../../learning/best-practices/architecture/offline-first.md, ../../learning/best-practices/architecture/ddd-tactical-patterns.md, ../../learning/best-practices/architecture/cqrs-event-driven.md
- **Quality Phase**: quality-standards.md + ../../learning/best-practices/testing/comprehensive-guide.md, ../../learning/best-practices/testing/comprehensive-testing-framework.md, ../../learning/best-practices/testing/test-frameworks/README.md, ../../learning/best-practices/testing/test-frameworks/go-testing.md, ../../learning/best-practices/testing/test-frameworks/python-pytest.md, ../../learning/best-practices/testing/test-frameworks/typescript-jest.md, ../../learning/best-practices/testing/test-frameworks/dart-flutter.md, ../../learning/best-practices/testing/test-frameworks/kotlin-junit.md, ../../learning/best-practices/testing/test-frameworks/java-junit.md, ../../learning/best-practices/testing/test-frameworks/rust-cargo.md, ../../learning/best-practices/testing/async-testing-standard.md, ../../learning/best-practices/testing/accessibility-testing-standard.md, ../../learning/best-practices/testing/security-testing-standard.md, ../../learning/best-practices/testing/performance-testing-standard.md, ../../learning/best-practices/testing/contract-testing-standard.md, ../../learning/best-practices/testing/snapshot-testing-standard.md, ../../learning/best-practices/testing/e2e-testing-standard.md, ../../learning/best-practices/testing/property-based-testing-standard.md, ../../learning/best-practices/testing/integration-testing-standard.md, ../../learning/best-practices/testing/unit-testing-standard.md, ../../learning/best-practices/testing/rust/unit-testing.md, ../../learning/best-practices/testing/rust/test-organization.md, ../../learning/best-practices/testing/rust/test-fixtures.md, ../../learning/best-practices/testing/rust/snapshot-testing.md, ../../learning/best-practices/testing/rust/property-based-testing.md, ../../learning/best-practices/testing/rust/integration-testing.md, ../../learning/best-practices/testing/rust/dependency-isolation.md, ../../learning/best-practices/testing/rust/cli-testing.md, ../../learning/best-practices/testing/rust/async-testing.md, ../../learning/best-practices/testing/rust/README.md, ../../learning/best-practices/testing/testing-strategy.md, ../../learning/best-practices/testing/offline-first-testing.md
- **Governance**: workspace-governance.md + ../../learning/templates/documentation/faq-example.md, ../../learning/templates/documentation/faq-template.md, ../../learning/templates/documentation/troubleshooting-guide-example.md, ../../learning/templates/documentation/troubleshooting-guide-template.md, ../../learning/templates/documentation/feature-guide-example.md, ../../learning/templates/documentation/feature-guide-template.md, ../../learning/templates/documentation/api-documentation-example.md, ../../learning/templates/documentation/api-documentation-template.md

## Resources

**Knowledge Base**: ../../learning/knowledge-base/specification-driven-development/README.md, ../../learning/knowledge-base/specification-driven-development/INDEX.md, ../../learning/knowledge-base/specification-driven-development/training-guide.md, ../../learning/knowledge-base/specification-driven-development/spec-workflow-guide.md, ../../learning/knowledge-base/specification-driven-development/spec-file-formats.md, ../../learning/knowledge-base/specification-driven-development/spec-driven-development.md, ../../learning/knowledge-base/specification-driven-development/requirements-discovery.md, ../../learning/knowledge-base/specification-driven-development/quick-reference.md, ../../learning/knowledge-base/specification-driven-development/hierarchical-specs.md

**Process**: [architecture-standards](./architecture-standards.md) | [quality-standards](./quality-standards.md) | [workspace-governance](./workspace-governance.md)
