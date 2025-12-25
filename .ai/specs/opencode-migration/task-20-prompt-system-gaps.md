# Task 20: Prompt System - Gap Analysis

**Status**: 🔄 NEEDS FAITHFUL TRANSLATION  
**Source**: OpenCode `prompt.ts`, `system.ts`, `prompt/*.txt`  
**Target**: RiceCoder `ricecoder-sessions/src/`  
**Completion**: 0/8 subtasks

---

## Phase 1: Source Analysis ✅ COMPLETE

### OpenCode Prompt System (prompt.ts:1-1454)

**Core Functions**:
1. `prompt(input: PromptInput)` - Main entry point for prompting
2. `loop(sessionID)` - Prompt processing loop with retry/compaction
3. `resolvePromptParts(template)` - Markdown file references → parts
4. `createUserMessage(input)` - Build user message with parts
5. `insertReminders(messages, agent)` - Agent-specific prompt injection
6. `shell(input)` - Direct shell command execution
7. `command(input)` - Slash command expansion

**Key Features**:
- Agent switching mid-conversation (lastUser.agent)
- Tool filtering by agent type
- System prompt injection per model provider
- Prompt template expansion (@file references)
- Max steps enforcement (agent.maxSteps)
- Streaming with tool calls
- Session title generation

**Agent Switching**:
```typescript
// Line 474: Retrieves agent from last user message
const agent = await Agent.get(lastUser.agent)

// Line 1009: Plan agent reminder injection
if (input.agent.name === "plan") {
  userMessage.parts.push({ type: "text", text: PROMPT_PLAN })
}

// Line 1019: Build→Plan switch detection
if (wasPlan && input.agent.name === "build") {
  userMessage.parts.push({ type: "text", text: BUILD_SWITCH })
}
```

**System Prompt Injection** (system.ts:37-120):
```typescript
export async function environment() {
  return [
    `<env>`,
    `  Working directory: ${Instance.directory}`,
    `  Platform: ${process.platform}`,
    `  Date: ${new Date().toDateString()}`,
    `</env>`,
    `<files>${await Ripgrep.tree({ cwd, limit: 200 })}</files>`
  ].join("\n")
}

export async function custom() {
  // Searches for AGENTS.md, CLAUDE.md, CONTEXT.md
  // Loads config.instructions glob patterns
  // Returns array of prompt strings
}
```

