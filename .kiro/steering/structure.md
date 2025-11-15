---
inclusion: always
---

# Project Structure

## Directory Organization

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
├── automation/                  # Scripts and automation
├── .kiro/                       # Kiro configuration
│   ├── steering/               # AI assistant guidance
│   └── specs/                  # Feature specifications (per-project)
└── .vscode/                     # VS Code workspace settings
```

## Project Isolation Rules

### Top-Level Projects (`/projects/project-name/`)

Each project directly under `/projects/` is **completely isolated** by default:

- ✔ Own architecture
- ✔ Own context
- ✔ Own specs (`.kiro/specs/<project-name>/`)
- ✔ Own boilerplates
- ✔ Own best practices (filtered from global)
- ❌ No shared logic unless explicitly instructed
- ❌ No shared schemas unless explicitly instructed
- ❌ No shared assets unless explicitly instructed

### Grouped Projects (`/projects/product-name/sub-project/`)

Projects grouped in a subfolder MAY share logic/schemas **only when explicitly instructed**:

- Example: `/projects/product-1/mobile-app/` and `/projects/product-1/web-app/`
- Grouping indicates intentional relationship
- Sharing still requires explicit instruction

### Shared Resources (`/shared/`)

The `/shared/` directory is **opt-in only**:

- Only used when explicitly requested in prompts
- Examples of explicit requests:
  - "These projects belong to the same product"
  - "Enable cross-platform shared logic"
  - "These projects must share schemas"
  - "Generate shared SDKs for both frontend and backend"

## Configuration Files

### Kiro Configuration

- **Steering Rules**: `.kiro/steering/*.md` - Markdown files that guide AI assistant behavior
  - Always included by default unless front-matter specifies otherwise
  - Support file references via `#[[file:<relative_file_name>]]`
  - Apply rules project-by-project without connecting unrelated projects

- **Specs**: `.kiro/specs/<project-name>/` - Per-project feature specifications
  - `requirements.md` - Feature requirements with user stories
  - `design.md` - Technical design document
  - `tasks.md` - Implementation task list
  - Never merged across unrelated projects

### MCP Configuration

- **User-level**: `~/.kiro/settings/mcp.json` - Global MCP server configuration
- **Workspace-level**: `.kiro/settings/mcp.json` - Project-specific MCP settings (if exists)
  - Workspace config takes precedence over user config for conflicting server names

### VS Code Settings

- **Workspace Settings**: `.vscode/settings.json`
  - Workspace-wide editor configuration

## Conventions

- **Default Behavior**: Isolation (no cross-project assumptions)
- **Explicit Sharing**: Only when prompted with clear instructions
- **Per-Project Specs**: Each project gets its own spec directory
- **Per-Project Hooks**: Hooks don't cross projects unless explicitly unified
- **Configuration Format**: JSON/JSONC for configs, Markdown for documentation
- **Paths**: Relative to workspace root when possible
