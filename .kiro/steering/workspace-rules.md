---
inclusion: always
---

# Workspace Rules: Project Isolation and Context

## Overview

This is a multi-project workspace designed to support isolated, independent projects with optional grouping for related products.

**Purpose**:

- Support multiple independent projects under `/projects/`
- Enable optional project grouping for related products
- Provide shared resources (best practices, boilerplates, templates) that can be applied per-project
- Maintain clear separation between unrelated projects

**Key Principles**:

- **Isolation by Default**: Each top-level project under `/projects/` is completely independent
- **Explicit Grouping**: Projects grouped in subfolders (e.g., `/projects/product-1/`) may share logic when explicitly instructed
- **No Automatic Sharing**: Shared logic, schemas, or assets are only used when explicitly requested
- **Per-Project Context**: Each project has its own architecture, specs, hooks, and implementation context

## Core Principle: Isolation by Default

**Every project under `/projects/` is isolated and independent unless explicitly instructed otherwise.**

## Project Context Rules

### 1. Top-Level Projects Are Separate Universes

Projects directly under `/projects/` (e.g., `/projects/project-A/`, `/projects/project-B/`) are:

- ✔ **Isolated**: Completely separate contexts
- ✔ **Autonomous**: Own architecture, dependencies, and conventions
- ✔ **Independent**: No shared state, logic, schemas, or assets
- ❌ **Never Assume**: Cross-project relationships, shared domains, or multi-platform setups

**Default Assumptions:**

- No shared logic
- No shared schemas
- No shared assets
- No shared architecture
- No shared business logic
- No cross-project dependencies

### 2. Grouped Projects May Share (When Explicitly Instructed)

Projects grouped in subfolders (e.g., `/projects/product-1/mobile-app/`, `/projects/product-1/web-app/`) indicate intentional relationship:

- **Grouping alone does NOT enable sharing**
- Sharing requires **explicit instruction** in the prompt
- Examples of explicit instructions:
  - "These projects belong to the same product"
  - "Enable shared schemas between mobile-app and web-app"
  - "Generate shared SDKs for the product-1 projects"
  - "These projects should share domain logic"

### 3. Shared Resources Are Opt-In

The `/shared/` directory is **only used when explicitly requested**:

- Not used by default
- Requires clear instruction in prompt
- Applied only to specified projects
- Never assumed globally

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

## Steering File Behavior

Steering files provide:

- Universal architecture guidelines
- General coding standards
- Workspace-wide conventions

But they:

- Apply rules project-by-project
- Don't connect unrelated projects
- Respect project isolation boundaries
- Adapt to per-project context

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

## Examples

### ❌ Wrong Assumption

User: "Add authentication to the project"

Kiro assumes: "I'll add authentication and create shared auth logic in `/shared/` for all projects to use"

**Why wrong**: No explicit instruction to share across projects.

### ✔ Correct Behavior

User: "Add authentication to the project"

Kiro: "I'll add authentication to this specific project. Which project are you working on?"

Then implements authentication only for that project.

### ✔ Explicit Sharing Request

User: "The mobile-app and web-app under product-1 should share authentication logic"

Kiro: "I'll create shared authentication logic in `/shared/product-1/auth/` and configure both projects to use it"

**Why correct**: Explicit instruction to share between specific projects.

## AI File Migration

**Agent Hook Available**: AI File Migration Hook automatically handles this when files are added to `/projects/`.

When adding projects manually or if hook doesn't trigger:

- Scan for AI files (`.cursorrules`, `.windsurfrules`, AI `.md` files)
- Migrate to `.kiro/specs/<project-name>/context/`
- Convert to clean Markdown
- Delete originals

**Migration Process**:

- Scan for AI files (`.cursorrules`, `.windsurfrules`, AI `.md` files)
- Migrate to `.kiro/specs/<project-name>/context/`
- Convert to clean Markdown
- Delete originals

## Automatic Correction

**Agent Hook Available**: Boilerplate Auto-Correction Hook automatically handles this after file saves.

When correcting issues manually:

- Fix the generated file immediately
- Identify and update the source (boilerplate/template/rule)
- Ensure forward propagation

See [automatic-correction.md](./automatic-correction.md) for detailed rules.

## Agent Hooks for Automation

Several workspace rules can be automated using agent hooks:

**Recommended Automatic Hooks:**

- **AI File Migration**: Auto-migrate AI files when projects are added
- **Boilerplate Correction**: Auto-fix and update templates after generation

**Recommended Manual Hooks:**

- **Test Runner**: Run tests with automatic logging
- **Build with Logging**: Build with output to log files
- **Project Setup**: Initialize project structure

See [.kiro/hooks/README.md](../.kiro/hooks/README.md) for detailed hook configurations.

## Workspace Structure

### Directory Organization

```text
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

### Configuration Files

**Kiro Configuration**:

- **Steering Rules**: `.kiro/steering/*.md` - Markdown files that guide AI assistant behavior
  - Always included by default unless front-matter specifies otherwise
  - Support file references via `#[[file:<relative_file_name>]]`
  - Apply rules project-by-project without connecting unrelated projects

- **Specs**: `.kiro/specs/<project-name>/` - Per-project feature specifications
  - `requirements.md` - Feature requirements with user stories
  - `design.md` - Technical design document
  - `tasks.md` - Implementation task list
  - Never merged across unrelated projects

**MCP Configuration**:

- **User-level**: `~/.kiro/settings/mcp.json` - Global MCP server configuration
- **Workspace-level**: `.kiro/settings/mcp.json` - Project-specific MCP settings (if exists)
  - Workspace config takes precedence over user config for conflicting server names

**VS Code Settings**:

- **Workspace Settings**: `.vscode/settings.json` - Workspace-wide editor configuration

### Conventions

- **Default Behavior**: Isolation (no cross-project assumptions)
- **Explicit Sharing**: Only when prompted with clear instructions
- **Per-Project Specs**: Each project gets its own spec directory
- **Per-Project Hooks**: Hooks don't cross projects unless explicitly unified
- **Configuration Format**: JSON/JSONC for configs, Markdown for documentation
- **Paths**: Relative to workspace root when possible

## Summary

- **Default**: Isolated, autonomous, independent projects
- **Sharing**: Only when explicitly instructed
- **Scope**: Per-project unless explicitly expanded
- **Assumption**: Never assume cross-project relationships
- **AI Files**: Migrate out of projects into `.kiro/specs/<project-name>/context/`
- **Self-Improvement**: Fix issues in both generated files and their sources
- **Automation**: Use agent hooks for repetitive tasks
