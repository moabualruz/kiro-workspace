# Workspace Structure

## Organization

**Core Principle**: Project isolation with explicit sharing. Each project is independent; shared resources require justification.

```text
kiro-workspace/
├── projects/                    # Independent implementations (isolated)
├── learning/                    # Knowledge base and best practices
│   ├── best-practices/          # Implementation guides by domain
│   ├── knowledge-base/          # Technical reference by language/topic
│   ├── style-guides/            # Language coding standards
│   ├── templates/               # Code generation templates
│   ├── checklists/              # Quality assurance checklists
│   ├── operations/              # Deployment & maintenance procedures
│   ├── boilerplates/            # Project scaffolding by language/framework
│   ├── scripts/                 # Automation scripts
│   └── shared/                  # Explicit shared resources only
├── .ai/                      # Governance & configuration
│   ├── steering/               # Core rules (3 files, always loaded)
│   ├── grains/      # Comprehensive guidance (conditional)
│   ├── specs/                  # Feature specifications
│   ├── config/                 # Configuration files
│   ├── hooks/                  # Git hooks and automation
│   └── scripts/                # Workspace scripts
├── .agent/                     # AI agent configuration
├── .github/                    # GitHub workflows and templates
├── tests/                      # Workspace-level tests
└── [Root Docs]                 # Governance, standards, guides
```

## Steering Architecture

**Three-tier conditional loading system**:

```text
.ai/steering/                 # Always loaded (minimal)
├── product.md                  # Vision & philosophy
├── structure.md               # This file
└── tech.md                    # Technology standards

.ai/control-sack/grains/       # Load based on task
├── *-steering.md              # Parent documents (generic, conditional links)
│   ├── development-process-steering.md    # Spec-driven development
│   ├── quality-steering.md               # Code quality standards
│   ├── operations-steering.md            # Operations & deployment
│   ├── architecture-steering.md          # System architecture
│   ├── security-steering.md              # Security practices
│   ├── ricecoder-steering.md             # RiceCoder development
│   └── workspace-governance-steering.md  # Project governance
├── *-steering.md             # Specialized implementations
│   ├── quality-*-steering.md             # Formatting, linting, testing, etc.
│   ├── operations-*-steering.md          # Command execution, logging, etc.
│   ├── development-*-steering.md         # Discovery, requirements, etc.
│   └── architecture-*-steering.md        # System, configuration, etc.
├── language-steering.md        # Multi-language guidance
├── [Language-Specific]        # rust-*, typescript-*, python-*, go-*, java-*
└── [Specialized]              # agent-*, lsp-*, white-labeling-*, etc.
```

## Key Patterns

**Project Isolation**: Independent codebases, separate specs, no shared dependencies
**Spec-Driven Development**: Discovery → Requirements → Design → Tasks → Execution (always load [specification-process](../grains/specification-process.md))
**Configuration-Driven**: Extensible via YAML/JSON, not code changes
**Modular Architecture**: Interface/Analysis/Transformation components

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix
- Specs: `.ai/specs/{project}-*`
- grains: `{project}-*.md`

**Generic Resources**: No prefix for workspace-wide guidance
- Specs: `.ai/specs/workspace-*`, `.ai/specs/steering-*`
- grains: `architecture-standards.md`, `quality-standards.md`

## Resource Categories

**learning/best-practices/**: Implementation guides (architecture, security, testing, etc.)
**learning/knowledge-base/**: Technical docs (rust/, typescript/, architecture/, patterns/)
**learning/boilerplates/**: Project templates (rust-*, typescript-*, python-*, go-*, java-*, etc.)
**learning/style-guides/**: Language coding standards (rust.md, typescript.md, etc.)
**learning/operations/**: Deployment procedures (kubernetes/, ansible/, ci-examples/)
**learning/checklists/**: QA checklists (security-review.md, deployment-preparation.md)
**learning/templates/**: Code generation templates
**learning/scripts/**: Automation scripts

## Conditional Loading

**Always Load**: This file (workspace organization)

**Load When Needed** (trigger keywords in parentheses):
- **New Projects** (new project, scaffold, create project): [workspace-governance-steering.md](../grains/workspace-governance-steering.md) + templates/ + boilerplates/
- **Architecture** (architecture, design patterns, system design): [architecture-steering.md](../grains/architecture-steering.md) + best-practices/architecture/
- **Language Work** (rust, python, typescript, go, java, multi-language): [language-steering.md](../grains/language-steering.md) + style-guides/{lang}.md + knowledge-base/{lang}/
- **Quality** (quality, testing, coverage, lint, warnings): [quality-steering.md](../grains/quality-steering.md) + checklists/ + best-practices/testing/
- **Security** (security, auth, permissions, vulnerability): [security-steering.md](../grains/security-steering.md) + best-practices/security/ + checklists/security-*
- **Operations** (deploy, CI/CD, ops, build, release): [operations-steering.md](../grains/operations-steering.md) + operations/ + checklists/deployment-*

## See Also

**Core Steering**: [product.md](./product.md) | [tech.md](./tech.md)

**Detailed Steering** (conditional):
[workspace-governance-steering](../grains/workspace-governance-steering.md) |
[development-process-steering](../grains/development-process-steering.md) |
[architecture-steering](../grains/architecture-steering.md) |
[language-steering](../grains/language-steering.md) |
[quality-steering](../grains/quality-steering.md) |
[security-steering](../grains/security-steering.md) |
[operations-steering](../grains/operations-steering.md)