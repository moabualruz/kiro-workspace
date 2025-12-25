# Task 20: Prompt System — Faithful Translation Audit

**Status:** 🔄 ANALYSIS COMPLETE - Entire prompt system MISSING  
**Priority:** HIGH  
**Last Updated:** 2025-12-25  
**Blocker:** ~1500 lines of new code required across multiple modules

## Progress Summary

| Gap | Description | Status |
|-----|-------------|--------|
| PROMPT-001 | System prompt assembly | ❌ MISSING |
| PROMPT-002 | Custom instruction loading | ❌ MISSING |
| PROMPT-003 | Provider templates | ❌ MISSING |
| PROMPT-004 | Tool filtering/gating | ❌ MISSING |
| PROMPT-005 | Agent switching | ❌ MISSING |
| PROMPT-006 | Schema transformation | ❌ MISSING |
| PROMPT-007 | MCP integration | ❌ MISSING |
| PROMPT-008 | Compaction | ❌ MISSING |
| PROMPT-009 | Reminder injection | ❌ MISSING |
| PROMPT-010 | Git tree | ❌ MISSING |
| PROMPT-011-015 | Polish features | ❌ MISSING |

**Recommendation:** Phased implementation required:
- Phase 1: System prompts + templates (PROMPT-001-003)
- Phase 2: Tool filtering (PROMPT-004, 006-007)
- Phase 3: Agent switching + compaction (PROMPT-005, 008-009)
- Phase 4: Polish (PROMPT-010-015)

> Principle: **ADD NOT SUBTRACT** (OpenCode ∪ RiceCoder feature union)

## Summary

| Metric | Value |
|--------|-------|
| **Total Gaps** | ~15 (estimated) |
| **Critical** | 5 |
| **High** | 6 |
| **Medium** | 4 |
| **Status** | PARTIAL AUDIT - needs completion |

---

## Scope & Sources

### OpenCode (source-of-truth)
- `projects/opencode/packages/opencode/src/session/system.ts` - System prompt selection
- `projects/opencode/packages/opencode/src/session/prompt.ts` - Session loop, tool resolution
- `projects/opencode/packages/opencode/src/session/prompt/*.txt` - Provider templates

### RiceCoder (target)
- `projects/ricecoder/crates/ricecoder-sessions/src/context.rs` - ContextManager

---

## OpenCode: Prompt System — Observed Behavior

### System Prompt Assembly (`system.ts`)
1. **`SystemPrompt.environment()`**: Environment info + git tree
2. **`SystemPrompt.custom()`**: Loads custom instructions from:
   - `AGENTS.md` files (findUp pattern)
   - `CLAUDE.md` / `CONTEXT.md` files
   - Configured instruction paths via glob
3. **`SystemPrompt.provider()`**: Provider/model-specific template selection
   - Example: `gpt-5` → `codex.txt`

### Prompt Building (`prompt.ts`)
1. **Tool Filtering**: 
   - Merged agent tool config + registry-enabled tools
   - Per-message overrides
   - Gated by `Wildcard.all(...)`
   - Tools wrapped with plugin hooks
   - Schema transformation
   - MCP tools integrated similarly

2. **Agent Switching**:
   - Pending `subtask` parts invoke `TaskTool`
   - Creates assistant tool-part
   - Adds synthetic follow-up user message (avoids reasoning-model errors)

3. **Prompt Templates** (found in `prompt/` directory):
   - `copilot-gpt-5.txt`
   - `gemini.txt`
   - `qwen.txt`
   - `polaris.txt`
   - `plan.txt`
   - And others...

---

## RiceCoder: Prompt System — Observed Behavior

### ContextManager (`context.rs`)
- Manages session context state only:
  - Provider/model/mode
  - File list
  - Project path
  - Isolation/persistence helpers

### Missing Components
- **No prompt construction logic**
- **No tool gating/filtering**
- **No agent switching**
- **No compaction**
- **No reminders**
- **No system-instruction aggregation**

---

## Gap Analysis (Preliminary)

