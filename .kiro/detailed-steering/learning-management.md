# Learning Management & Knowledge Organization

**Category:** Workspace Governance  
**Version:** 1.0  
**Date:** 2025-12-23  
**Authority:** AGENTS.md (Phase 3: Specialized Research → Learning)

**Purpose:**  
Define how to organize, structure, maintain, and evolve learning documents in `learning/`. Ensures consistent, discoverable, reusable knowledge across the workspace.

---

## Learning Directory Structure (Quick Reference)

```
learning/
├── knowledge-base/          [Deep domain knowledge, WHY & WHEN]
│   ├── specification-driven-development/
│   ├── architecture/
│   ├── patterns/
│   ├── testing/
│   ├── [language]/          [Rust, Python, Go, TypeScript, etc.]
│   ├── [domain]/            [Healthcare, Enterprise, Databases, etc.]
│   └── troubleshooting/
│
├── best-practices/          [Proven techniques, HOW & WHEN for projects]
│   ├── api-design/
│   ├── architecture/
│   ├── error-handling/
│   ├── testing/
│   ├── [project-specific]/  [ricegrep-patterns, ricecoder-patterns]
│   └── version-control/
│
├── templates/               [Scaffolding, boilerplates, document templates]
│   ├── steering/            [How to write steering docs]
│   ├── application/         [App structure templates]
│   └── documentation/       [Markdown, API docs, guides]
│
├── checklists/              [Verification templates]
│   ├── code-quality/
│   ├── deployment/
│   └── compliance/
│
├── style-guides/            [Code/doc formatting standards]
│   ├── markdown/
│   ├── code-formatting/
│   └── naming-conventions/
│
├── agent-governance/        [How agents should behave]
│   └── [behavior-specific]/
│
├── operations/              [CI/CD, deployment, monitoring]
│   ├── ansible/
│   ├── ci-examples/
│   └── docker/
│
├── boilerplates/            [Full project starters]
│   ├── flutter-dart/
│   ├── go-echo/
│   ├── nodejs-typescript/
│   └── [other-frameworks]/
│
├── scripts/                 [Automation scripts]
│   ├── cargo-clean-recursive.ps1
│   └── [other-scripts]/
│
└── shared/                  [Workspace-level shared resources]
    └── [shared-resources]/
```

---

## Learning Document Types & Purposes

### 1. Knowledge-Base Documents (WHY & WHEN)

**Location:** `learning/knowledge-base/[domain]/[topic].md`

**Purpose:** Deep, generic understanding of patterns, principles, and concepts

**Content:**
- **WHY:** Why does this pattern/concept exist?
- **WHEN:** When should it be used? What problems does it solve?
- **ANTI-PATTERNS:** What to avoid
- **EXAMPLES:** Code samples (generic, not project-specific)
- **REFERENCES:** External links, books, papers
- **RATIONALE:** Underlying principles

**Example:** `learning/knowledge-base/code-quality/error-type-discrimination.md`

```markdown
# Error Type Discrimination

## Why
Different error types need different recovery strategies.
- File not found → retry or create
- Permission denied → escalate or log
- Parse error → skip or log

## When
- All I/O operations (file, network, database)
- Critical paths where recovery matters
- Error messages need to be specific

## How (Generic)
Language-specific approaches:
- Rust: std::io::ErrorKind matching
- Python: except ErrorType as e
- TypeScript: instanceof ErrorClass

## Anti-Patterns
- Catching generic Exception
- Same recovery for all errors
- Silent failures

## Examples (Generic)
[Code examples without project context]

## References
- Error handling design patterns
- Rust book chapter on error handling
```

---

### 2. Best-Practices Documents (HOW & WHEN for projects)

**Location:** `learning/best-practices/[domain]/[project-specific-topic].md`

**Purpose:** Project-specific proven techniques and patterns