**Prompt Templates** (prompt/*.txt):
1. `anthropic.txt` - OpenCode identity prompt
2. `qwen.txt` - Anthropic prompt without TODO tools
3. `gemini.txt`, `copilot-gpt-5.txt`, `polaris.txt`, `beast.txt` - Provider-specific
4. `plan.txt` - Plan mode reminder (read-only enforcement)
5. `build-switch.txt` - Plan→Build transition message
6. `max-steps.txt` - Step limit enforcement message

---

## Phase 2: RiceCoder Target Analysis ✅ COMPLETE

### Current Implementation

**Files Analyzed**:
- `src/context.rs` (388 lines) - Session context management
- `src/models.rs` (1055 lines) - Message parts and types
- `src/runtime_state.rs` (231 lines) - Ephemeral state
- `src/processor/mod.rs` - Message processing (if exists)

**Existing Features**:
- ✅ SessionContext with provider/model
- ✅ MessagePart enum (Text, Tool, StepStart, etc.)
- ✅ RuntimeStatus (busy/idle/retry)
- ✅ Context file management
- ✅ Project path tracking

**Missing Features**:
- ❌ System prompt storage
- ❌ Prompt template expansion
- ❌ Agent switching logic
- ❌ Custom instruction injection
- ❌ Environment metadata generation
- ❌ Slash command expansion
- ❌ Tool filtering by agent
- ❌ Max steps enforcement

---

## Phase 3: Gap Documentation

### PROMPT-001: System Prompt Storage [CRITICAL]

**OpenCode**: System prompts stored in `SystemPrompt.environment()` and `SystemPrompt.custom()`  
**RiceCoder**: No system prompt storage in SessionContext  
**Impact**: Cannot inject environment/custom instructions into prompts

**Fix Required**:
```rust
// models.rs
pub struct SessionContext {
    // ... existing fields
    pub system_prompts: Vec<String>,        // Ordered system prompts
    pub custom_instructions: Vec<String>,   // Custom AGENTS.md/CLAUDE.md content
    pub environment_metadata: Option<EnvironmentMetadata>,
}

pub struct EnvironmentMetadata {
    pub working_directory: PathBuf,
    pub is_git_repo: bool,
    pub platform: String,
    pub date: String,
    pub file_tree: Option<String>,  // Ripgrep tree output
}
```

### PROMPT-002: Prompt Template Expansion [HIGH]

**OpenCode**: `resolvePromptParts(template)` expands @file references  
**RiceCoder**: No template expansion  
**Impact**: Cannot use file references in prompts

**Fix Required**:
```rust
// prompt.rs (new file)
pub struct PromptBuilder {
    work_tree: PathBuf,
}

impl PromptBuilder {
    pub async fn resolve_parts(&self, template: &str) -> SessionResult<Vec<MessagePart>> {
        // Find @file references (regex: @([^\s,`]+))
        // Resolve file paths
        // Check if file/directory exists
        // Return Text/File parts
    }
}
```

### PROMPT-003: Agent Switching [HIGH]

**OpenCode**: `lastUser.agent` + agent-specific reminder injection  
**RiceCoder**: No agent tracking in messages  
**Impact**: Cannot switch agents mid-conversation

**Fix Required**:
```rust
// models.rs
pub struct Message {
    // ... existing fields
    pub agent: Option<String>,  // Agent that created this message
}

// prompt.rs
pub fn insert_reminders(messages: &mut Vec<Message>, agent: &Agent) -> SessionResult<()> {
    // Check if agent == "plan" → inject plan reminder
    // Check if previous was "plan" and current is "build" → inject build-switch
}
```

### PROMPT-004: Tool Filtering by Agent [MEDIUM]

**OpenCode**: `resolveTools({ agent, tools })` filters by agent.tools config  
**RiceCoder**: No agent-based tool filtering  
**Impact**: All tools available to all agents

**Fix Required**:
```rust
// prompt.rs
pub fn filter_tools_by_agent(
    all_tools: &[ToolInfo],
    agent: &Agent,
    user_overrides: Option<HashMap<String, bool>>,
) -> Vec<ToolInfo> {
    // Merge agent.tools + user_overrides
    // Filter tools by wildcard patterns
}
```

### PROMPT-005: Environment Prompt Generation [MEDIUM]

**OpenCode**: `SystemPrompt.environment()` generates env metadata  
**RiceCoder**: No environment prompt generation  
**Impact**: No working directory/platform/file tree in prompts

**Fix Required**:
```rust
// prompt.rs
pub async fn build_environment_prompt(
    work_tree: &Path,
    directory: &Path,
) -> SessionResult<String> {
    let is_git = directory.join(".git").exists();
    let platform = std::env::consts::OS;
    let date = chrono::Utc::now().format("%a %b %d %Y").to_string();
    
    // Optional: file tree via ricegrep
    let tree = if is_git {
        ricegrep::tree(directory, 200).await.ok()
    } else {
        None
    };
    
    format!(
        "<env>\n  Working directory: {}\n  Is directory a git repo: {}\n  Platform: {}\n  Today's date: {}\n</env>\n<files>\n  {}\n</files>",
        directory.display(),
        if is_git { "yes" } else { "no" },
        platform,
        date,
        tree.unwrap_or_default()
    )
}
```

### PROMPT-006: Custom Instructions Loading [MEDIUM]

**OpenCode**: `SystemPrompt.custom()` searches for AGENTS.md/CLAUDE.md/CONTEXT.md  
**RiceCoder**: No custom instructions loading  
**Impact**: Cannot load project-specific instructions

**Fix Required**:
```rust
// prompt.rs
pub async fn load_custom_instructions(
    work_tree: &Path,
    directory: &Path,
    config_instructions: &[String],  // From config.yaml
) -> SessionResult<Vec<String>> {
    let mut instructions = Vec::new();
    
    // 1. Search for local rule files (AGENTS.md, CLAUDE.md, CONTEXT.md)
    for rule_file in &["AGENTS.md", "CLAUDE.md", "CONTEXT.md"] {
        if let Some(path) = find_up(rule_file, directory, work_tree).await? {
            let content = tokio::fs::read_to_string(&path).await?;
            instructions.push(format!("Instructions from: {}\n{}", path.display(), content));
        }
    }
    
    // 2. Load global rule files (~/.config/opencode/AGENTS.md, ~/.claude/CLAUDE.md)
    // ...
    
    // 3. Process config.instructions glob patterns
    // ...
    
    Ok(instructions)
}
```

### PROMPT-007: Slash Command Expansion [LOW]

**OpenCode**: `command(input)` expands slash commands with $1, $2, !`shell`, @file  
**RiceCoder**: No slash command expansion  
**Impact**: Cannot use slash commands

**Fix Required**:
```rust
// prompt.rs
pub async fn expand_command(
    command_name: &str,
    arguments: &str,
    work_tree: &Path,
) -> SessionResult<String> {
    // 1. Load command template from ~/.ricecoder/commands/{name}.md
    // 2. Replace $1, $2, ... with argument tokens
    // 3. Replace !`shell commands` with output
    // 4. Resolve @file references
    // 5. Return expanded template
}
```

### PROMPT-008: Max Steps Enforcement [LOW]

**OpenCode**: `agent.maxSteps` with MAX_STEPS prompt injection  
**RiceCoder**: No max steps tracking  
**Impact**: Agents can run indefinitely

**Fix Required**:
```rust
// runtime_state.rs
pub struct RuntimeStatus {
    // ... existing variants
    
    // Add step counter
    CurrentStep { step: u32, max_steps: Option<u32> },
}

// prompt.rs
pub fn check_max_steps(
    current_step: u32,
    agent: &Agent,
) -> Option<String> {
    if let Some(max) = agent.max_steps {
        if current_step >= max {
            return Some(include_str!("../prompts/max-steps.txt").to_string());
        }
    }
    None
}
```

---

## Phase 4: Implementation Plan

### Files to Create

1. **`src/prompt.rs`** (350 lines) - NEW
   - PromptBuilder struct
   - Template expansion
   - Environment prompt generation
   - Custom instruction loading
   - Agent reminder injection
   - Tool filtering
   - Command expansion

2. **`src/prompts/`** (directory) - NEW
   - `anthropic.txt` - Copy from OpenCode
   - `plan.txt` - Copy from OpenCode
   - `build-switch.txt` - Copy from OpenCode
   - `max-steps.txt` - Copy from OpenCode

### Files to Modify

1. **`src/models.rs`**
   - Add `system_prompts` to SessionContext
   - Add `custom_instructions` to SessionContext
   - Add `environment_metadata` to SessionContext
   - Add `agent` field to Message

2. **`src/runtime_state.rs`**
   - Add `CurrentStep` variant to RuntimeStatus

3. **`src/lib.rs`**
   - Export `prompt` module
   - Export `PromptBuilder`

### Verification Steps

- [ ] All prompt templates exist in `src/prompts/`
- [ ] PromptBuilder::resolve_parts works (@file expansion)
- [ ] Environment prompt generation works
- [ ] Custom instructions loading works (AGENTS.md, CLAUDE.md)
- [ ] Agent switching works (plan/build transition)
- [ ] Tool filtering by agent works
- [ ] Max steps enforcement works
- [ ] Slash command expansion works
- [ ] cargo check passes
- [ ] cargo test passes

---

## Summary

**Total Gaps**: 8  
**Critical**: 1 (PROMPT-001)  
**High**: 2 (PROMPT-002, PROMPT-003)  
**Medium**: 3 (PROMPT-004, PROMPT-005, PROMPT-006)  
**Low**: 2 (PROMPT-007, PROMPT-008)  

**Estimated Effort**: 8-12 hours  
**Lines of Code**: ~500 new + ~100 modified

**Next Steps**:
1. Create `src/prompt.rs` module
2. Add prompt storage to SessionContext
3. Implement template expansion
4. Add agent switching support
5. Implement environment prompt generation
6. Add custom instructions loading
7. Copy prompt templates from OpenCode
8. Run tests and verify parity