### PROMPT-001 (Critical) — No system prompt assembly
- **OpenCode**: `SystemPrompt.environment()` + `SystemPrompt.custom()` + `SystemPrompt.provider()`
- **RiceCoder**: No equivalent
- **Fix**: Implement system prompt builder with environment, custom instructions, and provider templates

### PROMPT-002 (Critical) — No custom instruction loading
- **OpenCode**: Loads AGENTS.md, CLAUDE.md, CONTEXT.md via findUp + glob
- **RiceCoder**: No instruction file discovery
- **Fix**: Implement instruction file discovery with findUp pattern

### PROMPT-003 (Critical) — No provider-specific templates
- **OpenCode**: Template selection based on provider/model
- **RiceCoder**: No template system
- **Fix**: Add prompt template files and selection logic

### PROMPT-004 (Critical) — No tool filtering/gating
- **OpenCode**: Wildcard matching, agent config, per-message overrides
- **RiceCoder**: No tool filtering
- **Fix**: Implement tool filter with wildcard support

### PROMPT-005 (Critical) — No agent switching mechanism
- **OpenCode**: Subtask parts → TaskTool → synthetic user message
- **RiceCoder**: No agent switching
- **Fix**: Implement agent/subtask switching flow

### PROMPT-006 (High) — No tool schema transformation
- **OpenCode**: Plugin hooks + schema transforms
- **RiceCoder**: No transforms
- **Fix**: Add tool schema transformation layer

### PROMPT-007 (High) — No MCP tool integration in prompts
- **OpenCode**: MCP tools integrated with same filtering
- **RiceCoder**: MCP exists but not in prompt layer
- **Fix**: Wire MCP tools through prompt builder

### PROMPT-008 (High) — No compaction/summarization
- **OpenCode**: Context window management with summarization
- **RiceCoder**: No compaction
- **Fix**: Add message compaction for context limits

### PROMPT-009 (High) — No reminder injection
- **OpenCode**: Injects reminders mid-conversation
- **RiceCoder**: No reminders
- **Fix**: Add reminder system

### PROMPT-010 (High) — No git tree in environment
- **OpenCode**: Includes git status/tree in system prompt
- **RiceCoder**: No git integration in prompts
- **Fix**: Add git tree to environment section

### PROMPT-011 (High) — No plugin hooks for prompt modification
- **OpenCode**: Plugin system can modify prompts
- **RiceCoder**: No plugin hooks
- **Fix**: Add extension points

### PROMPT-012 (Medium) — No environment info in system prompt
- **OpenCode**: OS, working directory, date/time
- **RiceCoder**: Limited context info
- **Fix**: Add environment section

### PROMPT-013 (Medium) — Context isolation differences
- **OpenCode**: Subtask sessions may have different tool sets
- **RiceCoder**: Single context model
- **Fix**: Support context isolation per subtask

### PROMPT-014 (Medium) — No user message synthesis
- **OpenCode**: Creates synthetic messages for reasoning models
- **RiceCoder**: No synthesis
- **Fix**: Add synthetic message generation

### PROMPT-015 (Medium) — Template file management
- **OpenCode**: Embedded .txt templates
- **RiceCoder**: No templates
- **Fix**: Add template file system

---

## RiceCoder-Only Features (KEEP)

- `ContextManager` isolation helpers
- File list management
- Persistence mechanisms

---

## Implementation Priority

1. **PROMPT-001** - System prompt assembly (foundation)
2. **PROMPT-002** - Custom instruction loading (AGENTS.md etc)
3. **PROMPT-004** - Tool filtering (core functionality)
4. **PROMPT-005** - Agent switching (subtask support)
5. **PROMPT-003** - Provider templates
6. **PROMPT-008** - Compaction (context limits)
7. **PROMPT-006** - Schema transformation
8. **PROMPT-007** - MCP integration
9. **PROMPT-009** - Reminders
10. **PROMPT-010** - Git tree

---

## Notes

This audit is **PARTIAL**. Additional investigation needed:
- Complete reading of `prompt.ts` (createUserMessage, reminders, encoding)
- Search for additional RiceCoder prompt-related code
- Verify all template files in OpenCode