**Content:**
- **References:** Link to knowledge-base doc
- **PATTERNS:** Project patterns discovered
- **CODE EXAMPLES:** Actual code from this project
- **LOCATIONS:** File paths and line numbers
- **METRICS:** Performance, coverage, etc.
- **LESSONS LEARNED:** What worked, what didn't

**Example:** `learning/best-practices/error-handling/ricegrep-io-error-patterns.md`

```markdown
# RiceGrep IO Error Patterns

## References
- Knowledge-Base: learning/knowledge-base/code-quality/error-type-discrimination.md

## Pattern 1: File Not Found in Edit Operations
**Location:** projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:877-910
**Recovery Strategy:** Suggest path check, allow retry
**Tested:** test_edit_file_not_found() ✅

## Pattern 2: Permission Denied in Watch
**Location:** projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:268-280
**Recovery Strategy:** Log error, stop watching that file
**Tested:** test_watch_permission_denied() ✅

## Metrics
- Error types caught: 15
- Recovery success rate: 98%
- User satisfaction: 95%
```

---

### 3. Template Documents (Scaffolding)

**Location:** `learning/templates/[domain]/[type]-template.md`

**Purpose:** Reusable document structure and examples

**Content:**
- **STRUCTURE:** Sections and format
- **EXAMPLE:** Filled-in example
- **PLACEHOLDERS:** What to replace
- **GUIDANCE:** How to use the template

**Example:** `learning/templates/steering/TEMPLATE.md`

```markdown
# [Category]: [Topic] Steering

**Category:** [Development|Architecture|Quality|Security|Operations|Language|Workspace]
**Version:** 1.0
**Date:** YYYY-MM-DD

**References:**
- Learning (Generalized): learning/knowledge-base/[domain]/[topic].md
- Learning (Project): learning/best-practices/[domain]/[project-topic].md

## Purpose
[Why this steering exists, what problem it solves]

## Rules

### Rule 1: [Clear rule statement]
[Details, examples, rationale]

### Rule 2: [Clear rule statement]
[Details, examples, rationale]

## When to Load This Steering
- "phrase1"
- "phrase2"
```

---

## Learning Organization Rules

### Rule 1: Clear Domain Hierarchy

Every learning doc MUST be in one of these domains:

```
knowledge-base/
├── specification-driven-development/   [SSD methodology]
├── architecture/                       [Design patterns]
├── patterns/                           [Code patterns]
├── testing/                            [Test frameworks, strategies]
├── [language]/                         [Language-specific knowledge]
├── [enterprise-domain]/                [Healthcare, Finance, etc.]
└── troubleshooting/                    [Known issues, solutions]

best-practices/
├── api-design/
├── architecture/
├── error-handling/
├── testing/
├── [project-name]-[domain]/           [project-specific patterns]
└── version-control/
```

**Action:** If topic doesn't fit:
1. Check if it belongs in existing domain
2. If not, propose new domain to user
3. Create domain directory
4. Create doc in new domain
5. Update this file with new domain

### Rule 2: Consistent File Naming

**Knowledge-Base:** `[lowercase-with-hyphens].md`
- ✅ `error-type-discrimination.md`
- ✅ `async-patterns.md`
- ✅ `testing-best-practices.md`
- ❌ `ErrorTypeDiscrimination.md` (wrong case)
- ❌ `error_type_discrimination.md` (use hyphens)

**Best-Practices:** `[project-name]-[domain]-[pattern].md`
- ✅ `ricegrep-io-error-patterns.md`
- ✅ `ricecoder-module-organization.md`
- ❌ `error-patterns.md` (missing project)
- ❌ `ricegrep-io-ErrorPatterns.md` (wrong case)

**Templates:** `[type]-template.md` or `[type]-example.md`
- ✅ `steering-template.md`
- ✅ `spec-template.md`
- ✅ `api-documentation-template.md`
- ❌ `template.md` (missing type)

### Rule 3: Document Header (MANDATORY)

Every learning doc MUST start with:

