---
inclusion: always
---

# Product Vision

**Mission**: Consistent, high-quality multi-project development with standardized patterns, governance, and tooling.

## Core Principles

**Project Isolation**: Independent projects with explicit sharing only. Each project in `/projects/` operates independently with separate dependencies, configuration, and documentation.

**Spec-Driven Development**: Follow Discovery → Requirements → Design → Tasks → Execution workflow. Always use [specification-process](./../detailed-steering/specification-process.md) for feature development.

**Configuration-Driven Architecture**: Extend functionality through configuration files (YAML/JSON), not code modifications. Support hot-reload and schema validation.

**Quality First**: Maintain zero warnings policy, achieve 80% test coverage minimum, implement security by design principles.

**Language Idioms**: Prioritize language-specific conventions over workspace preferences. Use appropriate toolchains and patterns for each language.

## AI Assistant Guidelines

**Automatic Spec Recognition**: Detect planning requests using trigger words: "plan", "design", "architect", "implement", "build", "create", "develop", "add feature", "new functionality". Load [specification-process.md](./../detailed-steering/specification-process.md) immediately.

**Intent Parsing**: For each request, extract intent from action verbs and context from project/spec mentions. If context is provided but intent unclear, load spec and ask for next steps.

**Context-Aware Loading**: Load detailed steering files based on actual task requirements, not preemptively. Use the conditional loading tables in each steering file.

**Project Navigation**: Use `path` parameter for project-specific work (e.g., `path: "projects/ricecoder"`). Never use `cd` commands. Respect project boundaries and isolation requirements.

**Quality Enforcement**: Actively enforce zero warnings policy, test coverage requirements, and security standards during development. Use `getDiagnostics` tool instead of shell commands for code quality checks.

**Proactive Guidance**: When users mention keywords matching any detailed steering file's domain, immediately suggest loading that file. Don't wait for explicit requests.

## Philosophy

**Standards-First**: Maintain consistent patterns across all projects and team members through enforced conventions.

**Explicit Over Implicit**: Document all assumptions, dependencies, and architectural decisions. Make invisible requirements visible.

**Traceability**: Ensure every implementation traces back to documented requirements and specifications.

**Documentation as Code**: Version-control all guidance, maintain accuracy through automated validation.

## Target Users

**Development Teams**: Multi-project consistency and standardized workflows
**Technical Leaders**: Architecture governance and quality enforcement
**Individual Developers**: Consistent tooling and patterns across projects
**Open Source Maintainers**: Clear contribution guidelines and quality standards

## Active Projects

**[RiceCoder](./../projects/ricecoder/)**: AI development assistant (Rust CLI) - Primary automation tool
**[RiceCoder Wiki](./../projects/ricecoder.wiki/)**: Documentation and project status tracking

## Conditional Loading Strategy

**Always Load**: This file provides workspace vision and AI assistant behavior guidelines.

**Load When Needed** (trigger keywords in parentheses):

- **New Projects** (new project, create project, scaffold): [workspace-governance-steering.md](./../detailed-steering/workspace-governance-steering.md)
- **Planning/Design** (plan, design, architect, spec, requirements): [development-process-steering.md](./../detailed-steering/development-process-steering.md)
- **Code Quality Issues** (warnings, errors, lint, test coverage, quality): [quality-steering.md](./../detailed-steering/quality-steering.md)
- **Security Work** (security, vulnerability, auth, permissions): [security-steering.md](./../detailed-steering/security-steering.md)
- **Operations** (deploy, CI/CD, ops, build, release): [operations-steering.md](./../detailed-steering/operations-steering.md)
- **Architecture** (architecture, system design, patterns): [architecture-steering.md](./../detailed-steering/architecture-steering.md)
- **RiceCoder Development** (ricecoder, CLI tool): [ricecoder-steering.md](./../detailed-steering/ricecoder-steering.md)
- **Language-Specific Work** (rust, python, typescript, go, java): [language-steering.md](./../detailed-steering/language-steering.md) + {language}-standards.md

## Cross-References

**Core Steering**: [structure.md](./structure.md) | [tech.md](./tech.md)

**Detailed Steering** (conditional): [workspace-governance-steering](./../detailed-steering/workspace-governance-steering.md) | [development-process-steering](./../detailed-steering/development-process-steering.md) | [architecture-steering](./../detailed-steering/architecture-steering.md) | [quality-steering](./../detailed-steering/quality-steering.md) | [security-steering](./../detailed-steering/security-steering.md) | [operations-steering](./../detailed-steering/operations-steering.md)