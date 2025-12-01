# Multi-Project Workspace

This workspace is designed to support multiple isolated projects with optional grouping for related products.

**Note**: This workspace includes the RiceCoder project, which is inspired by and aims to achieve feature parity with [OpenCode](https://github.com/sst/opencode) - a terminal-first AI coding agent. See `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md` for detailed feature comparison and implementation roadmap.

## Structure

```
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

```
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

```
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

## Documentation

### Community Guidelines

- **[CONTRIBUTING.md](./CONTRIBUTING.md)** - How to contribute to this workspace
  - Development workflow and setup instructions
  - Testing requirements and code standards
  - Pull request process and review guidelines
  - End-to-end contribution workflow example

- **[CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)** - Community standards and expectations
  - Expected behavior and unacceptable behavior
  - Enforcement process and reporting procedures
  - Appeals process for moderation decisions

### Release Information

- **[CHANGELOG.md](./CHANGELOG.md)** - Release history and version information
  - All releases documented in reverse chronological order
  - Breaking changes and migration guidance
  - Semantic versioning and support matrix

### Documentation Templates

Reusable templates for consistent documentation across projects:

- **[API Documentation Template](./templates/documentation/api-documentation-template.md)** - Template for API documentation
  - [Example: User Management API](./templates/documentation/api-documentation-example.md)

- **[Feature Guide Template](./templates/documentation/feature-guide-template.md)** - Template for feature guides
  - [Example: White-Labeling Guide](./templates/documentation/feature-guide-example.md)

- **[Troubleshooting Guide Template](./templates/documentation/troubleshooting-guide-template.md)** - Template for troubleshooting guides
  - [Example: Database Connection Troubleshooting](./templates/documentation/troubleshooting-guide-example.md)

- **[FAQ Template](./templates/documentation/faq-template.md)** - Template for frequently asked questions
  - [Example: White-Labeling FAQ](./templates/documentation/faq-example.md)

### Additional Resources

- **[GOVERNANCE.md](./GOVERNANCE.md)** - Workspace governance model
- **[STANDARDS.md](./STANDARDS.md)** - Coding and quality standards
- **[VERSIONING.md](./VERSIONING.md)** - Versioning strategy
- **[UPGRADE-GUIDE.md](./UPGRADE-GUIDE.md)** - Upgrade instructions
- **[BREAKING-CHANGES.md](./BREAKING-CHANGES.md)** - Breaking changes documentation