```markdown
# [Full Title]

**Domain:** [Domain]  
**Category:** [Type: Knowledge-Base|Best-Practice|Template|Guide]  
**Version:** 1.0  
**Date:** YYYY-MM-DD  
**Updated:** YYYY-MM-DD (if updated later)  

**Purpose:**  
[Why this doc exists, what problem it solves]

**Related Docs:**
- [Link to related knowledge-base doc if best-practice]
- [Link to related steering doc]
- [Link to related learning doc]
```

### Rule 4: Clear Content Structure

**Knowledge-Base** must have sections:
- [ ] Why (purpose, principle)
- [ ] When (use cases, constraints)
- [ ] How (implementation approach, language-specific)
- [ ] Examples (code samples, generic)
- [ ] Anti-Patterns (what to avoid)
- [ ] References (external links)

**Best-Practice** must have sections:
- [ ] References (link to knowledge-base)
- [ ] Patterns (specific patterns found)
- [ ] Code Examples (actual code with locations)
- [ ] Metrics (performance, coverage, success)
- [ ] Lessons Learned (what worked, what didn't)

**Template** must have sections:
- [ ] Structure (sections outline)
- [ ] Example (filled-in example)
- [ ] Guidance (how to use)
- [ ] Placeholders (what to replace)

### Rule 5: Traceability (Link to Steering)

Every learning doc MUST be linked from at least one steering doc:

**In steering doc:**
```markdown
**References:**
- Learning (Generalized): learning/knowledge-base/code-quality/error-type-discrimination.md
- Learning (Project): learning/best-practices/error-handling/ricegrep-io-error-patterns.md
```

**Action:** After creating learning doc:
1. Create or update steering doc that references it
2. Add steering doc to INDEX.md
3. Verify link works

### Rule 6: Code Examples with Locations

Every code example MUST include location:

**In best-practices doc:**
```markdown
## Pattern: File Not Found Recovery

**Location:** projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:877-910
**Test:** projects/ricecoder/crates/ricegrep/tests/mcp_tests.rs:150-170

[Code snippet]
```

**Why:** Allows agents to find actual implementation

### Rule 7: Version Tracking

**Initial creation:**
```markdown
**Version:** 1.0
**Date:** 2025-12-23
```

**After significant update:**
```markdown
**Version:** 1.1
**Date:** 2025-12-23
**Updated:** 2025-12-25 (added new pattern X)
```

**When to increment:**
- 1.0 → 1.1: Added new section, updated example
- 1.1 → 2.0: Major restructure, removed sections, contradicts 1.0

### Rule 8: Markdown Formatting Standards

**Headers:**
```markdown
# Top Level (Doc Title)
## Section
### Subsection
```

**Emphasis:**
- **Bold** for important terms
- `Code` for code snippets, function names
- [Links](path) for cross-references

**Lists:**
- Use `- ` for unordered
- Use `1. ` for ordered
- Indent nested lists 2 spaces

**Code Blocks:**
````markdown
```rust
// Language-specific code
```
````

### Rule 9: Search Optimization

Every doc MUST include:

**Keywords (at end of doc):**
```markdown
## Keywords
- error-handling
- recovery-strategies
- io-operations
```

**Why:** Enables semantic search

### Rule 10: Regular Review & Maintenance

**Monthly Review:**
- [ ] Check if learning docs are being used
- [ ] Check if steering docs reference them
- [ ] Update version if content changed
- [ ] Fix any broken links
- [ ] Add metrics/success rates if applicable

**Quarterly Consolidation:**
- [ ] Merge similar docs
- [ ] Eliminate duplicates
- [ ] Extract common patterns into new docs
- [ ] Archive outdated docs (move to archive, keep history)

---

## Learning Creation Workflow

### When to Create a Learning Doc

**Trigger:** You discover a pattern or principle that:
1. Applies to MULTIPLE tasks/specs
2. Is REUSABLE across projects
3. Has CLEAR principles/lessons
4. Takes TIME to research (avoid rediscovery)

**Examples:**
- "File error handling pattern" → learning doc (used in many places)
- "How to handle async errors" → learning doc (architectural principle)
- "RiceGrep-specific pattern" → best-practice doc (project-specific)

### Workflow

**Step 1: Identify Topic**
```
TOPIC: Error type discrimination
APPLIES_TO: All I/O operations, network calls, database access
REUSABLE: Yes (many projects need this)
RESEARCH_TIME: 2+ hours to discover properly
DECISION: Create learning doc
```

**Step 2: Determine Type**

- **Knowledge-Base:** Generic principle/pattern (not project-specific)
- **Best-Practice:** Project-specific pattern (from actual code)
- **Template:** Document/code structure for reuse

**Step 3: Create Doc**

Use template from `learning/templates/`

1. Copy appropriate template
2. Fill in header (domain, category, version, date)
3. Fill in sections per template
4. Add references
5. Add code examples with locations
6. Add keywords

**Step 4: Link to Steering**

1. Create or find relevant steering doc
2. Add reference to learning doc
3. Summarize key insights from learning into steering
4. Update INDEX.md with new steering doc

**Step 5: Validate**

- [ ] Doc has header with all metadata
- [ ] All sections filled in
- [ ] Code examples have locations
- [ ] Steering doc references it
- [ ] INDEX.md updated
- [ ] Keywords included
- [ ] Links all work

---

## Learning Maturity Levels

### Level 1: Discovery (New)
- Single example from one project
- Not yet generalized
- Location-specific code
- Status: "NEW"

### Level 2: Documented (Learning Created)
- Generic pattern extracted
- Multiple examples from projects
- Best-practices doc created
- Knowledge-base principles captured
- Status: "DOCUMENTED"

### Level 3: Steering Created
- Steering doc references learning
- Actionable rules extracted
- Used in multiple specs
- Preventing re-discovery
- Status: "STEERED"

### Level 4: Consolidated
- Multiple related docs merged
- Comprehensive coverage
- Search-optimized
- Regularly reviewed
- Status: "CONSOLIDATED"

### Level 5: Evolved
- Version 2.0+
- Updated with new patterns
- Metrics-driven improvements
- Team-validated
- Status: "EVOLVED"

**Target:** Every learning doc should reach Level 3 (Steering) within 2 specs of discovery

---

## Domain Expansion Rules

When discovering NEW domain:

### Example: Healthcare Domain

1. **Create folder:** `learning/knowledge-base/healthcare/`
2. **Create index:** `learning/knowledge-base/healthcare/INDEX.md`
3. **Create first doc:** `learning/knowledge-base/healthcare/hipaa-compliance.md`
4. **Update parent INDEX:** Add reference to new domain
5. **Create steering:** `.kiro/detailed-steering/security-healthcare-compliance.md`
6. **Update workspace INDEX:** `.kiro/detailed-steering/INDEX.md`

---

## Learning Lifecycle

```
DISCOVERY
  ↓
Create learning/knowledge-base/[topic].md
  ↓
RESEARCH
  ↓
Create learning/best-practices/[project]-[topic].md
  ↓
STEERING
  ↓
Create .kiro/detailed-steering/[category]-[topic].md
  ↓
USAGE
  ↓
Multiple specs use steering → learning proves useful
  ↓
CONSOLIDATION
  ↓
Merge similar docs, extract common patterns
  ↓
EVOLUTION
  ↓
Version 2.0, update metrics, add new patterns
  ↓
MAINTENANCE
  ↓
Monthly review, quarterly consolidation, annual archive review
```

---

## Reference

- **AGENTS.md** - Research workflow section
- **steering-discovery.md** - How to find/create steering
- **learning/templates/steering/TEMPLATE.md** - How to write learning docs
- **learning/knowledge-base/specification-driven-development/** - SSD methodology
