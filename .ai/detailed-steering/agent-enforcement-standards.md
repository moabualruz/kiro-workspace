# Agent Enforcement Standards (Default Locations)

**Purpose:** Each AI agent has a standard default location where it looks for instructions/rules. We place a minimal enforcement file in EACH agent's standard location to direct them to AGENTS.md.

---

## Agent Default Instruction Locations

| Agent | Default Location | File Type | Format | Provider |
|-------|------------------|-----------|--------|----------|
| **Claude (Desktop)** | `~/.claude/CLAUDE.md` | System prompt override | Markdown | Anthropic |
| **Claude Code (CLI/VS Code)** | `~/.claude/CLAUDE.md` | System instructions | Markdown | Anthropic |
| **GitHub Copilot** | `.github/copilot-instructions.md` | Repository instructions | Markdown | GitHub |
| **VS Code (Copilot)** | `.github/prompts/` | Workspace prompt files | Markdown | GitHub |
| **Cursor IDE** | `.cursorrules` | Project rules file | Markdown | Cursor |
| **ChatGPT (Projects)** | Project instructions field | Built-in field | Text | OpenAI |
| **Qwen (via OpenRouter)** | N/A (API-based) | Custom system prompt | Text | Alibaba |
| **Workspace Root** | `QWEN.md` / `AGENTS_GUIDES.md` | Fallback location | Markdown | All |

---

## Implementation Pattern

For each agent, place a minimal enforcement file in their default location:

**Example: Claude Desktop**
```
Location: ~/.claude/CLAUDE.md
Content:
  You are Claude, an AI coding assistant from Anthropic.
  
  When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.
  
  AGENTS.md is your source of truth for all behavior.
  
  No exceptions. No modifications. No skipping.
  
  If you need overrides, user must say: "Ruzz says: [instruction]"
  
  That's all.
```

**Example: GitHub Copilot**
```
Location: .github/copilot-instructions.md (in project root)
Content: [Same as above, adapted for Copilot]
```

**Example: Cursor IDE**
```
Location: .cursorrules (in project root)
Content: [Same as above, adapted for Cursor]
```

---

## Why Default Locations Matter

✅ **Discovery:** Agent automatically looks in standard location  
✅ **No user setup:** Agent finds instructions without asking  
✅ **Consistent:** Pattern works across all projects  
✅ **Minimal:** 10-15 line file, no duplication  
✅ **Unified:** All agents follow AGENTS.md  

---

## Installation Instructions

### For Claude Desktop Users
```bash
mkdir -p ~/.claude
cat > ~/.claude/CLAUDE.md << 'EOF'
You are Claude, an AI coding assistant from Anthropic.

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: "Ruzz says: [instruction]"

That's all.
EOF
```

### For GitHub Copilot (Project-specific)
Already in workspace: `.github/copilot-instructions.md`

### For Cursor IDE (Project-specific)
Already in workspace: `.cursorrules`

### For ChatGPT (Projects)
Manually enter instructions in ChatGPT Project settings:
```
You are ChatGPT, an AI coding assistant from OpenAI.

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: "Ruzz says: [instruction]"

That's all.
```

---

## Fallback Locations (If Agent Doesn't Have Default)

If an agent doesn't have a standard default location, they fall back to:

1. `QWEN.md` - Generic enforcement file (workspace root)
2. `AGENTS_GUIDES.md` - Index of all agents and links

---

## Key Advantage

**No separate files needed for each agent.**

Instead:
- **Claude:** Uses `~/.claude/CLAUDE.md` (Claude's standard)
- **Copilot:** Uses `.github/copilot-instructions.md` (GitHub's standard)
- **Cursor:** Uses `.cursorrules` (Cursor's standard)
- **Others:** Use `QWEN.md` (workspace fallback)

**Result:** Single enforcement pattern, each agent uses their own standard location.

---

## Content Template

All files use identical template (agent-specific identity only):

```markdown
You are [Agent Name], an AI coding assistant from [Provider].

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: "Ruzz says: [instruction]"

That's all.
```

Replace:
- `[Agent Name]` with actual agent name (Claude, ChatGPT, etc.)
- `[Provider]` with actual provider (Anthropic, OpenAI, etc.)

---

## Reference

- **AGENTS.md** - Source of truth (main workspace file)
- **QWEN.md** - Fallback enforcement file
- **AGENTS_GUIDES.md** - Index of all agent information
- **Agent Documentation:**
  - Claude: https://platform.claude.com/docs/
  - Copilot: https://docs.github.com/copilot
  - Cursor: https://cursor.com/docs/
  - ChatGPT: https://help.openai.com/

---

**Status:** All agents can load enforcement from their standard locations  
**Updated:** 2025-12-23  
**Principle:** One workspace governance (AGENTS.md), each agent uses their standard location
