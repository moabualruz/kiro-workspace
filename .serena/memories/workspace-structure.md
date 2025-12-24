# Workspace Structure

## Root Level
```
F:\work\kiro-workspace\
├── .kiro/                 # Kiro AI configuration
├── .agent-routing.json    # Current agent state
├── projects/              # All project code
├── learning/              # Knowledge base
├── AGENTS.md              # Agent behavior rules
├── STANDARDS.md           # Quality standards
└── README.md              # Workspace overview
```

## .kiro/ Directory
```
.kiro/
├── steering/              # Core AI guidance
│   ├── product.md         # Vision and principles
│   ├── structure.md       # Organization rules
│   └── tech.md            # Technology standards
├── detailed-steering/     # Domain-specific rules (68 files)
│   ├── agent-*.md         # Agent behavior
│   ├── development-*.md   # Development process
│   ├── quality-*.md       # Quality standards
│   ├── rust-*.md          # Rust-specific rules
│   └── workspace-*.md     # Workspace governance
├── specs/                 # Feature specifications
│   ├── ricecoder-ricegrep-performance-architecture/
│   └── ricecoder-release-alpha/
├── hooks/                 # Automation hooks
├── contracts/             # API contracts
└── config/                # Configuration files
```

## projects/ Directory
```
projects/
├── ricecoder/             # Main AI coding assistant (Rust)
│   ├── crates/            # 54 Rust crates
│   │   ├── ricegrep/      # AI-enhanced search
│   │   ├── ricecoder-cli/ # Main CLI
│   │   └── ...
│   ├── Cargo.toml         # Workspace manifest
│   └── config/            # Runtime configuration
├── ricecoder.wiki/        # Documentation
├── serena/                # Code analysis tool
├── opencode/              # OpenCode project
└── ...
```

## learning/ Directory
```
learning/
├── knowledge-base/        # Deep domain knowledge
│   ├── agent-tools/
│   └── specification-driven-development/
├── best-practices/        # Proven techniques
│   ├── api-design/
│   └── testing/
├── style-guides/          # Code/doc standards
├── checklists/            # Verification templates
│   └── compliance/
├── templates/             # Doc/code scaffolding
│   ├── documentation/
│   └── steering/
└── operations/            # Operational procedures
```

## RiceCoder Crates (projects/ricecoder/crates/)
Key crates:
- **ricegrep**: AI-enhanced code search
- **ricecoder-cli**: Main CLI entry point
- **ricecoder-tui**: Terminal UI
- **ricecoder-providers**: AI provider integrations
- **ricecoder-mcp**: MCP protocol
- **ricecoder-agents**: Multi-agent framework
- **ricecoder-lsp**: Language server integration
- **ricecoder-domain**: Core domain models
