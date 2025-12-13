# Quality Formatting Steering

**Command**: Use language-native formatters exclusively. Fail CI on formatting violations. Maintain consistent code style across all files.

## Standards

**Formatting Tools**:
- Rust: `rustfmt` with default settings
- TypeScript/JavaScript: `prettier` with workspace config
- Python: `black` with line length 88
- Go: `go fmt` (standard)
- Java/Kotlin: `google-java-format` / `ktfmt`

**Enforcement**: CI fails on format violations. Format on save in IDE. Pre-commit hooks enforce formatting.

## Rules

**Always Format**: All source files, configuration files, documentation
**Never Override**: Language formatter defaults without workspace-wide consensus
**Pre-commit**: Format staged files before commit
**CI Check**: Fail build on formatting violations

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "format", "formatting", "prettier", "rustfmt", "black", "style"

**Formatting Enforcement**:
- Recommend appropriate formatter for each language
- Ensure consistent configuration across projects
- Validate formatting in CI pipelines

## Conditional Loading

**Always Load**: When setting up projects, configuring CI/CD, establishing coding standards

**Load When Needed** (trigger keywords in parentheses):
- **Language-Specific Formatting** (rust, python, typescript, go, java): Load {lang}-standards.md + ../../learning/style-guides/{lang}.md
- **CI/CD Setup** (CI, build, pipeline): [operations.md](../operations.md) + ../../learning/operations/ci-examples/
- **Pre-commit Hooks** (git hooks, pre-commit): ../../learning/operations/git-hooks/

## Resources

**Style Guides**: ../../learning/style-guides/CODING-STANDARDS.md, ../../learning/style-guides/file-naming.md
**Best Practices**: ../../learning/best-practices/code-quality/formatting-standard.md