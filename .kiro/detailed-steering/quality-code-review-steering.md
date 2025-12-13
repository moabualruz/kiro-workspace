# Quality Code Review Steering

**Command**: Classify findings by severity. Provide actionable suggestions. Enforce standards consistently. Block merges on critical issues.

## Severity Levels

| Level | Blocks Merge | Examples |
|-------|--------------|----------|
| **Critical** | ✅ Yes | Security vulnerabilities, memory safety violations, compilation errors, broken tests, governance violations |
| **Warning** | ❌ No | Code quality issues, performance concerns, testing gaps, architecture deviations, style inconsistencies |
| **Info** | ❌ No | Refactoring suggestions, educational notes, consistency observations |

## Review Process

**Every Finding**: Include specific suggestions, reference standards, consider context
**Severity Triage**: Critical blocks merge, Warning suggests improvement, Info provides FYI
**Standards Enforcement**: Workspace patterns, language idioms, quality requirements
**Pragmatic Trade-offs**: Consider project context, timeline constraints, technical debt

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "code review", "review", "PR", "pull request", "merge", "findings", "critical", "warning"

**Review Enforcement**:
- Classify findings by severity levels
- Provide specific, actionable suggestions
- Enforce workspace standards consistently
- Consider project context and trade-offs

## Conditional Loading

**Always Load**: When conducting code reviews, setting up review processes, training team members

**Load When Needed** (trigger keywords in parentheses):
- **Security Reviews** (security, vulnerability): [security-steering.md](../security-steering.md)
- **Architecture Reviews** (architecture, design): [architecture-steering.md](../architecture-steering.md)
- **Quality Reviews** (quality, lint, warnings): [quality-steering.md](./quality-steering.md)
- **Language-Specific Reviews** (rust, python, typescript): [language-steering.md](../language-steering.md)

## Resources

**Checklists**: ../../learning/checklists/code-review.md, ../../learning/checklists/security-review.md
**Best Practices**: ../../learning/best-practices/code-quality/code-review-standard.md
**Guides**: ../../learning/best-practices/code-quality/code-review-guide.md