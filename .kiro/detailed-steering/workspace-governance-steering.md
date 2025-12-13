# Workspace Governance Steering

**Command**: Maintain project isolation. Follow spec-driven development. Ensure explicit sharing. Enforce governance rules.

## Core Principles

Project isolation by default. Spec-driven execution. Explicit sharing only. No implicit dependencies.

## Governance Categories

| Category | Focus | Specialized Guidance |
|----------|-------|---------------------|
| **Project Isolation** | Independent development | [Project Isolation](./workspace-isolation-steering.md) |
| **Spec Management** | Specification processes | [Spec Management](./workspace-spec-steering.md) |
| **Sharing Rules** | Code sharing protocols | [Sharing Rules](./workspace-sharing-steering.md) |
| **Naming Conventions** | Consistent naming | [Naming Conventions](./workspace-naming-steering.md) |
| **Quality Enforcement** | Standards compliance | [Quality Enforcement](./workspace-quality-steering.md) |

## Rules

| Scenario | Action | Requirement |
|----------|--------|-------------|
| **Starting project work** | Check `.kiro/specs/<project>/`; read discovery → requirements → design → tasks; always load [development-process-steering](./development-process-steering.md) | Before any implementation |
| **Sharing code** | Document in `/shared/README.md`; explicit request only | Multiple projects need identical code |
| **Cross-project dependency** | Document in both READMEs; get approval; verify no cycles | Only when absolutely necessary |
| **New project** | Place in `/projects/<name>/`; create specs if needed; assume independence | Starting new project |
| **Modifying project** | Check project-specific specs first; verify patterns don't conflict | Before any changes |

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "new project", "project isolation", "workspace", "governance", "sharing", "cross-project", "project structure", "organization"

**Governance Enforcement**:
- Enforce project isolation by default
- Validate sharing decisions against criteria
- Ensure proper naming conventions
- Verify spec-driven development process

## Conditional Loading

**Always Load**: When starting projects, organizing workspace, setting up isolation

**Load When Needed** (trigger keywords in parentheses):
- **Project Isolation** (isolation, independence, boundaries): [workspace-isolation-steering.md](./workspace-isolation-steering.md)
- **Spec Management** (specs, specifications, process): [workspace-spec-steering.md](./workspace-spec-steering.md)
- **Code Sharing** (sharing, shared, dependencies): [workspace-sharing-steering.md](./workspace-sharing-steering.md)
- **Naming** (naming, conventions, prefixes): [workspace-naming-steering.md](./workspace-naming-steering.md)
- **Quality** (quality, standards, enforcement): [workspace-quality-steering.md](./workspace-quality-steering.md)

## Resources

**Process**: [development-process-steering](./development-process-steering.md)
**Templates**: ../../learning/templates/documentation/faq-example.md, ../../learning/templates/documentation/troubleshooting-guide-example.md