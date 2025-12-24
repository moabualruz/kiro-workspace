# Learning & Knowledge Management Agent Guide

> **Scope:** Research workflows, knowledge organization, steering creation, and learning domain structure.
> **Parent:** See root `AGENTS.md` for core agent identity and operating rules.

---

## Learning Domain Structure

Search `learning/` using these domains:

| Domain | Purpose | Typical Topics |
|--------|---------|----------------|
| `knowledge-base/` | Deep domain knowledge | SSD, DDD, TDD, architectural patterns |
| `best-practices/` | Proven techniques | API design, version control, testing |
| `style-guides/` | Code/doc style standards | Naming, formatting, documentation |
| `checklists/` | Verification templates | Code review, compliance, deployment |
| `templates/` | Doc/code scaffolding | Steering templates, commit templates |
| `operations/` | Operational procedures | Deployment, monitoring, skills |
| `scripts/` | Automation scripts | Build, clean, utility scripts |

**Action:** After loading steering, search `learning/[domain]/` for supportive knowledge. Cross-reference to steering.

---

## Smart Research & Steering Creation Workflow

**Trigger:** You search for `[category]-[topic].md` in detailed-steering and find NOTHING.

### Phase 1: Generalized Research → Learning

1. **Search existing learning folders first** for related topics (don't duplicate)
2. **Web research (generalized):** Learn the principle/pattern broadly
3. **Create learning doc** at `learning/knowledge-base/[domain]/[generalized-topic].md`
   - Document WHY the pattern exists
   - Document WHEN to use it
   - Document anti-patterns
   - Generic (not project-specific)

**Example:**
```
learning/knowledge-base/code-quality/error-type-discrimination.md
- WHY: Different error types need different recovery strategies
- WHEN: All I/O operations, file handling, network calls
- ANTI-PATTERNS: Generic error messages, catching all errors equally
```

### Phase 2: Specialized Research → Learning

1. **Deep dive (specialized):** Research in project context (RiceGrep, RiceCoder, etc.)
2. **Create specific learning doc** at `learning/best-practices/[domain]/[specific-topic].md`
   - Reference generalized learning doc
   - Document project patterns discovered
   - Link to actual code examples
   - Include metrics/benchmarks if applicable

**Example:**
```
learning/best-practices/error-handling/ricegrep-io-error-patterns.md
- References: error-type-discrimination.md
- Pattern 1: File not found in edit operations
  - Code: projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:877-910
  - Recovery: "Check path and try again"
- Pattern 2: Permission denied in watch operations
  - Code: projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:268-280
```

### Phase 3: Specialized Steering → Detailed Steering

1. **Synthesize research** into actionable guidelines for THIS project
2. **Create steering doc** at `.ai/detailed-steering/[category]-[specialized-topic].md`
   - Link to both generalized AND specialized learning docs
   - Document project-specific rules
   - Include rationale from learning
   - Provide concrete examples/code snippets

**Example:**
```markdown
# .ai/detailed-steering/quality-error-handling-steering.md

**References:**
- Learning (Generalized): learning/knowledge-base/code-quality/error-type-discrimination.md
- Learning (Project): learning/best-practices/error-handling/ricegrep-io-error-patterns.md

**Rule 1:** All I/O errors in edit/write operations MUST be type-discriminated
- Use std::io::ErrorKind matching
- Provide specific recovery suggestions

**Rule 2:** Watch operation errors MUST include file paths
- Extract from notify::Event when available
- Format: "Watch error for files: path1, path2"
```

3. **Update INDEX:** Add entry to `.ai/detailed-steering/INDEX.md`
4. **Use immediately** for your current task

---

## Knowledge Promotion Rules

When new knowledge is discovered:

1. **Create learning doc** → `learning/knowledge-base/[domain]/[topic].md`
2. **Create steering doc** → Summarize for fast access
3. **Link steering → learning** → Ensures full context trace
4. **Update INDEX.md** → List under correct category

This closes the loop between discovery and authority.

---

## Learning Doc Template

```markdown
# [Topic Name]

**Category:** [knowledge-base | best-practices | style-guides]
**Domain:** [api-design | error-handling | testing | ...]
**Created:** YYYY-MM-DD
**References:** [Related docs]

## WHY (Problem Statement)

[Why does this pattern/practice exist? What problem does it solve?]

## WHEN (Applicability)

[When should this be applied? What contexts?]

## HOW (Implementation)

[Concrete steps, patterns, examples]

## ANTI-PATTERNS (What to Avoid)

[Common mistakes, things NOT to do]

## PROJECT EXAMPLES

[Links to actual code in this workspace]

## REFERENCES

[External sources, papers, documentation]
```

---

## Steering Doc Template

```markdown
# [Category] [Topic] Steering

**Category:** [development | quality | architecture | ...]
**Version:** 1.0
**Date:** YYYY-MM-DD
**Authority:** [Parent steering or AGENTS.md]

**References:**
- Learning (Generalized): [path to knowledge-base doc]
- Learning (Project): [path to best-practices doc]

---

## Rule 1: [Concise Rule Name]

[Specific, actionable rule with rationale]

**Pattern:**
```
[Code or pattern example]
```

**Anti-pattern:**
```
[What NOT to do]
```

---

## Rule 2: [Next Rule]

[Continue pattern...]
```

---

## Directory Structure

```
learning/
├── AGENTS.md              ← This file
├── knowledge-base/        ← Deep domain knowledge
│   ├── agent-configuration/
│   ├── architecture/
│   ├── specification-driven-development/
│   └── ...
├── best-practices/        ← Proven techniques
│   ├── api-design/
│   ├── error-handling/
│   ├── testing/
│   └── ...
├── style-guides/          ← Code/doc standards
├── checklists/            ← Verification templates
├── templates/             ← Doc/code scaffolding
│   ├── documentation/
│   ├── steering/
│   └── ...
├── operations/            ← Operational procedures
│   └── ricegrep-skills/
├── scripts/               ← Automation scripts
└── shared/                ← Cross-project resources (opt-in)
```

---

## Reference

- **Root AGENTS.md** - Core identity, operating rules, examples
- **.ai/AGENTS.md** - SSD workflow, spec management
- **detailed-steering/INDEX.md** - Full steering catalog
- **detailed-steering/learning-management.md** - Detailed organization rules
