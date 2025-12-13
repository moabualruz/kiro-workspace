# Workspace Structure

## Organization

**Core Principle**: Project isolation with explicit sharing. Each project is independent; shared resources require justification.

```text
kiro-workspace/
├── projects/                    # Independent implementations
│   ├── ricecoder/              # AI development assistant
│   ├── ricecoder.wiki/         # Documentation wiki
│   ├── opencode/               # Code analysis tools
│   ├── *-demo/                 # Architecture demonstrations
│   └── workspace-consolidation/ # Management utilities
├── .kiro/                      # Governance & configuration
│   ├── steering/               # Core rules (3 files, always loaded)
│   ├── detailed-steering/      # Comprehensive guidance (conditional)
│   ├── specs/                  # Feature specifications
│   ├── config/hooks/logs/scripts/ # Configuration & automation
├── shared/                     # Explicit shared resources only
├── best-practices/             # Implementation guides by domain
├── knowledge-base/             # Technical reference by language/topic
├── style-guides/               # Language coding standards
├── boilerplates/               # Project scaffolding by language/framework
├── templates/                  # Code generation templates
├── checklists/                 # Quality assurance checklists
├── operations/                 # Deployment & maintenance procedures
├── automation/                 # Workspace automation project (Rust)
├── scripts/tests/              # Utilities & integration tests
└── [Root Docs]                 # Governance, standards, guides
```

## Steering Architecture

**Three-tier conditional loading system**:

```text
.kiro/steering/                 # Always loaded (minimal)
├── product.md                  # Vision & philosophy
├── structure.md               # This file
└── tech.md                    # Technology standards

.kiro/detailed-steering/       # Load based on task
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
**Spec-Driven Development**: Discovery → Requirements → Design → Tasks → Execution (always load [specification-process](../detailed-steering/specification-process.md))
**Configuration-Driven**: Extensible via YAML/JSON, not code changes
**Modular Architecture**: Interface/Analysis/Transformation components

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix
- Specs: `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*`
- Detailed-Steering: `ricecoder-*.md`, `opencode-*.md`

**Generic Resources**: No prefix for workspace-wide guidance
- Specs: `.kiro/specs/workspace-*`, `.kiro/specs/steering-*`
- Detailed-Steering: `architecture-standards.md`, `quality-standards.md`

## Resource Categories

**best-practices/**: Implementation guides (architecture, security, testing, etc.)
**knowledge-base/**: Technical docs (rust/, typescript/, architecture/, patterns/)
**boilerplates/**: Project templates (rust-*, typescript-*, python-*, go-*, java-*, etc.)
**style-guides/**: Language coding standards (rust.md, typescript.md, etc.)
**operations/**: Deployment procedures (kubernetes/, ansible/, ci-examples/)
**checklists/**: QA checklists (security-review.md, deployment-preparation.md)

## Conditional Loading

**Always Load**: This file (workspace organization)

**Load When Needed** (trigger keywords in parentheses):
- **New Projects** (new project, scaffold, create project): [workspace-governance-steering.md](../detailed-steering/workspace-governance-steering.md) + templates/ + boilerplates/
- **Architecture** (architecture, design patterns, system design): [architecture-steering.md](../detailed-steering/architecture-steering.md) + best-practices/architecture/
- **Language Work** (rust, python, typescript, go, java, multi-language): [language-steering.md](../detailed-steering/language-steering.md) + style-guides/{lang}.md + knowledge-base/{lang}/
- **Quality** (quality, testing, coverage, lint, warnings): [quality-steering.md](../detailed-steering/quality-steering.md) + checklists/ + best-practices/testing/
- **Security** (security, auth, permissions, vulnerability): [security-steering.md](../detailed-steering/security-steering.md) + best-practices/security/ + checklists/security-*
- **Operations** (deploy, CI/CD, ops, build, release): [operations-steering.md](../detailed-steering/operations-steering.md) + operations/ + checklists/deployment-*

## See Also

**Core Steering**: [product.md](./product.md) | [tech.md](./tech.md)

**Detailed Steering** (conditional):
[workspace-governance-steering](../detailed-steering/workspace-governance-steering.md) |
[development-process-steering](../detailed-steering/development-process-steering.md) |
[architecture-steering](../detailed-steering/architecture-steering.md) |
[language-steering](../detailed-steering/language-steering.md) |
[quality-steering](../detailed-steering/quality-steering.md) |
[security-steering](../detailed-steering/security-steering.md) |
[operations-steering](../detailed-steering/operations-steering.md)