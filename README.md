# Kiro Multi-Project Workspace

This workspace supports multiple isolated projects with comprehensive AI-driven development tooling.

## Structure

```
.
├── projects/              # Isolated project code
├── learning/              # Knowledge base and best practices
│   ├── best-practices/    # Universal development practices
│   ├── boilerplates/      # Project templates
│   ├── checklists/        # Development checklists
│   ├── knowledge-base/    # Technical documentation
│   ├── operations/        # Operational procedures
│   ├── scripts/           # Automation scripts
│   ├── shared/            # Shared resources (opt-in only)
│   ├── style-guides/      # Coding standards
│   └── templates/         # Code and documentation templates
├── .kiro/                 # Kiro AI configuration
│   ├── steering/          # AI guidance rules
│   ├── specs/             # Feature specifications
│   ├── config/            # Configuration files
│   ├── detailed-steering/ # Detailed AI steering rules
│   ├── hooks/             # Git hooks and automation
│   └── scripts/           # Workspace scripts
├── .agent/                # AI agent configuration
├── .github/               # GitHub workflows and templates
├── tests/                 # Workspace-level tests
└── [root docs]            # Governance and contribution docs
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

Shared resources in `/learning/shared/` are only used when explicitly requested:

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

The `/learning/shared/` directory is opt-in:

- Only used when explicitly instructed
- Scoped to specific projects
- Never assumed globally

## Configuration

### Kiro AI

- **Core Steering**: `.kiro/steering/*.md` - Core AI behavior guidance
- **Detailed Steering**: `.kiro/detailed-steering/*.md` - Language and domain specific rules
- **Specs**: `.kiro/specs/<project>/` - Feature specifications per project
- **Learning**: `learning/` - Accumulated knowledge and best practices

### AI Agent Configuration

- **Agent Guidelines**: `.agent/` - AI agent behavior standards
- **Workspace Config**: `.kiro/config/` - Workspace-specific AI settings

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

### Project Documentation

- **[RiceGrep](projects/ricecoder.wiki/RiceGrep.md)** - AI-enhanced code search tool
  - Full ripgrep compatibility with intelligent search features
  - AI-powered natural language queries and spelling correction
  - Advanced indexing, watch mode, and safe replace operations
  - Performance optimized with memory mapping and parallel processing

### Documentation Templates

Reusable templates for consistent documentation across projects:

- **[API Documentation Template](./learning/templates/documentation/api-documentation-template.md)** - Template for API documentation
- **[Feature Guide Template](./learning/templates/documentation/feature-guide-template.md)** - Template for feature guides
- **[Troubleshooting Guide Template](./learning/templates/documentation/troubleshooting-guide-template.md)** - Template for troubleshooting guides
- **[FAQ Template](./learning/templates/documentation/faq-template.md)** - Template for frequently asked questions

### Additional Resources

- **[GOVERNANCE.md](./GOVERNANCE.md)** - Workspace governance model
- **[STANDARDS.md](./STANDARDS.md)** - Coding and quality standards
- **[VERSIONING.md](./VERSIONING.md)** - Versioning strategy
- **[UPGRADE-GUIDE.md](./UPGRADE-GUIDE.md)** - Upgrade instructions
- **[BREAKING-CHANGES.md](./BREAKING-CHANGES.md)** - Breaking changes documentation
