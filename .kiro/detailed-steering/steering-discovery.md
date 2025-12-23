# Steering Discovery & Creation Workflow

**Category:** Workspace Governance  
**Version:** 1.0  
**Date:** 2025-12-23  
**Authority:** AGENTS.md (Smart Research & Steering Creation Workflow section)

**Purpose:**  
Define how to systematically discover, search for, and create missing steering documents. Ensures no knowledge gaps go unaddressed and all steering is traceable to research.

---

## Quick Reference: When to Search vs. Create

| Scenario | Action | Output |
|----------|--------|--------|
| **Task requires guidance** | Search `.kiro/detailed-steering/[category]-[topic].md` | Steering found → Load & execute |
| **Search returns nothing** | Trigger research workflow | Phase 1, 2, 3 (learn→steer) |
| **Ambiguous category** | Use agent-decision-tree.md | Clarified category |
| **New domain discovered** | Create learning first, then steering | Both docs created |
| **Pattern repeats across specs** | Extract into learning + steering | Prevent future gaps |

---

## Steering Discovery Process (5 Steps)

### Step 1: Identify Need

**Trigger:** You're about to execute a task but don't have guidance.

**Examples:**
- "I need to implement async error handling" → Search: `quality-error-handling-steering.md`
- "I need to refactor the module structure" → Search: `architecture-module-split.md`
- "I need to decide on config format" → Search: `architecture-configuration-steering.md`

**Action:** Document the need clearly:
```
NEED: [Category]-[Topic]
DESCRIPTION: [What you're about to do]
CONTEXT: [Why, what project, constraints]
```

### Step 2: Search Detailed-Steering

**Search pattern:**
```
.kiro/detailed-steering/[category]-[topic].md
```

**Categories to try (in order):**
1. `development-*` (implementing features, writing code)
2. `architecture-*` (system design, module organization)
3. `quality-*` (error handling, logging, validation)
4. `security-*` (auth, encryption, data handling)
5. `operations-*` (deployment, monitoring, releases)
6. `language-*` (language-specific patterns)
7. `workspace-*` (governance, specs, metadata)

**Examples:**
- `development-async-patterns.md`
- `quality-error-handling-steering.md`
- `architecture-configuration-steering.md`
- `language-rust-async-safety.md`

**Success:** File found → Skip to Step 5 (Load & Execute)

### Step 3: Search Learning (If Not Found)

If detailed-steering has nothing, check learning for deep knowledge:

