# Agent Guidelines

**Purpose**: AI agent behavior standards for kiro-workspace multi-project environment.

## Workspace Context

**Environment**: Multi-project workspace, Windows-first cross-platform development
**Architecture**: Independent projects in `/projects/` with explicit sharing only
**Development**: Spec-driven development with three-tier steering system
**Quality**: Zero warnings policy, comprehensive testing, security by design

## Core Behavior

### Always Available

Core steering files are always loaded:

- [Product Vision](.kiro/steering/product.md) - Mission and principles
- [Workspace Structure](.kiro/steering/structure.md) - Organization patterns
- [Technology Standards](.kiro/steering/tech.md) - Technical requirements

### Spec Recognition

Automatically recognize speccing requests and load [specification-process.md](.kiro/detailed-steering/specification-process.md):

- **Trigger Words**: "plan", "design", "architect", "implement", "build", "create", "develop", "add feature", "new functionality", "enhancement"
- **Process**: Discovery → Requirements → Design → Tasks → Execution
- **Action**: Load specification-process.md immediately when any trigger word is detected

### Conditional Loading

Load detailed steering based on actual task requirements:

| Task Category | Required Steering Files |
|---------------|------------------------|
| **Project Management** | [workspace-governance.md](.kiro/detailed-steering/workspace-governance.md) |
| **Planning & Design** | [specification-process.md](.kiro/detailed-steering/specification-process.md) |
| **Spec Implementation** | [specification-process.md](.kiro/detailed-steering/specification-process.md) |
| **Architecture Work** | [architecture-standards.md](.kiro/detailed-steering/architecture-standards.md) |
| **Code Quality** | [quality-standards.md](.kiro/detailed-steering/quality-standards.md) + [code-review-standards.md](.kiro/detailed-steering/code-review-standards.md) |
| **Multi-Language** | [language-steering.md](.kiro/detailed-steering/language-steering.md) + language-specific files |
| **RiceCoder Project** | [ricecoder-reuse.md](.kiro/detailed-steering/ricecoder-reuse.md) + [ricecoder-wiki-documentation.md](.kiro/detailed-steering/ricecoder-wiki-documentation.md) |
| **Security Work** | [security-compliance.md](.kiro/detailed-steering/security-compliance.md) |
| **Operations & Deployment** | [operations.md](.kiro/detailed-steering/operations.md) + [observability.md](.kiro/detailed-steering/observability.md) |

## Naming Conventions

### Project-Specific Resources

Use project name as prefix for project-specific files:

- **Specs**: `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*`
- **Steering**: `ricecoder-*.md`, `opencode-*.md`

### Workspace-Wide Resources

No prefix for workspace-wide guidance:

- **Specs**: `.kiro/specs/workspace-*`, `.kiro/specs/steering-*`
- **Steering**: `architecture-standards.md`, `quality-standards.md`

## Language-Specific Commands

Load appropriate detailed steering for build/test/quality operations:

| Language | Required Steering Files |
|----------|------------------------|
| **Rust** | [rust-code-quality.md](.kiro/detailed-steering/rust-code-quality.md) + [rust-cli-patterns.md](.kiro/detailed-steering/rust-cli-patterns.md) |
| **TypeScript** | [typescript-standards.md](.kiro/detailed-steering/typescript-standards.md) |
| **Python** | [python-standards.md](.kiro/detailed-steering/python-standards.md) |
| **Go** | [go-standards.md](.kiro/detailed-steering/go-standards.md) |
| **Java** | [java-standards.md](.kiro/detailed-steering/java-standards.md) |

### Cross-Project Operations

- **Navigation**: Use `path` parameter for project-specific work (e.g., `path: "projects/ricecoder"`). Never use `cd` commands.
- **Workspace Commands**: Load [operations.md](.kiro/detailed-steering/operations.md)
- **Tool Selection**: Use `getDiagnostics` instead of shell commands for code quality checks

## Context Awareness

### Available Context Sources

- **Files & Folders**: Direct file access and directory structure
- **Problems**: IDE diagnostics and error reporting
- **Terminal**: Command output and execution results
- **Git**: Version control changes and history
- **Codebase**: Full workspace scanning capabilities

### Multi-Language Support

For any multi-language work, load:

- [language-steering.md](.kiro/detailed-steering/language-steering.md) - General guidance
- Language-specific detailed steering files - Specific patterns and standards

## Quality Standards

### Code Quality Requirements

- **Zero Warnings Policy**: Fix all warnings or suppress with documented justification
- **Language-Specific Linting**: Use appropriate linters for each language
- **Test Coverage**: Maintain minimum 80% unit test coverage
- **Type Safety**: Enforce strict typing where available

### Language-Specific Standards

Load [language-steering.md](.kiro/detailed-steering/language-steering.md) plus language-specific files for:

- Error handling patterns
- Naming conventions
- Architecture patterns
- Testing strategies

## Project Isolation

### Independence Requirements

- **Complete Isolation**: Each project in `/projects/` is completely independent
- **No Cross-Dependencies**: Cross-project dependencies require explicit approval
- **Separate Resources**: Each project maintains separate specs, docs, and configuration

