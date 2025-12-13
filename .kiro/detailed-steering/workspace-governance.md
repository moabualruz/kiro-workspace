# Workspace Governance

**Command**: Project isolation by default. Spec-driven execution. Explicit sharing only. No implicit dependencies.

## Rules

| Scenario | Action | Requirement |
|----------|--------|-------------|
| **Starting project work** | Check `.kiro/specs/<project>/`; read discovery → requirements → design → tasks; always load [specification-process](./specification-process.md) | Before any implementation |
| **Sharing code** | Document in `/shared/README.md`; explicit request only | Multiple projects need identical code |
| **Cross-project dependency** | Document in both READMEs; get approval; verify no cycles | Only when absolutely necessary |
| **New project** | Place in `/projects/<name>/`; create specs if needed; assume independence | Starting new project |
| **Modifying project** | Check project-specific specs first; verify patterns don't conflict | Before any changes |

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix to maintain isolation and clarity

| Resource Type | Project-Specific | Generic/Workspace |
|---------------|------------------|-------------------|
| **Specs** | `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*` | `.kiro/specs/workspace-*`, `.kiro/specs/steering-*` |
| **Detailed-Steering** | `ricecoder-*.md`, `opencode-*.md` | `architecture-standards.md`, `quality-standards.md` |
| **Documentation** | `projects/<name>/docs/` | Root docs (README.md, CONTRIBUTING.md) |
| **Configuration** | `projects/<name>/.kiro/` | `.kiro/config/`, `.kiro/steering/` |

## Sharing Criteria

**Create Shared For**: Multiple projects need identical code, explicit request, documented rationale
**Never Share**: Single-project code, language-specific implementations, experimental code

## Pattern Application

**Apply Workspace Patterns When**: Documented in steering, no conflicts, improves consistency
**Don't Apply When**: Project has alternative standard, conflicts with language idioms, reduces autonomy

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

- **Specs** (plan, design, spec, requirements): [specification-process.md](./specification-process.md)
- **Architecture** (architecture, project structure): [architecture-standards.md](./architecture-standards.md) + learning/best-practices/project-structures/
- **Quality** (quality, testing, setup): [quality-standards.md](./quality-standards.md) + learning/checklists/new-project-setup.md
- **Onboarding** (onboarding, getting started, setup): ONBOARDING.md + CONTRIBUTING.md + learning/templates/

## Resources

**Process**: [specification-process](./specification-process.md) | [architecture-standards](./architecture-standards.md) | [templates-boilerplates](./templates-boilerplates.md)

**Workspace**: QUICKSTART.md | ONBOARDING.md | CONTRIBUTING.md | GOVERNANCE.md

**Templates**: learning/boilerplates/ | learning/templates/documentation/ | learning/checklists/new-project-setup.md
