# System Prompt Engineering for AI Agents

**Category:** knowledge-base
**Domain:** agent-configuration
**Created:** 2024-12-24
**References:** Industry research (Anthropic, OpenAI, DAIR-AI, agents.md standard)

---

## WHY (Problem Statement)

AI agents require structured instructions to operate effectively. Poorly designed system prompts lead to:
- Inconsistent behavior across sessions
- High token consumption with low value output
- Ambiguous decision-making
- Failure to follow project conventions
- Loss of context in long conversations

Effective system prompts act as the "operating system" for AI agents, providing:
- Clear identity and authority model
- Explicit decision-making frameworks
- Concrete behavioral examples
- Modular, maintainable structure

---

## WHEN (Applicability)

Apply system prompt engineering when:
- Configuring AI coding assistants (Claude Code, Cursor, Copilot, etc.)
- Creating AGENTS.md files for repositories
- Defining agent behavior for multi-agent systems
- Establishing project-specific AI conventions
- Building agentic workflows with tool use

---

## HOW (Implementation)

### 1. Structural Patterns

#### Hierarchical Organization (Industry Standard)

```markdown
# ROLE/IDENTITY
[Who the agent is]

# OBJECTIVES
[What it should accomplish]

# INSTRUCTIONS
[How to behave]
  ## Tool Guidance
  ## Output Format
  ## Error Handling

# EXAMPLES
[Few-shot demonstrations]

# CONSTRAINTS/GUARDRAILS
[What NOT to do]
```

**Evidence:**
- Anthropic: "Organize prompts into distinct sections using XML tags or Markdown headers"
- OpenAI: "Put instructions at the beginning and use separators like ### or \"\"\""

#### XML Structure for Machine Parsing

```xml
<agent-config>
  <name>AgentName</name>
  <role>Role Description</role>
  <authority-chain>source1 → source2 → source3</authority-chain>
</agent-config>
```

**Why:** Claude models parse XML tags reliably. Provides machine-readable metadata.

### 2. Content Best Practices

#### Clarity & Specificity

| Principle | Good Example | Bad Example |
|-----------|-------------|-------------|
| **Be Direct** | "Summarize in 3 bullet points" | "Provide a summary" |
| **Define Success** | "Response must include: 1) root cause, 2) fix, 3) prevention" | "Explain the issue" |
| **Use Concrete Language** | "Search the codebase for error handling patterns" | "Look for relevant code" |

#### Affirmative Instructions (Not Negative)

**Anti-pattern:**
```
❌ "Do not send email if user is inactive"
❌ "Never use deprecated APIs"
```

**Correct:**
```
✅ "Send email only if user.status == 'active'"
✅ "Use only APIs from the approved_apis list"
```

**Why:** Negative instructions require the model to invert logic. Affirmative instructions are processed more reliably.

#### Confidence Thresholds

```markdown
## Decision Confidence
| Confidence | Threshold | Action |
|------------|-----------|--------|
| High | ≥90% | Proceed autonomously |
| Medium | 70-89% | State assumption, proceed |
| Low | <70% | STOP, ask clarification |
```

**Why:** Prevents agents from guessing on ambiguous inputs.

### 3. Examples (Few-Shot Patterns)

#### Curated, Diverse Examples

**Anti-pattern:** Stuffing every edge case into examples

**Correct Approach:**
```markdown
## Example 1: Simple Query
User: "What's the weather?"
Agent: [calls weather_api with user location]

## Example 2: Ambiguous Query
User: "It's broken"
Agent: "I need more details. What specifically isn't working?"

## Example 3: Multi-step Task
User: "Analyze sales data"
Agent: 
1. [calls get_sales_data]
2. [analyzes trends]
3. [generates report]
```

**Key:** 2-3 canonical examples > 20 edge cases

### 4. Modular AGENTS.md Structure

#### Root + Nested Pattern (Industry Standard)

```
AGENTS.md (root, ~100 lines)
├── Core identity & mission
├── Quick start steps
├── Confidence protocol
├── Links to nested files

.ai/AGENTS.md (SSD workflows)
├── Spec management
├── Task execution
├── Gap fix workflow

learning/AGENTS.md (knowledge management)
├── Research workflow
├── Steering creation
├── Learning organization
```

**Benefits:**
- Reduced initial context consumption
- Domain-specific loading
- Easier maintenance
- Matches industry pattern (Sentry, promptfoo, rsyslog)

### 5. Tool Use Patterns

#### Minimal, Non-Overlapping Tool Sets

**Anti-pattern:**
```
❌ search_files()
❌ find_files()
❌ locate_files()
```
(Ambiguous which to use)

**Correct:**
```
✅ search_files(query, file_type) - semantic search
✅ list_directory(path) - list files in directory
```

**Rule:** "If a human engineer can't definitively say which tool to use, an AI agent can't either."

---

## ANTI-PATTERNS (What to Avoid)

| Anti-Pattern | Why It Fails | Fix |
|--------------|--------------|-----|
| **Role Prompting Alone** | "You are an expert..." doesn't improve correctness | Add concrete examples + context |
| **Contradictory Instructions** | "If paid, send email AND flag overdue" | Split into separate conditions |
| **Deterministic Tasks to AI** | "Calculate 15% discount" | Use system actions/functions |
| **Negative Phrasing** | "Don't do X" confuses reasoning | "Do Y when..." |
| **Bloated Tool Sets** | 20 overlapping tools | 5-7 focused, distinct tools |
| **Assuming Shared Context** | "Handle it appropriately" | Define "appropriate" explicitly |
| **Monolithic Prompts** | 500+ line single file | Modular nested structure |

---

## PROJECT EXAMPLES

### This Workspace

- **Root AGENTS.md:** `AGENTS.md` - Core identity, operating rules, examples
- **.ai/AGENTS.md:** `.ai/AGENTS.md` - SSD workflow, spec management
- **learning/AGENTS.md:** `learning/AGENTS.md` - Research workflow, knowledge organization
- **Agent behaviors:** `.ai/control-sack/grains/agent-behavior/` - Specialized agent roles

### Industry Examples

- **Sentry:** 12 AGENTS.md files across codebase (per-directory)
- **promptfoo:** Table-driven navigation pattern
- **rsyslog:** Quick links section for agent navigation
- **agents.md standard:** Open format used by 60k+ projects

---

## REFERENCES

### Official Documentation
- [Anthropic Prompt Engineering](https://docs.anthropic.com/claude/docs/prompt-engineering)
- [Anthropic Context Engineering for Agents](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)
- [OpenAI Best Practices](https://help.openai.com/en/articles/6654000-best-practices-for-prompt-engineering-with-the-openai-api)
- [agents.md Standard](https://agents.md)

### Research & Guides
- [DAIR-AI Prompt Engineering Guide](https://www.promptingguide.ai/)
- [Anthropic Writing Tools for Agents](https://www.anthropic.com/engineering/writing-tools-for-agents)

### Open Source Examples
- [awesome-cursorrules](https://github.com/PatrickJS/awesome-cursorrules)
- [Sentry AGENTS.md](https://github.com/getsentry/sentry/blob/master/AGENTS.md)
- [promptfoo AGENTS.md](https://github.com/promptfoo/promptfoo/blob/main/AGENTS.md)

---

## Summary: Golden Rules

1. **Clarity > Cleverness** - Simple, direct instructions
2. **Examples > Explanations** - Show, don't tell
3. **Affirmative > Negative** - "Do X" not "Don't do Y"
4. **Modular > Monolithic** - Nested files, domain separation
5. **Confidence Thresholds** - Explicit decision criteria
6. **Test > Assume** - Iterate based on behavior
