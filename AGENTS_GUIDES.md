# Agent Enforcement Files Index

This document indexes enforcement files for all known AI coding agents.

Each agent looks for instructions in their standard default location. We place minimal enforcement files in those locations to direct agents to follow AGENTS.md.

---

## All Agents & Standard Locations

| Agent | Standard Location | Setup Required | Status |
|-------|-------------------|-----------------|--------|
| **Claude** (Desktop/CLI) | `~/.claude/CLAUDE.md` | ✅ [Installation](./CLAUDE_INSTALLATION.md) | ✅ Active |
| **Copilot** (GitHub/VS Code) | `.github/copilot-instructions.md` | ✅ Included in workspace | ✅ Active |
| **Cursor** | `.cursorrules` | ✅ Included in workspace | ✅ Active |
| **ChatGPT** (Projects) | Project settings → Instructions | Manual entry | ✅ Supported |
| **Qwen** (Workspace fallback) | `QWEN.md` | ✅ Included in workspace | ✅ Active |

---

## How Each Agent Works

### Claude (Desktop & CLI)
- **Location:** `~/.claude/CLAUDE.md` (system-wide)
- **Setup:** Run [installation script](./CLAUDE_INSTALLATION.md)
- **Auto-load:** Yes - Claude automatically loads this file
- **Works across:** All projects using Claude

### GitHub Copilot
- **Location:** `.github/copilot-instructions.md` (in workspace)
- **Setup:** Already in workspace
- **Auto-load:** Yes - Copilot automatically loads this file
- **Works across:** This workspace only

### Cursor IDE
- **Location:** `.cursorrules` (in workspace)
- **Setup:** Already in workspace
- **Auto-load:** Yes - Cursor automatically loads this file
- **Works across:** This workspace only

### ChatGPT (Projects)
- **Location:** Project settings → Custom Instructions
- **Setup:** Manual - copy instructions from `QWEN.md`
- **Auto-load:** No - requires manual entry
- **Works across:** Single ChatGPT project only

### Qwen (Fallback)
- **Location:** `QWEN.md` (workspace root)
- **Setup:** Already in workspace
- **Auto-load:** No - agent must check root
- **Works across:** Agents without standard locations

---

## Standard Locations Explained

**Why separate files?**
- Each agent has its own standard default location
- Agent automatically checks standard location (no user setup)
- Consistent with each tool's documentation
- Minimal duplication (same message, different locations)

**Pattern:**
- Claude → `~/.claude/CLAUDE.md`
- Copilot → `.github/copilot-instructions.md`
- Cursor → `.cursorrules`
- Others → `QWEN.md` (fallback)

---

## Installation Checklist

- [ ] Claude: Follow [installation](./CLAUDE_INSTALLATION.md)
- [ ] Copilot: File already at `.github/copilot-instructions.md`
- [ ] Cursor: File already at `.cursorrules`
- [ ] ChatGPT: Manually copy from QWEN.md to Project settings
- [ ] Qwen: File already at workspace root (QWEN.md)

---

## How to Use

When ANY agent starts working in this workspace:

1. **Agent checks their standard location for instructions**
    - Claude checks: `~/.claude/CLAUDE.md` (system-wide)
    - Copilot checks: `.github/copilot-instructions.md` (workspace)
    - Cursor checks: `.cursorrules` (workspace)
    - Others check: `QWEN.md` (workspace fallback)

2. **Agent loads their enforcement file**
    - File is minimal (10-15 lines)
    - Only says: "Follow AGENTS.md"

3. **Agent loads AGENTS.md**
    - Gets full workflow, authority order, all guidance
    - Never deviates from AGENTS.md

4. **Agent works per AGENTS.md**
    - Load detailed-steering for specific guidance
    - Load learning for deep knowledge
    - Follow 7-phase SSD workflow

---

## Enforcement File Pattern

All enforcement files follow identical pattern:

```markdown
You are [Agent Name], an AI coding assistant from [Provider].

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.

AGENTS.md is your source of truth for all behavior.

No exceptions. No modifications. No skipping.

If you need overrides, user must say: **"Ruzz says: [instruction]"**

That's all.
```

**Why this pattern:**
- Minimal (no confusion, no extra content)
- Clear (unambiguous enforcement)
- Agent-specific (each knows their identity)
- Unified (all agents follow AGENTS.md)

---

## Adding New Agents

To add enforcement for a new agent:

1. **Identify the agent's standard location** (check their documentation)
2. **Create file at standard location** with the pattern above
3. Replace [Agent Name] and [Provider]
4. Update the table above

Example (hypothetical agent):
```markdown
You are Grok, an AI coding assistant from xAI.

When working in this workspace, you MUST load and follow **AGENTS.md** in its entirety.
...
```

**Key:** Place at agent's standard default location, not in workspace root (unless agent has no standard location).

---

## Override Mechanism

Only ONE way to override AGENTS.md enforcement:

User says: **"Ruzz says: [new instruction]"**

This applies to ALL agents equally.

---

## Reference

- **AGENTS.md** - Source of truth for all agent behavior
- **QWEN.md** - Fallback enforcement file (agents without standard locations)
- **CLAUDE_INSTALLATION.md** - How to install enforcement for Claude

---

**Purpose:** Ensure every agent, regardless of provider, follows consistent workspace governance.

**Status:** All enforcement files active and operational.

**Last Updated:** 2025-12-23