**Search learning/**
```
learning/knowledge-base/[domain]/[topic].md
learning/best-practices/[domain]/[topic].md
```

**Examples:**
- `learning/knowledge-base/code-quality/error-type-discrimination.md`
- `learning/best-practices/testing/async-testing-standard.md`
- `learning/knowledge-base/patterns/circuit-breaker.md`

**Result:** Knowledge doc found but no steering → Go to Step 4A

### Step 4: Create Missing Steering (Research Workflow)

**Trigger:** No steering found, but task is critical and needs guidance.

### 4A: Check for Existing Learning

If learning doc exists:
1. Read learning doc thoroughly
2. Summarize into actionable steering
3. Jump to Step 4C (Create steering)

### 4B: Run Full Research Workflow (3 Phases)

If NO learning doc exists, execute research:

#### Phase 1: Generalized Research → Learning

1. **Search existing learning folders** for related topics (don't duplicate)
2. **Web research (generalized):** Learn the principle/pattern broadly
3. **Create learning doc** at `learning/knowledge-base/[domain]/[generalized-topic].md`
   - Document WHY the pattern exists
   - Document WHEN to use it
   - Document anti-patterns
   - Generic (not project-specific)

**Example:**
```markdown
# Error Type Discrimination

## Why
Different error types need different recovery strategies.
E.g., "file not found" → retry, "permission denied" → escalate, "parse error" → log & skip

## When
- All I/O operations
- File handling
- Network calls
- Database interactions

## How
Use language-specific error type matching:
- Rust: std::io::ErrorKind matching
- Python: except Exception as e, then check e.__class__
- TypeScript: instanceof checks on Error subclasses

## Anti-Patterns
- Catching generic Exception/Error
- Not discriminating by error type
- Same recovery for all errors
```

#### Phase 2: Specialized Research → Learning

1. **Deep dive (specialized):** Research in project context (RiceGrep, RiceCoder, etc.)
2. **Create specific learning doc** at `learning/best-practices/[domain]/[specific-topic].md`
   - Reference generalized learning doc
   - Document project patterns discovered
   - Link to actual code examples
   - Include metrics/benchmarks if applicable

**Example:**
```markdown
# RiceGrep IO Error Patterns

## References
- Learning (Generalized): learning/knowledge-base/code-quality/error-type-discrimination.md

## Pattern 1: File Not Found in Edit Operations
- Code: projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:877-910
- Recovery: "Check path and try again"
- Test: test_edit_nonexistent_file

## Pattern 2: Permission Denied in Watch Operations
- Code: projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:268-280
- Recovery: "Insufficient permissions, check file access"
- Test: test_watch_permission_denied
```

#### Phase 3: Specialized Steering → Detailed Steering

1. **Synthesize research** into actionable guidelines
2. **Create steering doc** at `.kiro/detailed-steering/[category]-[specialized-topic].md`
   - Link to both generalized AND specialized learning docs
   - Document project-specific rules
   - Include rationale from learning
   - Provide concrete examples/code snippets

**Example:**
```markdown
# Quality: Error Handling Steering (RiceGrep/RiceCoder)

**References:**
- Learning (Generalized): learning/knowledge-base/code-quality/error-type-discrimination.md
- Learning (Project): learning/best-practices/error-handling/ricegrep-io-error-patterns.md

## Rule 1: All I/O errors in edit/write operations MUST be type-discriminated
- Use std::io::ErrorKind matching
- Provide specific recovery suggestions
- Pattern: See ricegrep-io-error-patterns.md Pattern 1

## Rule 2: Watch operation errors MUST include file paths
- Extract from notify::Event when available
- Format: "Watch error for files: path1, path2"
- Pattern: See ricegrep-io-error-patterns.md Pattern 2

## Rule 3: Errors MUST be tested
- Create test for each error type
- Verify error message clarity
- Verify recovery path works
```

### Step 4C: Update INDEX.md

Add new steering to `.kiro/detailed-steering/INDEX.md`:

1. Find correct category section
2. Add new doc entry with link
3. Add to document relationships tree
4. Update "Last updated" timestamp
5. Commit with message: "docs: add [category]-[topic].md steering"

### Step 5: Load & Execute

Once steering is found (or created):

1. **Read steering doc** thoroughly
2. **Identify applicable rules** for your task
3. **Load referenced learning docs** for depth
4. **Execute following steering** with traceability comments
5. **Document decisions** in code comments
6. **Test per steering rules**
7. **Update spec status** if applicable

---

## Steering Search Checklist

Before marking steering as "not found", verify:

- [ ] Searched `.kiro/detailed-steering/[category]-[topic].md` (exact name)
- [ ] Tried alternate category names (e.g., `quality-*` vs `development-*`)
- [ ] Checked INDEX.md for similar steering
- [ ] Searched `learning/knowledge-base/` for related knowledge
- [ ] Searched `learning/best-practices/` for project patterns
- [ ] Reviewed agent-behavior/ for specialized agent guidance
- [ ] Asked in INDEX.md: "Is there steering for this category?"

If ALL are empty → Proceed to Step 4 (Research Workflow)

---

## Research Workflow Shortcut

When time-constrained, use this abbreviated path:

1. **Search detailed-steering** (5 min)
2. **Search learning** (5 min)
3. **If found:** Load → Execute (proceed)
4. **If NOT found:**
   - Read AGENTS.md research workflow section
   - Do Phase 1 (generalized) only (15 min web research)
   - Create learning doc (10 min)
   - Create minimal steering doc (10 min)
   - Update INDEX.md (5 min)
   - Resume implementation with new steering (total: 45 min, much faster than guessing)

---

## Steering Categories Reference

### Development
For: Implementing features, writing code, following SSD phases
- `development-process-steering.md` (parent - always load first)
- `development-discovery-steering.md`
- `development-requirements-steering.md`
- `development-design-steering.md`
- `development-tasks-steering.md`
- `development-execution-steering.md`

### Quality
For: Error handling, logging, validation, testing, code review
- `quality-steering.md` (parent)
- `quality-error-handling-steering.md` (NEW - if created)
- `quality-formatting-steering.md`
- `quality-linting-steering.md`
- `quality-type-safety-steering.md`
- `quality-testing-steering.md`
- `quality-code-review-steering.md`

### Architecture
For: System design, module organization, configuration
- `architecture-steering.md` (parent)
- `architecture-system-steering.md`
- `architecture-configuration-steering.md`
- `configuration-driven-architecture.md`

### Operations
For: Deployment, monitoring, releases, logging
- `operations-steering.md` (parent)
- `operations-command-execution-steering.md`
- `operations-logging-steering.md`
- `operations-process-management-steering.md`
- `operations-deployment-steering.md`

### Security
For: Auth, encryption, data protection, compliance
- `security-steering.md` (parent)
- `security-compliance.md`

### Language
For: Language-specific patterns, idioms, standards
- `language-steering.md` (parent)
- `rust-code-quality.md`
- `rust-memory-safety.md`
- `rust-module-organization.md`
- `rust-cli-patterns.md`
- `typescript-standards.md`
- `python-standards.md`

### Workspace Governance
For: Spec management, versioning, commitment tracking
- `workspace-spec-completion-gates.md` (mandatory gap fix workflow)
- `workspace-spec-steering.md` (archiving rules)
- `workspace-governance-steering.md` (project isolation)
- `commit-message-steering.md` (commit standards)

---

## Prevention: Avoid Steering Gaps

### Pattern Recognition

When you notice repeated gaps across specs:

**Example:** Multiple specs need error handling steering
1. Extract lessons into `learning/best-practices/error-handling/[pattern].md`
2. Summarize into `.kiro/detailed-steering/quality-error-handling-steering.md`
3. Update INDEX.md
4. Future specs reference instead of rediscovering

### Steering Maturity

Track steering completeness:

```
Immature (gaps exist):     5-10 steering docs, many search misses
Developing (addressing):   15-20 steering docs, fewer misses
Mature (comprehensive):    30+ steering docs, almost zero misses
Advanced (self-healing):   50+ steering docs, research-first creates gaps
```

Current workspace: **Advanced** (50+ docs, self-healing research)

---

## Keywords for Loading This Document

When you detect:
- "steering missing"
- "don't know where to find"
- "need to create guidance"
- "what steering exists for"
- "how to discover steering"
- "steering discovery"

→ Load this document immediately.

---

## Reference

- **AGENTS.md** - Smart Research & Steering Creation Workflow (parent)
- **workspace-spec-completion-gates.md** - Gap fix workflow (related)
- **agent-decision-tree.md** - Decision logic for steering selection
- **INDEX.md** - Steering registry and navigation
