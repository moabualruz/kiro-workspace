# Architecture Standards

**Command**: Project isolation. Metadata-driven design. Deterministic generation. Rust-first implementation.

## Standards

| Aspect | Requirement | Application |
|--------|-------------|-------------|
| **Project Structure** | `/projects/` independent; `/shared/` opt-in only | All new projects |
| **Code Generation** | Deterministic output; no timestamps/random; support all name cases | All generated code |
| **Module Organization** | Re-export in `mod.rs`; clean public APIs | All Rust projects |
| **Error Handling** | Explicit types with `thiserror`; no generic `String` errors | All public APIs |
| **Configuration** | YAML; runtime → project → user → defaults hierarchy | All configurable systems |
| **Layering** | Interfaces → Application → Domain boundaries | Multi-layer projects |

## Sharing Rules

**Create Shared For**: Multiple projects need identical code, explicit request, documented rationale
**Never Share**: Single-project code, language-specific implementations, experimental code

## Configuration Rules

**Use Config For**: Language behavior, runtime customization, multi-tenant settings, feature flags
**Never Config**: Core business logic, security decisions, performance-critical paths

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "architecture", "design patterns", "system design", "project structure", "module organization", "layered", "hexagonal", "DDD"

**Decision Support**: 
- Enforce project isolation requirements
- Validate sharing decisions against sharing rules
- Recommend appropriate architecture patterns
- Ensure configuration-driven design principles

## Conditional Loading

**Always Load**: When designing architecture, making decisions, setting up projects

**Load When Needed** (trigger keywords in parentheses):

- **Patterns** (hexagonal, DDD, microservices, event-driven): best-practices/architecture/{hexagonal,ddd,layered,microservices,event-driven,plugin}.md
- **Language** (rust, python, typescript, project structure): {lang}-standards.md + best-practices/project-structures/{lang}*
- **Scaffolding** (new project, scaffold, template): templates/ + boilerplates/ + knowledge-base/architecture/

## Resources

**Process**: [workspace-governance](./workspace-governance.md) | [configuration-driven-architecture](./configuration-driven-architecture.md) | [agent-architecture](./agent-architecture.md)

**Patterns**: best-practices/architecture/ | knowledge-base/architecture/

**Structure**: best-practices/project-structures/ | templates/ | boilerplates/
