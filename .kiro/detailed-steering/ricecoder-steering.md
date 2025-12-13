# RiceCoder Steering

**Command**: Maintain RiceCoder quality standards. Follow reuse patterns. Update documentation. Ensure CLI reliability.

## Core Principles

RiceCoder as primary automation tool. Consistent CLI patterns. Comprehensive documentation. Quality-first development.

## RiceCoder Categories

| Category | Focus | Specialized Guidance |
|----------|-------|---------------------|
| **Reuse Patterns** | Code reuse and patterns | [Reuse Patterns](./ricecoder-reuse-steering.md) |
| **Documentation** | Wiki and documentation maintenance | [Documentation Standards](./ricecoder-documentation-steering.md) |
| **CLI Development** | Command-line interface patterns | [CLI Development](./ricecoder-cli-steering.md) |
| **Integration** | Tool integration and APIs | [Integration Patterns](./ricecoder-integration-steering.md) |
| **Quality Assurance** | Testing and validation | [Quality Assurance](./ricecoder-quality-steering.md) |

## Standards

**CLI Patterns**: Consistent argument parsing, error handling, help text
**Documentation**: Wiki updates with feature completion, accurate links
**Reuse**: Leverage existing patterns, document new ones
**Quality**: Zero warnings, comprehensive testing, security compliance

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "ricecoder", "CLI tool", "automation", "assistant"

**RiceCoder Enforcement**:
- Follow established CLI patterns
- Update documentation for all changes
- Maintain code reuse standards
- Ensure quality and security

## Conditional Loading

**Always Load**: When working on RiceCoder, developing CLI tools, maintaining automation

**Load When Needed** (trigger keywords in parentheses):
- **Code Reuse** (reuse, patterns, shared): [ricecoder-reuse-steering.md](./ricecoder-reuse-steering.md)
- **Documentation** (docs, wiki, update): [ricecoder-documentation-steering.md](./ricecoder-documentation-steering.md)
- **CLI Development** (cli, command, interface): [ricecoder-cli-steering.md](./ricecoder-cli-steering.md)
- **Integration** (api, integration, tools): [ricecoder-integration-steering.md](./ricecoder-integration-steering.md)
- **Quality** (test, validate, quality): [ricecoder-quality-steering.md](./ricecoder-quality-steering.md)

## Resources

**RiceCoder Wiki**: ../../projects/ricecoder.wiki/
**CLI Patterns**: ../../learning/best-practices/cli-development/
**Reuse Examples**: ../../learning/boilerplates/rust-cli/