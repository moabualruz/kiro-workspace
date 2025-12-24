# Agent Configuration Steering

**Category:** Workspace Governance
**Version:** 1.0
**Date:** 2024-12-24
**Authority:** AGENTS.md (root)

**References:**
- Learning (Generalized): `learning/knowledge-base/agent-configuration/system-prompt-engineering.md`

---

## Purpose

Define rules for creating, maintaining, and organizing AGENTS.md files and agent configuration across this workspace.

---

## Rule 1: Modular AGENTS.md Structure

All agent configuration MUST follow a modular, nested structure.

**Pattern:**
```
AGENTS.md (root, ≤300 lines)
├── Core identity & mission
├── Quick start (5 steps max)
├── Canonical examples (3-4)
├── Operating rules
├── Confidence protocol
├── Authority table
├── Links to nested AGENTS.md

.ai/AGENTS.md (SSD domain)
├── Spec management
├── Routing rules
├── Workflow phases

learning/AGENTS.md (knowledge domain)
├── Research workflow
├── Steering creation
├── Learning organization

projects/[name]/AGENTS.md (project-specific)
├── Project conventions
├── Technology stack
├── Build/test commands
```

**Anti-pattern:**
- Single 500+ line AGENTS.md with all content
- Duplicated content across multiple files
- No clear links between nested files

---

## Rule 2: XML Machine-Readable Header

All AGENTS.md files MUST start with an XML config header.

**Pattern:**
```xml
<!-- AGENT CONFIGURATION - Machine-Readable Header -->
<agent-config>
  <name>[AgentName]</name>
  <role>[Role Description]</role>
  <authority-chain>[source1 → source2 → ...]</authority-chain>
  <output-mode>[traceable-code-artifacts | chat | hybrid]</output-mode>
  <verbosity>[minimal | normal | verbose]</verbosity>
</agent-config>
<!-- END AGENT CONFIGURATION -->
```

**Why:** Enables tooling to parse agent configuration programmatically.

---

## Rule 3: Canonical Examples Required

All AGENTS.md files MUST include 2-4 canonical examples demonstrating expected agent behavior.

**Pattern:**
```markdown
### Example N: [Scenario Name]
**Input:** [What the agent receives]
**Output:**
```
1. [Step 1]
2. [Step 2]
3. [Result]
```
```

**Required Scenarios:**
1. Session start / task continuation
2. Missing information (STOP protocol)
3. Research trigger (steering not found)
4. Completion / gap fix workflow

---

## Rule 4: Confidence Protocol Required

All AGENTS.md files MUST include a confidence threshold table.

**Pattern:**
```markdown
| Confidence | Threshold | Action |
|------------|-----------|--------|
| High | ≥90% | Proceed autonomously |
| Medium | 70-89% | State assumption, proceed |
| Low | <70% | STOP, ask clarification |
```

**Required Triggers:**
- Ambiguous user request
- Multiple valid interpretations
- Missing critical context
- Conflicting requirements

---

## Rule 5: Authority Table Format

Authority/override sections MUST use table format.

**Pattern:**
```markdown
| Priority | Source | Scope |
|----------|--------|-------|
| 1 | [highest authority] | [scope] |
| 2 | [secondary] | [scope] |
| ... | ... | ... |
```

**Anti-pattern:**
- Numbered list spanning 20+ lines
- Prose description of authority chain
- Nested bullet points

---

## Rule 6: Affirmative Instructions Only

All rules MUST be stated affirmatively (what TO do, not what NOT to do).

**Pattern:**
```
✅ "Use MCP tools for all codebase queries"
✅ "Proceed only if confidence ≥90%"
✅ "Document decisions in files, not chat"
```

**Anti-pattern:**
```
❌ "Do not use grep command"
❌ "Never proceed without confirmation"
❌ "Don't put reasoning in chat"
```

---

## Rule 7: Nested File Cross-References

All nested AGENTS.md files MUST include:
1. Reference to parent AGENTS.md
2. Scope declaration
3. Cross-references to related nested files

**Pattern:**
```markdown
> **Scope:** [What this file covers]
> **Parent:** See root `AGENTS.md` for core identity and operating rules.

## Reference

- **Root AGENTS.md** - Core identity, operating rules
- **[related]/AGENTS.md** - [What it covers]
```

---

## Rule 8: Update Protocol

When updating AGENTS.md files:

1. **Check scope** - Is this the correct file to update?
2. **Maintain structure** - Follow existing section order
3. **Update cross-references** - If adding sections, update links
4. **Test examples** - Ensure examples still reflect current behavior
5. **Update date** - Modify header date/version

**Frequency:**
- Review quarterly or after major workflow changes
- Update immediately when adding new agent behaviors
- Synchronize nested files when modifying root

---

## Rule 9: Project-Specific AGENTS.md

Project directories (`projects/[name]/`) MAY have their own AGENTS.md.

**Required Content:**
- Technology stack
- Build/test commands
- Project-specific conventions
- Deviations from workspace defaults

**Pattern:**
```markdown
# [Project Name] Agent Guide

> **Scope:** Project-specific conventions for [name].
> **Parent:** See root `AGENTS.md` for workspace-wide rules.

## Technology Stack
- Language: [Rust/Python/TypeScript/...]
- Framework: [...]
- Build: [command]
- Test: [command]

## Project Conventions
[Specific patterns, naming, etc.]
```

---

## Verification Checklist

When creating or reviewing AGENTS.md:

- [ ] XML header present and valid
- [ ] ≤300 lines for root, ≤250 for nested
- [ ] 2-4 canonical examples included
- [ ] Confidence protocol table present
- [ ] Authority in table format
- [ ] All instructions affirmative
- [ ] Cross-references to related files
- [ ] Parent reference (for nested files)
- [ ] Date/version current

---

## Reference

- **Learning doc:** `learning/knowledge-base/agent-configuration/system-prompt-engineering.md`
- **Root AGENTS.md:** `AGENTS.md`
- **Nested files:** `.ai/AGENTS.md`, `learning/AGENTS.md`
- **Industry standard:** [agents.md](https://agents.md)
