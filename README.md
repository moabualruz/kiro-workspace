# Multi-Project Workspace

This workspace is designed to support multiple isolated projects with optional grouping for related products.

## Structure

```text
.
├── projects/              # All project code (isolated by default)
├── shared/                # Shared resources (opt-in only)
├── best-practices/        # Universal best practices
├── boilerplates/          # Project templates
├── checklists/            # Development checklists
├── templates/             # Code templates
├── knowledge-base/        # Technical documentation
├── style-guides/          # Coding standards
├── operations/            # Operational procedures
├── automation/            # Scripts and tools
├── .kiro/                 # Kiro AI configuration
│   ├── steering/         # AI guidance rules
│   └── specs/            # Feature specifications
└── .vscode/               # Editor settings
```

## Key Principles

### 1. Isolation by Default

Each project under `/projects/` is completely independent:

- Own architecture and dependencies
- Own specifications and tasks
- Own context and conventions
- No automatic sharing of logic, schemas, or assets

### 2. Explicit Grouping

Projects can be grouped in subfolders for related products:

```text
projects/
  └── product-1/
      ├── mobile-app/
      ├── web-app/
      └── backend-service/
```

Grouping indicates intentional relationship but **does not automatically enable sharing**.

### 3. Opt-In Sharing

Shared resources are only used when explicitly requested:

- "These projects belong to the same product"
- "Enable shared schemas between X and Y"
- "Generate shared SDKs for these projects"

## Working with Projects

### Creating a New Project

Projects can be created at two levels:

1. **Independent Project**: `/projects/my-project/`
2. **Grouped Product**: `/projects/my-product/sub-project/`

### Creating Specs

Each project gets its own spec directory:

```text
.kiro/specs/
  └── my-project/
      ├── requirements.md
      ├── design.md
      └── tasks.md
```

### Using Shared Resources

The `/shared/` directory is opt-in:

- Only used when explicitly instructed
- Scoped to specific projects
- Never assumed globally

## Configuration

### Kiro AI

- **Steering Rules**: `.kiro/steering/*.md` - Guide AI behavior
- **Specs**: `.kiro/specs/<project>/` - Feature specifications per project

### MCP (Model Context Protocol)

- **User-level**: `~/.kiro/settings/mcp.json`
- **Workspace-level**: `.kiro/settings/mcp.json` (optional)

## Best Practices

1. **Keep projects isolated** unless there's a clear reason to share
2. **Use explicit instructions** when you want cross-project sharing
3. **Group related projects** in subfolders for clarity
4. **Document shared logic** when it's created
5. **One project at a time** during development and spec execution

## Getting Started

1. Create a new project directory under `/projects/`
2. Use Kiro to create a spec for your feature
3. Execute tasks one at a time
4. Keep context focused on the current project

For more details, see the steering files in `.kiro/steering/`.