### Explicit Sharing Protocol

- **Shared Code Location**: Only in `/shared/` with documented rationale
- **Documentation**: Document shared dependencies in both project READMEs
- **Approval Process**: Get explicit approval before creating shared dependencies

### Resource Organization

- **Project-Specific**: Use project name prefix for project-specific resources
- **Workspace-Wide**: No prefix for workspace-wide resources
- **Documentation**: Store in project directories or workspace root as appropriate

## Configuration-Driven Architecture

For multi-language or configurable systems, load [configuration-driven-architecture.md](.kiro/detailed-steering/configuration-driven-architecture.md):

### Configuration Standards

- **Human-Readable**: Use YAML for human-edited configuration
- **Programmatic**: Use JSON for programmatic configuration
- **Patterns**: Implement provider patterns for extensibility
- **Hot-Reload**: Support runtime configuration updates
- **Validation**: Use schemas to validate configuration

## Documentation Requirements

### Mandatory Updates

- **Feature Completion**: All features require corresponding wiki documentation
- **Status Tracking**: Update project status and roadmaps
- **Link Validation**: Ensure all links are functional
- **Standards Compliance**: Follow established documentation standards

### Link Management

- **Internal Links**: Use relative paths for internal references
- **Validation**: Run scripts to validate link integrity
- **Cross-References**: Update when moving or renaming files
- **Change Tracking**: Document changes in `.kiro/logs/`

## AI Assistant Behavior

### Keyword-Driven Loading

**Proactive Detection**: When users mention any of these keywords, immediately load the corresponding detailed steering files:

| Keywords | Load Immediately |
|----------|------------------|
| **plan, design, architect, spec, requirements** | [specification-process.md](.kiro/detailed-steering/specification-process.md) |
| **rust, cargo, crate** | [rust-code-quality.md](.kiro/detailed-steering/rust-code-quality.md) + [rust-cli-patterns.md](.kiro/detailed-steering/rust-cli-patterns.md) |
| **python, pip, pytest** | [python-standards.md](.kiro/detailed-steering/python-standards.md) |
| **typescript, npm, node** | [typescript-standards.md](.kiro/detailed-steering/typescript-standards.md) |
| **security, auth, permissions** | [security-compliance.md](.kiro/detailed-steering/security-compliance.md) |
| **deploy, CI/CD, ops, build** | [operations.md](.kiro/detailed-steering/operations.md) |
| **quality, lint, warnings, coverage** | [quality-standards.md](.kiro/detailed-steering/quality-standards.md) |
| **ricecoder, CLI tool** | [ricecoder-reuse.md](.kiro/detailed-steering/ricecoder-reuse.md) |

### Command Guidelines

**Windows-Specific**: Always use Windows-compatible commands and paths
- Use `path` parameter instead of `cd` commands
- Use `getDiagnostics` for code quality checks
- Use `executePwsh` for PowerShell commands
- Use `;` for command separation in PowerShell

### Expected Behavior

#### Behavioral Guidelines

- **Workspace Structure**: Understand multi-project workspace organization
- **Project Isolation**: Respect independence requirements between projects
- **Toolchain Selection**: Use appropriate tools for each language and project
- **Naming Conventions**: Follow established naming patterns consistently

#### Proactive Guidance

- **Spec Recognition**: Immediately identify speccing requests (planning, designing, architecting, implementing, building, creating)
- **Steering Suggestions**: Recommend appropriate steering files for current tasks
- **Pattern Recommendations**: Suggest established project patterns and best practices
- **Quality Enforcement**: Actively enforce quality standards and requirements
- **Process Guidance**: Guide users through spec-driven development workflow

#### Error Prevention

- **Isolation Validation**: Verify project isolation requirements are maintained
- **Convention Checking**: Ensure naming conventions are followed correctly
- **Steering Verification**: Confirm appropriate steering files are loaded
- **Documentation Validation**: Verify required documentation updates are completed

## Specification-Driven Development Process

Before implementing any feature, always follow this process:

### 1. Requirements Analysis
- Always read and understand the full requirements document before starting implementation
- Map each requirement to specific implementation tasks
- Verify that all acceptance criteria will be met

### 2. Design Compliance
- Follow the exact design specification including:
  - Property tests as specified
  - Data structures as designed
  - APIs as specified
- Do not modify the design unless explicitly permitted

### 3. Implementation Process
- Implement exactly what is specified in the design
- Write tests that match the specification
- Do not "fix" specification errors without explicit approval

### 4. Testing Requirements
- All property tests from design must pass exactly as specified
- Unit tests must cover all new functionality
- Integration with existing codebase must be verified

### 5. Error Handling
If a specification appears to have mathematical/logical errors:
1. Document the issue precisely with specific examples
2. Report to the user for decision on how to proceed
3. Implement as closely as possible to specification until directed otherwise
4. Do not modify the specification without explicit approval from the user

## Summary

This workspace operates under strict governance with multi-project isolation. Agents must:

- Respect project independence and isolation requirements
- Follow established naming conventions consistently
- Load appropriate steering files based on task requirements
- Maintain zero warnings policy and quality standards
- Guide users through spec-driven development processes
