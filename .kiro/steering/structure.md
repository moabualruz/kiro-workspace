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
├── workspace-governance.md     # Project isolation & specs
├── architecture-standards.md   # System design patterns
├── quality-standards.md        # Code quality & testing
├── language-steering.md        # Multi-language guidance
├── security-compliance.md      # Security practices
├── operations.md              # Deployment & maintenance
├── observability.md           # Logging, metrics, tracing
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
- **New Projects** (new project, scaffold, create project): [workspace-governance.md](../detailed-steering/workspace-governance.md) + templates/ + boilerplates/
- **Architecture** (architecture, design patterns, system design): [architecture-standards.md](../detailed-steering/architecture-standards.md) + best-practices/architecture/
- **Language Work** (rust, python, typescript, go, java, multi-language): [language-steering.md](../detailed-steering/language-steering.md) + style-guides/{lang}.md + knowledge-base/{lang}/
- **Quality** (quality, testing, coverage, lint, warnings): [quality-standards.md](../detailed-steering/quality-standards.md) + checklists/ + best-practices/testing/
- **Security** (security, auth, permissions, vulnerability): [security-compliance.md](../detailed-steering/security-compliance.md) + best-practices/security/ + checklists/security-*
- **Operations** (deploy, CI/CD, ops, build, release): [operations.md](../detailed-steering/operations.md) + operations/ + checklists/deployment-*

## See Also

**Core Steering**: [product.md](./product.md) | [tech.md](./tech.md)

**Detailed Steering** (conditional):
[workspace-governance](../detailed-steering/workspace-governance.md) |
[architecture-standards](../detailed-steering/architecture-standards.md) |
[language-steering](../detailed-steering/language-steering.md) |
[quality-standards](../detailed-steering/quality-standards.md) |
[security-compliance](../detailed-steering/security-compliance.md) |
[operations](../detailed-steering/operations.md)