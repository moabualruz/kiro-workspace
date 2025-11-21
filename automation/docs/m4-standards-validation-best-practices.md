# M4-1: Standards Validation — Best Practices and Guidelines

## Overview

This document provides best practices for implementing, configuring, and using Standards Validation effectively in your workspace. These guidelines help you establish consistent coding standards, improve code quality, and maintain team alignment.

## Table of Contents

1. [Configuration Best Practices](#configuration-best-practices)
2. [Rule Design Best Practices](#rule-design-best-practices)
3. [Severity Level Guidelines](#severity-level-guidelines)
4. [Correction Suggestion Best Practices](#correction-suggestion-best-practices)
5. [Performance Optimization](#performance-optimization)
6. [Integration Patterns](#integration-patterns)
7. [Team Collaboration](#team-collaboration)
8. [Monitoring and Metrics](#monitoring-and-metrics)
9. [Continuous Improvement](#continuous-improvement)
10. [Common Pitfalls](#common-pitfalls)

---

## Configuration Best Practices

### 1. Start Simple and Expand Gradually

**Principle**: Begin with a minimal set of standards and gradually add more as your team adopts them.

**Why**: Overwhelming teams with too many rules at once leads to resistance and reduced compliance.

**How**:

```yaml
# Phase 1: Start with basic naming conventions
standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        enabled: true

# Phase 2: Add formatting standards
      - id: "ts-line-length"
        name: "Line Length"
        category: "style"
        severity: "warning"
        enabled: true

# Phase 3: Add documentation requirements
      - id: "ts-jsdoc-required"
        name: "JSDoc Required"
        category: "documentation"
        severity: "warning"
        enabled: true

# Phase 4: Add complexity limits
      - id: "ts-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        category: "complexity"
        severity: "warning"
        enabled: true
```

### 2. Use Meaningful Rule IDs

**Principle**: Use descriptive, hierarchical rule IDs that clearly indicate the rule's purpose.

**Why**: Clear IDs make it easier to reference, document, and manage rules.

**Good Examples**:

```yaml
- id: "ts-naming-convention"      # Language-Category-Purpose
- id: "ts-line-length"
- id: "ts-no-any"
- id: "rust-doc-comments"
- id: "py-type-hints"
```

**Avoid**:

```yaml
- id: "rule1"                      # Too generic
- id: "ts_naming_convention"       # Use hyphens, not underscores
- id: "typescript-naming"          # Redundant language prefix
```

### 3. Document All Rules

**Principle**: Always include clear descriptions and rationale for each rule.

**Why**: Documentation helps team members understand why rules exist and when to apply them.

**Example**:

```yaml
- id: "ts-naming-convention"
  name: "Naming Convention"
  description: "Variables and functions must use camelCase to maintain consistency"
  category: "style"
  severity: "warning"
  enabled: true
  parameters:
    pattern: "camelCase"
    exclude: ["_", "CONSTANT"]
  rationale: |
    Consistent naming conventions improve code readability and reduce cognitive
    load when reading code. camelCase is the standard for JavaScript/TypeScript.
  references:
    - "Google TypeScript Style Guide"
    - "Airbnb JavaScript Style Guide"
```

### 4. Organize Rules by Category

**Principle**: Group related rules into logical categories.

**Why**: Categories make it easier to understand rule organization and manage related rules.

**Standard Categories**:

```yaml
categories:
  - style          # Formatting and style (indentation, spacing, naming)
  - complexity     # Code complexity (cyclomatic complexity, nesting depth)
  - security       # Security issues (eval, unsafe operations)
  - documentation  # Documentation requirements (comments, docstrings)
  - type-safety    # Type safety (any types, null checks)
  - performance    # Performance issues (inefficient patterns)
  - safety         # Safety issues (unwrap, panic)
```

### 5. Version Your Configuration

**Principle**: Track configuration changes with semantic versioning.

**Why**: Versioning helps track when rules changed and enables rollback if needed.

**Example**:

```yaml
version: "1.0"  # Major.Minor format
# 1.0 - Initial configuration
# 1.1 - Added ts-jsdoc-required rule
# 2.0 - Changed ts-naming-convention severity from warning to error
```

### 6. Use Comments Effectively

**Principle**: Add comments to explain configuration decisions.

**Why**: Comments help future maintainers understand why specific choices were made.

**Example**:

```yaml
standards:
  typescript:
    enabled: true
    rules:
      # Security rules - these block generation
      - id: "ts-no-eval"
        severity: "error"
        enabled: true

      # Naming conventions - enforce consistency
      - id: "ts-naming-convention"
        severity: "warning"
        enabled: true
        parameters:
          pattern: "camelCase"  # JavaScript standard

      # Type safety - prevent common errors
      - id: "ts-no-any"
        severity: "error"
        enabled: true
```

### 7. Separate Configuration by Environment

**Principle**: Use different configurations for different environments or project types.

**Why**: Different projects may have different standards (e.g., strict for libraries, lenient for prototypes).

**Example**:

```
.kiro/
├── standards.yaml              # Default configuration
├── standards-strict.yaml       # For security-critical code
├── standards-lenient.yaml      # For generated code
└── standards-by-language/
    ├── typescript.yaml
    ├── rust.yaml
    └── python.yaml
```

---

## Rule Design Best Practices

### 1. Make Rules Specific and Measurable

**Principle**: Rules should be specific enough to be objectively verifiable.

**Why**: Vague rules lead to inconsistent enforcement and team disagreement.

**Good**:

```yaml
- id: "ts-line-length"
  description: "Lines should not exceed 100 characters"
  parameters:
    max_length: 100
```

**Avoid**:

```yaml
- id: "ts-line-length"
  description: "Lines should be reasonably short"  # Too vague
```

### 2. Provide Clear Violation Messages

**Principle**: Error messages should clearly explain what's wrong and how to fix it.

**Why**: Clear messages reduce time spent debugging and improve developer experience.

**Good**:

```
Line 42, Column 8: ts-naming-convention (warning)
  Variable name should use camelCase
  Found: 'UserName'
  Expected: 'userName'
  Suggestion: Rename to 'userName'
```

**Avoid**:

```
Line 42: naming error
```

### 3. Include Correction Suggestions

**Principle**: Provide automated fixes for deterministic violations.

**Why**: Automated fixes reduce manual work and improve compliance.

**Example**:

```yaml
- id: "ts-naming-convention"
  name: "Naming Convention"
  category: "style"
  severity: "warning"
  enabled: true
  parameters:
    pattern: "camelCase"
  # Correction suggestion is deterministic
  suggestion:
    type: "automatic"
    description: "Rename to camelCase"
    example: "const userName = 'John';"
```

### 4. Consider Language-Specific Conventions

**Principle**: Tailor rules to language conventions and idioms.

**Why**: Language-specific rules are more natural and easier to follow.

**Examples**:

```yaml
# TypeScript: camelCase for variables
- id: "ts-naming-convention"
  parameters:
    pattern: "camelCase"

# Rust: snake_case for functions
- id: "rust-naming-convention"
  parameters:
    function_pattern: "snake_case"

# Python: snake_case for functions
- id: "py-naming-convention"
  parameters:
    function_pattern: "snake_case"

# Go: PascalCase for exported items
- id: "go-naming-convention"
  parameters:
    exported_pattern: "PascalCase"
```

### 5. Test Rules with Sample Code

**Principle**: Validate rules with representative code samples before deployment.

**Why**: Testing prevents false positives and ensures rules work as intended.

**Process**:

1. Create sample code files with violations
2. Run validation against samples
3. Verify violations are detected correctly
4. Verify correction suggestions work
5. Deploy to production

### 6. Avoid Conflicting Rules

**Principle**: Ensure rules don't contradict each other.

**Why**: Conflicting rules create impossible situations and frustrate developers.

**Example of Conflict**:

```yaml
# ✗ Conflicting rules
- id: "ts-line-length"
  parameters:
    max_length: 80

- id: "ts-jsdoc-required"
  parameters:
    require_for: ["export"]
    # JSDoc comments often exceed 80 characters
```

**Solution**: Adjust parameters to be compatible:

```yaml
# ✓ Compatible rules
- id: "ts-line-length"
  parameters:
    max_length: 100
    ignore_comments: true  # Allow longer comment lines

- id: "ts-jsdoc-required"
  parameters:
    require_for: ["export"]
```

---

## Severity Level Guidelines

### 1. Use Error for Critical Issues

**Principle**: Use "error" severity for issues that must be fixed before generation.

**When to Use**:

- Security vulnerabilities
- Compilation errors
- Type errors
- Critical violations

**Examples**:

```yaml
- id: "ts-no-eval"
  severity: "error"  # Security issue

- id: "ts-no-any"
  severity: "error"  # Type safety issue

- id: "compilation-error"
  severity: "error"  # Blocks generation
```

### 2. Use Warning for Important Issues

**Principle**: Use "warning" severity for issues that should be addressed but don't block generation.

**When to Use**:

- Code quality issues
- Style violations
- Documentation requirements
- Performance concerns

**Examples**:

```yaml
- id: "ts-naming-convention"
  severity: "warning"  # Style issue

- id: "ts-jsdoc-required"
  severity: "warning"  # Documentation

- id: "ts-max-complexity"
  severity: "warning"  # Code quality
```

### 3. Use Info for Suggestions

**Principle**: Use "info" severity for suggestions and informational messages.

**When to Use**:

- Suggestions for improvement
- Informational messages
- Optional enhancements
- Best practice recommendations

**Examples**:

```yaml
- id: "ts-type-hints"
  severity: "info"  # Suggestion

- id: "ts-line-length"
  severity: "info"  # Informational
```

### 4. Be Consistent with Severity Levels

**Principle**: Use severity levels consistently across similar rules.

**Why**: Inconsistent severity levels confuse developers about rule importance.

**Good**:

```yaml
# All security rules are errors
- id: "ts-no-eval"
  severity: "error"

- id: "ts-no-any"
  severity: "error"

# All style rules are warnings
- id: "ts-naming-convention"
  severity: "warning"

- id: "ts-line-length"
  severity: "warning"
```

---

## Correction Suggestion Best Practices

### 1. Provide Deterministic Fixes When Possible

**Principle**: Automatically fix violations that have a single correct solution.

**Why**: Automated fixes reduce manual work and improve compliance.

**Examples of Deterministic Fixes**:

```yaml
# Naming convention - can be automatically fixed
- id: "ts-naming-convention"
  suggestion:
    type: "automatic"
    example: "const userName = 'John';"

# Line length - can be automatically reformatted
- id: "ts-line-length"
  suggestion:
    type: "automatic"
    example: "const result = calculateSomethingVeryLong(\n  param1, param2\n);"

# Formatting - can be automatically fixed
- id: "ts-indentation"
  suggestion:
    type: "automatic"
    example: "  const x = 1;  // Properly indented"
```

### 2. Provide Guidance for Non-Deterministic Fixes

**Principle**: For violations without automatic fixes, provide clear guidance.

**Why**: Guidance helps developers understand how to fix the issue.

**Examples of Non-Deterministic Fixes**:

```yaml
# Complexity reduction - requires code review
- id: "ts-max-complexity"
  suggestion:
    type: "guided"
    guidance: |
      Function complexity exceeds 10. Consider:
      1. Breaking into smaller functions
      2. Extracting conditional logic
      3. Using early returns
      
      Example:
      // Before: Complex function
      function process(data) {
        if (data.valid) {
          if (data.type === 'A') {
            // ... complex logic
          } else if (data.type === 'B') {
            // ... complex logic
          }
        }
      }
      
      // After: Simplified with helper functions
      function process(data) {
        if (!data.valid) return;
        return processType(data);
      }
      
      function processType(data) {
        return data.type === 'A' ? processA(data) : processB(data);
      }

# Type safety - requires developer decision
- id: "ts-no-any"
  suggestion:
    type: "guided"
    guidance: |
      Avoid using 'any' type. Instead:
      1. Use specific types (string, number, etc.)
      2. Use union types (string | number)
      3. Use generics (T)
      4. Use unknown if type is truly unknown
      
      Example:
      // Before
      function process(data: any) { }
      
      // After
      function process(data: string | number) { }
      function process<T>(data: T) { }
```

### 3. Include Code Snippets in Suggestions

**Principle**: Show before/after code examples in suggestions.

**Why**: Visual examples are easier to understand than text descriptions.

**Example**:

```yaml
- id: "ts-naming-convention"
  suggestion:
    type: "automatic"
    before: "const UserName = 'John';"
    after: "const userName = 'John';"
    rationale: "Variables should use camelCase for consistency"
```

### 4. Prioritize Suggestions by Impact

**Principle**: Show most impactful suggestions first.

**Why**: Developers can focus on high-impact fixes first.

**Example**:

```yaml
# High impact: Security issue
- id: "ts-no-eval"
  priority: "high"
  impact: "security"

# Medium impact: Code quality
- id: "ts-max-complexity"
  priority: "medium"
  impact: "maintainability"

# Low impact: Style
- id: "ts-line-length"
  priority: "low"
  impact: "readability"
```

---

## Performance Optimization

### 1. Cache Configuration

**Principle**: Cache parsed configurations to avoid repeated parsing.

**Why**: Caching improves validation performance, especially for large workspaces.

**Implementation**:

```rust
// Cache configuration after loading
let config = load_and_cache_config("workspace-id")?;

// Subsequent calls use cached version
let config = get_cached_config("workspace-id")?;
```

### 2. Validate in Parallel

**Principle**: Run independent validators in parallel.

**Why**: Parallel validation reduces total validation time.

**Implementation**:

```rust
// Run validators in parallel
let results = futures::future::join_all(vec![
  validate_syntax(code),
  validate_style(code),
  validate_complexity(code),
  validate_security(code),
]).await;
```

### 3. Implement Early Exit

**Principle**: Stop validation on first critical violation if configured.

**Why**: Early exit reduces unnecessary processing for critical violations.

**Implementation**:

```rust
for violation in violations {
  if violation.severity == Severity::Error {
    return Err(violation);  // Exit early on critical violation
  }
}
```

### 4. Use Incremental Validation

**Principle**: Only validate changed files when possible.

**Why**: Incremental validation is faster than full validation.

**Implementation**:

```rust
// Only validate changed files
let changed_files = get_changed_files()?;
for file in changed_files {
  validate_file(&file)?;
}
```

### 5. Set Reasonable Timeouts

**Principle**: Set timeouts for validation operations.

**Why**: Timeouts prevent validation from hanging on problematic code.

**Implementation**:

```rust
// Set 5-second timeout for validation
let result = timeout(Duration::from_secs(5), validate_code(code)).await?;
```

---

## Integration Patterns

### 1. Integrate with Code Generation Pipeline

**Principle**: Validate code immediately after generation.

**Why**: Early validation catches issues before code is committed.

**Pattern**:

```
Generate Code → Validate → Report Violations → Block/Allow
```

### 2. Integrate with CI/CD Pipeline

**Principle**: Run validation in CI/CD to catch violations before merge.

**Why**: CI/CD integration ensures all code meets standards before deployment.

**Example**:

```yaml
# GitHub Actions
- name: Validate Standards
  run: wst standards validate src/**/*.ts
```

### 3. Integrate with Pre-commit Hooks

**Principle**: Run validation before commit to catch violations early.

**Why**: Pre-commit hooks prevent violations from entering the repository.

**Example**:

```bash
#!/bin/bash
# .git/hooks/pre-commit
for file in $(git diff --cached --name-only); do
  wst standards validate "$file" || exit 1
done
```

### 4. Integrate with IDE

**Principle**: Show violations in IDE as developers write code.

**Why**: Real-time feedback helps developers fix issues immediately.

**Implementation**: IDE extensions that call validation API

---

## Team Collaboration

### 1. Establish Standards Governance

**Principle**: Create a process for proposing, reviewing, and approving new standards.

**Why**: Governance ensures standards are well-considered and team-approved.

**Process**:

1. Propose new standard with rationale
2. Discuss with team
3. Test with sample code
4. Get approval from team lead
5. Deploy to production
6. Monitor compliance

### 2. Document Standards Rationale

**Principle**: Document why each standard exists.

**Why**: Understanding rationale helps team members follow standards consistently.

**Example**:

```yaml
- id: "ts-naming-convention"
  name: "Naming Convention"
  rationale: |
    Consistent naming conventions improve code readability and reduce
    cognitive load when reading code. camelCase is the standard for
    JavaScript/TypeScript and is used by the entire ecosystem.
  
  team_discussion: |
    Discussed in team meeting on 2024-11-15.
    Consensus: Adopt camelCase for all variables and functions.
    Exception: Constants use SCREAMING_SNAKE_CASE.
```

### 3. Communicate Standards Changes

**Principle**: Notify team when standards change.

**Why**: Communication ensures team is aware of new requirements.

**Example**:

```
Subject: New Standards: JSDoc Required for Public Functions

We've added a new standard requiring JSDoc comments for all public functions.
This helps improve code documentation and IDE support.

New Standard: ts-jsdoc-required
Severity: warning
Effective: 2024-11-20

Examples:
✓ Correct:
  /**
   * Gets user by ID
   * @param id - User ID
   * @returns User object
   */
  export function getUser(id: string): User { }

✗ Incorrect:
  export function getUser(id: string): User { }

Questions? Reply to this email or open an issue.
```

### 4. Provide Training

**Principle**: Train team members on standards and how to follow them.

**Why**: Training ensures consistent understanding and compliance.

**Training Topics**:

- Standards overview and rationale
- How to run validation
- How to interpret violation reports
- How to apply correction suggestions
- How to propose new standards

---

## Monitoring and Metrics

### 1. Track Compliance Metrics

**Principle**: Monitor standards compliance over time.

**Why**: Metrics help identify trends and areas for improvement.

**Key Metrics**:

- Total violations per file
- Violations by severity level
- Violations by rule
- Compliance percentage
- Trend over time

**Example**:

```
Standards Compliance Report - November 2024

Total Files: 150
Files with Violations: 23 (15%)
Total Violations: 87

By Severity:
  - Errors: 5 (6%)
  - Warnings: 72 (83%)
  - Info: 10 (11%)

By Rule:
  - ts-naming-convention: 35 (40%)
  - ts-line-length: 28 (32%)
  - ts-jsdoc-required: 15 (17%)
  - ts-no-any: 9 (10%)

Trend:
  - October: 120 violations
  - November: 87 violations
  - Improvement: 27% reduction
```

### 2. Generate Compliance Reports

**Principle**: Generate regular compliance reports for team review.

**Why**: Reports help track progress and identify areas needing attention.

**Report Contents**:

- Compliance summary
- Violations by file
- Violations by rule
- Trend analysis
- Recommendations

### 3. Set Compliance Goals

**Principle**: Establish compliance targets for the team.

**Why**: Goals provide motivation and direction for improvement.

**Example Goals**:

- Reduce violations by 10% per month
- Achieve 95% compliance within 3 months
- Eliminate all critical violations
- Reduce average violations per file from 2 to 1

### 4. Monitor Rule Effectiveness

**Principle**: Track which rules are most effective at catching issues.

**Why**: Effectiveness data helps prioritize rule improvements.

**Metrics**:

- Violations caught per rule
- False positive rate per rule
- Time to fix per rule
- Developer satisfaction per rule

---

## Continuous Improvement

### 1. Regularly Review Standards

**Principle**: Review standards quarterly to ensure they're still relevant.

**Why**: Standards should evolve as team and codebase evolve.

**Review Process**:

1. Gather feedback from team
2. Analyze compliance metrics
3. Identify rules that are too strict or too lenient
4. Propose adjustments
5. Test with sample code
6. Deploy changes

### 2. Adjust Severity Levels

**Principle**: Adjust severity levels based on team feedback and compliance data.

**Why**: Appropriate severity levels improve compliance and team satisfaction.

**Example**:

```yaml
# Before: Too strict
- id: "ts-line-length"
  severity: "error"  # Blocks generation

# After: More reasonable
- id: "ts-line-length"
  severity: "warning"  # Doesn't block generation
```

### 3. Add New Standards Based on Issues

**Principle**: Add new standards when recurring issues are identified.

**Why**: New standards prevent similar issues in the future.

**Process**:

1. Identify recurring issue in code reviews
2. Propose standard to catch this issue
3. Discuss with team
4. Implement standard
5. Deploy to production

### 4. Remove Ineffective Standards

**Principle**: Remove standards that aren't catching issues or are too strict.

**Why**: Removing ineffective standards reduces noise and improves compliance.

**Criteria for Removal**:

- No violations in last 3 months
- High false positive rate
- Team consensus that rule is not valuable
- Better alternative rule exists

---

## Common Pitfalls

### 1. Too Many Rules at Once

**Pitfall**: Adding too many standards at once overwhelms the team.

**Solution**: Start with 5-10 core standards and gradually add more.

### 2. Conflicting Rules

**Pitfall**: Rules that contradict each other create impossible situations.

**Solution**: Review rules for conflicts before deployment.

### 3. Unclear Violation Messages

**Pitfall**: Vague error messages confuse developers.

**Solution**: Write clear, specific violation messages with examples.

### 4. No Correction Suggestions

**Pitfall**: Violations without suggestions require manual investigation.

**Solution**: Always provide correction suggestions or guidance.

### 5. Ignoring Team Feedback

**Pitfall**: Imposing standards without team input leads to resistance.

**Solution**: Involve team in standards design and get consensus.

### 6. Not Monitoring Compliance

**Pitfall**: Standards are set but compliance isn't tracked.

**Solution**: Generate regular compliance reports and track metrics.

### 7. Never Updating Standards

**Pitfall**: Standards become outdated as codebase evolves.

**Solution**: Review and update standards regularly.

### 8. Blocking on Non-Critical Issues

**Pitfall**: Using "error" severity for non-critical issues blocks generation unnecessarily.

**Solution**: Reserve "error" severity for truly critical issues.

### 9. Ignoring Language Conventions

**Pitfall**: Imposing standards that conflict with language idioms.

**Solution**: Tailor standards to language conventions.

### 10. No Documentation

**Pitfall**: Standards exist but team doesn't understand why.

**Solution**: Document rationale for each standard.

---

## Summary

Effective standards validation requires:

1. **Clear Configuration**: Well-organized, documented standards
2. **Appropriate Severity**: Correct severity levels for different issues
3. **Helpful Suggestions**: Correction suggestions and guidance
4. **Team Involvement**: Team consensus and feedback
5. **Regular Monitoring**: Tracking compliance and effectiveness
6. **Continuous Improvement**: Updating standards based on feedback
7. **Good Communication**: Keeping team informed of changes
8. **Performance**: Efficient validation that doesn't slow development

By following these best practices, you can establish effective standards validation that improves code quality while maintaining team satisfaction.

---

## See Also

- [Configuration Examples](m4-standards-validation-configuration-examples.md)
- [API Reference](m4-standards-validation-api.md)
- [CLI Commands](m4-standards-validation-cli-commands.md)
- [Troubleshooting](m4-standards-validation-troubleshooting.md)

---

**Last Updated**: November 20, 2024
