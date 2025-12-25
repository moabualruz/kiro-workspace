# Dependency Reuse Policy - Best Practices

**Category:** Refactoring / Dependency Management  
**Version:** 1.0  
**Date:** 2025-12-25  
**Scope:** Language-agnostic best practices for dependency reuse and continuous refactoring

---

## Overview

This document establishes best practices for continuous refactoring and dependency reuse in software projects. The core principle is that external, well-maintained dependencies should always be preferred over custom implementations.

---

## Core Philosophy

### Refactor-First Mode

- **Treat the entire codebase as eligible for continuous refactoring**
- Not just newly written code - ALL existing code should be evaluated
- When modifying, extending, reviewing, or debugging any part of a codebase, systematically evaluate surrounding implementation for improvement opportunities

### Dependency Preference Hierarchy

1. **Well-maintained external packages** (crates.io, npm, PyPI, Maven Central, etc.)
2. **Shared internal libraries** (if organization maintains)
3. **Custom implementation** (last resort)

---

## Dependency Selection Criteria

### Must-Have Criteria

| Criterion | Why It Matters |
|-----------|----------------|
| **Active maintenance** | Security patches, bug fixes, compatibility updates |
| **Wide adoption** | Battle-tested, well-documented, community support |
| **Compatible versioning** | Doesn't introduce dependency conflicts |
| **Idiomatic design** | Follows language conventions, easy to integrate |

### Nice-to-Have Criteria

| Criterion | Benefit |
|-----------|---------|
| **Minimal transitive dependencies** | Reduces bloat and conflict risk |
| **Good documentation** | Faster integration, fewer surprises |
| **Active community** | Stack Overflow answers, GitHub issues resolved |
| **Permissive license** | MIT, Apache 2.0 preferred |

### Red Flags (Avoid)

- Last commit > 1 year ago (unless stable/complete)
- No response to security issues
- Conflicting license requirements
- Breaking changes without deprecation
- Excessive transitive dependencies

---

## Refactoring Rules

### When to Refactor to External Dependency

If a suitable package exists, refactor to use it even if this requires:

1. **Deleting existing internal code**
2. **Replacing custom implementations**
3. **Reorganizing modules or APIs**
4. **Updating type definitions**

### Internal Code Has No Preservation Priority

Internal code may be removed freely as long as:

- No features are lost
- Behavior remains correct or improves
- Test coverage is maintained
- Performance is acceptable

### When Custom Code is Acceptable

Writing new custom code is acceptable only after determining that:

1. No appropriate package exists
2. Existing packages are incompatible with project requirements
3. Existing packages are unmaintained or abandoned
4. Package introduces unacceptable trade-offs (security, performance, size)

**Document the decision** when choosing custom implementation over existing packages.

---

## Quality Bar for Refactoring

All refactoring must:

| Requirement | Verification |
|-------------|--------------|
| **Preserve functionality** | All tests pass, no feature regression |
| **Expand functionality** (optional) | New features from better package |
| **Reduce complexity** | Fewer lines of custom code |
| **Reduce maintenance burden** | External team maintains dependency |
| **Improve correctness** | More battle-tested implementation |
| **Improve clarity** | Idiomatic API, better documentation |

---

## Research Workflow

### Step 1: Identify Functionality

Before implementing or modifying any functionality:

```
What problem does this code solve?
What are the exact requirements?
What edge cases must be handled?
```

### Step 2: Search Package Registries

| Language | Primary Registry | Secondary |
|----------|-----------------|-----------|
| Rust | crates.io | lib.rs |
| JavaScript/TypeScript | npm | GitHub packages |
| Python | PyPI | conda-forge |
| Go | pkg.go.dev | GitHub |
| Java/Kotlin | Maven Central | JCenter |

### Step 3: Evaluate Candidates

For each candidate:

1. Check last commit date
2. Check download/usage statistics
3. Review open issues (especially security)
4. Check compatibility with project version
5. Review API design and documentation
6. Estimate integration effort

### Step 4: Document Decision

Create brief documentation:

```markdown
## Dependency Decision: [Functionality]

**Selected:** [package-name] v[version]
**Reason:** [Brief justification]
**Alternatives Considered:** [List]
**Why not custom:** [Explanation]
```

---

## Anti-Patterns to Avoid

### NIH (Not Invented Here) Syndrome

**Bad:** "We can write our own JSON parser / HTTP client / date library"
**Good:** "Let's use the standard library or well-maintained package"

### Premature Optimization

**Bad:** "We need a custom implementation for performance"
**Good:** "Let's benchmark the standard package first"

### Cargo Culting

**Bad:** "We always use X package for this"
**Good:** "Let's verify X is still the best choice for our needs"

### Dependency Hoarding

**Bad:** "This package does 100 things, we'll use 2"
**Good:** "Let's find a focused package that does exactly what we need"

---

## Continuous Improvement Cycle

```
┌─────────────────────────────────────────┐
│         Code Review / Modification       │
└──────────────────┬──────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────┐
│   Evaluate surrounding implementation    │
│   - Custom code that could be replaced?  │
│   - Better packages available now?       │
│   - Maintenance burden reduction?        │
└──────────────────┬──────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────┐
│        Research package registries       │
└──────────────────┬──────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────┐
│   Refactor to better solution if found   │
└─────────────────────────────────────────┘
```

---

## References

- [Semantic Versioning](https://semver.org/)
- [SPDX License List](https://spdx.org/licenses/)
- Rust: [Are We X Yet?](https://areweyetgame.com/) ecosystem trackers
- JavaScript: [npm trends](https://npmtrends.com/)
- Python: [PyPI Stats](https://pypistats.org/)
