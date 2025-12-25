---
inclusion: always
---

# Refactoring & Dependency Reuse Steering

**Category:** Quality / Refactoring  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md, quality-steering.md  
**Learning Reference:** [learning/best-practices/refactoring/dependency-reuse-policy.md](../../../learning/best-practices/refactoring/dependency-reuse-policy.md)

---

## Executive Summary

**Core Principle**: Always operate in refactor-first mode. Prefer well-maintained external dependencies over custom implementations. Internal code has no preservation priority.

**Applies To**: All languages, all frameworks, all projects in this workspace.

---

## Mandatory Rules

### Rule 1: Refactor-First Mode (ALWAYS)

When modifying, extending, reviewing, or debugging ANY code:

1. **Evaluate surrounding implementation** for improvement opportunities
2. **Check if custom code can be replaced** with external dependency
3. **Research if better packages exist** since original implementation

```
NOT just new code — ALL existing code is eligible for refactoring
```

### Rule 2: Dependency Preference Hierarchy

```
1. External well-maintained packages  ← PREFER
2. Shared internal libraries
3. Custom implementation              ← LAST RESORT
```

### Rule 3: Research Before Implementing

Before writing ANY utility code, custom abstraction, or feature:

| Step | Action |
|------|--------|
| 1 | Identify exact functionality needed |
| 2 | Search package registry for language |
| 3 | Evaluate candidates (maintenance, adoption, compatibility) |
| 4 | Document decision if going custom |

**Package Registries by Language:**

| Language | Registry |
|----------|----------|
| Rust | crates.io, lib.rs |
| JavaScript/TypeScript | npm |
| Python | PyPI |
| Go | pkg.go.dev |
| Java/Kotlin | Maven Central |

### Rule 4: No Preservation Priority for Internal Code

If a suitable external package exists, refactor to use it even if this requires:

- ✅ Deleting existing internal code
- ✅ Replacing custom implementations
- ✅ Reorganizing modules or APIs
- ✅ Updating type definitions
- ✅ Changing internal interfaces

**Internal code may be removed freely** as long as:
- No features are lost
- Behavior remains correct or improves
- Tests pass

### Rule 5: Document Custom Implementation Decisions

When choosing custom code over external package:

```markdown
## Custom Implementation Decision: [Feature]

**Why not external package:**
- [ ] No suitable package exists
- [ ] Existing packages incompatible
- [ ] Package unmaintained
- [ ] Unacceptable trade-offs: [specify]

**Search conducted:**
- Registry: [crates.io/npm/PyPI]
- Terms: [search terms]
- Candidates evaluated: [list]
```

---

## Quality Bar

All refactoring MUST:

| Requirement | Mandatory |
|-------------|-----------|
| Preserve functionality | ✅ YES |
| Pass all tests | ✅ YES |
| Reduce complexity | ✅ YES |
| Reduce maintenance burden | ✅ YES |
| Improve correctness (if possible) | Optional |
| Improve performance (if possible) | Optional |

---

## Dependency Selection Criteria

### Must-Have (Required)

| Criterion | Check |
|-----------|-------|
| Active maintenance | Last commit < 1 year (or stable/complete) |
| Wide adoption | Significant downloads/stars |
| Compatible versioning | No dependency conflicts |
| Idiomatic design | Follows language conventions |

### Red Flags (Avoid)

- ❌ Abandoned (no commits > 1 year, unresolved security issues)
- ❌ License conflicts
- ❌ Excessive transitive dependencies
- ❌ Breaking changes without deprecation

---

## Research Workflow

### Online Research (When to Conduct)

Conduct online research when:

1. Implementing functionality that seems like "solved problem"
2. Maintaining custom code that has high complexity
3. Encountering bugs in custom implementations
4. During periodic dependency audits

### Research Steps

```
1. Define exact requirements
2. Search package registry with multiple terms
3. Check "awesome-X" lists for language/domain
4. Search GitHub for similar implementations
5. Check Stack Overflow for recommendations
6. Evaluate top 3-5 candidates
7. Make documented decision
```

---

## Anti-Patterns (BLOCKING)

### NIH (Not Invented Here)

```
BAD:  "We can write our own JSON parser / HTTP client / date library"
GOOD: "Let's use the standard library or well-maintained package"
```

### Premature Optimization

```
BAD:  "We need custom implementation for performance"
GOOD: "Let's benchmark the standard package first"
```

### Dependency Hoarding

```
BAD:  "This package does 100 things, we'll use 2"
GOOD: "Let's find focused package that does exactly what we need"
```

---

## Continuous Improvement

```
Code Change → Evaluate Surroundings → Research Alternatives → Refactor if Better
     ↑                                                              │
     └──────────────────────────────────────────────────────────────┘
```

Every code review should ask:
- Is there custom code here that could use an external package?
- Are we maintaining something the ecosystem already provides?
- Has a better package emerged since this was written?

---

## Verification Checklist

Before completing any task, verify:

- [ ] Searched package registry for relevant functionality
- [ ] No suitable external packages available (if using custom code)
- [ ] Decision documented if going custom
- [ ] Surrounding code evaluated for refactoring opportunities
- [ ] All tests pass after changes
