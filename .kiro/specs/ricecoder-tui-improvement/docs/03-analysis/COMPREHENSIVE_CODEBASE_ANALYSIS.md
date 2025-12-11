# OpenCode Comprehensive Codebase Analysis

**Date**: December 10, 2025
**Status**: In Progress - Session 1
**Files Analyzed**: 10+
**Total OpenCode Files**: 100+

---

## Part 1: File Operations Tools

### read.ts - File Reading Tool

**Purpose**: Read files with line-based access, binary detection, and permission checking

**Key Features**:
1. **Line-based Reading**
   - Offset parameter (0-based line number)
   - Limit parameter (default 2000 lines)
   - Line number display with padding
   - Truncation for long lines (MAX_LINE_LENGTH = 2000)

2. **Binary File Detection**
   - Extension-based detection (zip, exe, dll, etc.)
   - Content-based detection (null bytes, non-printable chars)
   - Threshold: >30% non-printable = binary

3. **Special File Handling**
   - Images: Base64 encoding + MIME type
   - PDFs: Base64 encoding + MIME type
   - .env files: Blocked from reading
   - .env.sample: Allowed

4. **Permission Checking**
   - External directory detection
   - Permission-based access control
   - Agent-specific permissions

5. **File Not Found Handling**
   - Fuzzy matching suggestions
   - Shows up to 3 similar filenames

**Rust Implementation**:
```rust
pub struct ReadTool {
    default_limit: usize,
    max_line_length: usize,
}

impl ReadTool {
    pub async fn execute(
        &self,
        params: ReadParams,
        ctx: ToolContext,
    ) -> Result<ToolOutput> {
        // 1. Resolve file path
        // 2. Check permissions
        // 3. Detect binary
        // 4. Handle special files (images, PDFs)
        // 5. Read lines with offset/limit
        // 6. Format output with line numbers
        // 7. Add metadata about file size
    }
    
    async fn is_binary_file(&self, path: &str) -> Result<bool> {
        // Extension-based check
        // Content-based check (null bytes, non-printable)
        // Threshold: >30% non-printable
    }
}
```

**Integration**: ricecoder-tools/src/read.rs

---

### write.ts - File Writing Tool

**Purpose**: Write content to files with diff generation and LSP integration

**Key Features**:
1. **File Writing**
   - Create new files
   - Overwrite existing files
   - Atomic writes

2. **Diff Generation**
   - Before/after comparison
   - Line-based diff
   - Addition/deletion counting

3. **LSP Integration**
   - Touch file for LSP
   - Trigger diagnostics
   - File time tracking

4. **Permission Checking**
   - External directory detection
   - Agent-specific permissions

**Rust Implementation**:
```rust
pub struct WriteTool;

impl WriteTool {
    pub async fn execute(
        &self,
        params: WriteParams,
        ctx: ToolContext,
    ) -> Result<ToolOutput> {
        // 1. Check permissions
        // 2. Read existing content (if exists)
        // 3. Write new content
        // 4. Generate diff
        // 5. Trigger LSP
        // 6. Return metadata
    }
}
```

**Integration**: ricecoder-tools/src/write.rs

---

## Part 2: Message Processing Pipeline

### processor.ts - Stream Processing

**Key Algorithms**:

1. **Event Stream Processing**
   - Handles multiple event types
   - Manages state across events
   - Tracks tool calls by ID

2. **Tool Call Lifecycle**
   - tool-input-start: Create tool part
   - tool-input-delta: Update input
   - tool-input-end: Finalize input
   - tool-call: Execute tool

3. **Reasoning Support**
   - reasoning-start: Create reasoning part
   - reasoning-delta: Update reasoning
   - reasoning-end: Finalize reasoning

4. **Doom Loop Detection**
   - Threshold: 3 consecutive tool calls
   - Prevents infinite loops
   - Breaks out when detected

**Rust Implementation**:
```rust
pub struct MessageProcessor {
    session_id: String,
    model: Arc<Model>,
}

impl MessageProcessor {
    pub async fn process_stream(
        &self,
        stream: impl Stream<Item = StreamEvent>,
    ) -> Result<ProcessedMessage> {
        let mut toolcalls = HashMap::new();
        let mut current_text = String::new();
        let mut reasoning_map = HashMap::new();
        
        for event in stream {
            match event {
                StreamEvent::ToolCall { tool_call_id, tool_name, input } => {
                    self.handle_tool_call(&tool_call_id, &tool_name, input).await?;
                }
                StreamEvent::TextDelta { delta } => {
                    current_text.push_str(&delta);
                }
                // ... other events
            }
        }
        
        Ok(ProcessedMessage { /* ... */ })
    }
}
```

**Integration**: ricecoder-session/src/processor.rs

---

## Part 3: Tool System Architecture

### Tool Registry Pattern

**Key Components**:

1. **Tool Interface**
   ```rust
   pub trait Tool: Send + Sync {
       async fn execute(
           &self,
           args: Value,
           ctx: ToolContext,
       ) -> Result<ToolOutput>;
   }
   ```

2. **Tool Registry**
   ```rust
   pub struct ToolRegistry {
       tools: HashMap<String, Arc<dyn Tool>>,
   }
   ```

3. **Tool Execution**
   - Sequential execution
   - Parallel execution support
   - Error handling and recovery

**Integration**: ricecoder-tools/src/registry.rs

---

## Part 4: Permission System

### Permission Model

**Levels**:
- Allow: Always allow
- Deny: Always deny
- Ask: Ask user for permission

**Scope**:
- File editing
- Bash commands
- Web fetching
- External directories

**Agent-Specific**:
- Build: Full access
- Plan: Read-only + ask for bash
- General: Full access

**Rust Implementation**:
```rust
pub enum Permission {
    Allow,
    Deny,
    Ask,
}

pub struct AgentPermissions {
    pub edit: Permission,
    pub bash: HashMap<String, Permission>,
    pub webfetch: Permission,
    pub external_directory: Permission,
}
```

**Integration**: ricecoder-agents/src/permissions.rs

---

## Part 5: Token Management

### Token Counting

**Estimation**:
- Rough: ~4 characters per token
- Exact: Use model-specific tokenizer

**Tracking**:
- Input tokens
- Output tokens
- Cached tokens

**Overflow Detection**:
```
Usable Context = Context Limit - Output Reserve
Overflow = Total Tokens > Usable Context
```

**Rust Implementation**:
```rust
pub struct TokenCounter {
    input: usize,
    output: usize,
    cached: usize,
}

impl TokenCounter {
    pub fn total(&self) -> usize {
        self.input + self.output + self.cached
    }
    
    pub fn is_overflow(&self, model: &Model) -> bool {
        let usable = model.context_limit - model.output_limit;
        self.total() > usable
    }
}
```

**Integration**: ricecoder-tokens/src/counter.rs

---

## Part 6: Agent System

### Agent Types

1. **Build Agent**
   - Full file access
   - Full bash access
   - Full tool access

2. **Plan Agent**
   - Read-only file access
   - Ask for bash access
   - Full tool access (read-only)

3. **General Agent**
   - Full access
   - Used for complex tasks

**Rust Implementation**:
```rust
pub enum Agent {
    Build,
    Plan,
    General,
}

impl Agent {
    pub fn permissions(&self) -> AgentPermissions {
        match self {
            Agent::Build => AgentPermissions {
                edit: Permission::Allow,
                bash: Permission::Allow,
                webfetch: Permission::Allow,
            },
            Agent::Plan => AgentPermissions {
                edit: Permission::Deny,
                bash: Permission::Ask,
                webfetch: Permission::Allow,
            },
            Agent::General => AgentPermissions {
                edit: Permission::Allow,
                bash: Permission::Allow,
                webfetch: Permission::Allow,
            },
        }
    }
}
```

**Integration**: ricecoder-agents/src/agent.rs

---

## Part 7: Provider System

### Model Management

**Model Structure**:
```rust
pub struct Model {
    pub id: String,
    pub provider_id: String,
    pub name: String,
    pub capabilities: ModelCapabilities,
    pub limits: ModelLimits,
}

pub struct ModelCapabilities {
    pub tool_call: bool,
    pub vision: bool,
    pub reasoning: bool,
}

pub struct ModelLimits {
    pub context: usize,
    pub output: usize,
}
```

**Provider Support**:
- OpenAI
- Anthropic
- Google
- Local models

**Integration**: ricecoder-providers/src/models.rs

---

## Part 8: File Operations

### File Watching

**Features**:
- Watch for file changes
- Ignore patterns (.gitignore)
- File time tracking
- Change notifications

**Rust Implementation**:
```rust
pub struct FileWatcher {
    watcher: notify::Watcher,
    ignore_rules: IgnoreRules,
}

impl FileWatcher {
    pub async fn watch(&self, path: &str) -> Result<()> {
        // Watch for changes
        // Apply ignore rules
        // Notify on changes
    }
}
```

**Integration**: ricecoder-files/src/watcher.rs

---

## Part 9: LSP Integration

### LSP Client

**Features**:
- Language detection
- Diagnostics retrieval
- Hover information
- Code completion

**Rust Implementation**:
```rust
pub struct LspClient {
    servers: HashMap<String, LspServer>,
}

impl LspClient {
    pub async fn get_diagnostics(&self, file: &str) -> Result<Vec<Diagnostic>> {
        // Get diagnostics from LSP
    }
    
    pub async fn get_hover(&self, file: &str, line: u32, col: u32) -> Result<Option<Hover>> {
        // Get hover information
    }
}
```

**Integration**: ricecoder-lsp/src/client.rs

---

## Part 10: Configuration System

### Configuration Management

**Features**:
- YAML/TOML configuration
- Environment variable override
- CLI flag override
- Configuration validation

**Rust Implementation**:
```rust
pub struct Config {
    pub session: SessionConfig,
    pub tools: ToolsConfig,
    pub agents: AgentsConfig,
}

impl Config {
    pub async fn load(path: &str) -> Result<Self> {
        // Load from file
        // Apply overrides
        // Validate
    }
}
```

**Integration**: ricecoder-config/src/config.rs

---

## Summary of Key Patterns

1. **Tool Pattern**: Trait-based, registry-managed
2. **Permission Pattern**: Wildcard-based, agent-specific
3. **Stream Pattern**: Async stream processing
4. **Agent Pattern**: Role-based with capabilities
5. **Token Pattern**: Counting + overflow detection
6. **File Pattern**: Line-based with binary detection
7. **LSP Pattern**: Client-based with language detection

---

## Remaining Files to Analyze

**Priority 1** (Critical):
- [ ] message.ts (complete)
- [ ] agent.ts (complete)
- [ ] models.ts (complete)
- [ ] write.ts (complete)
- [ ] provider.ts (complete)

**Priority 2** (Important):
- [ ] lsp/client.ts
- [ ] lsp/server.ts
- [ ] file/watcher.ts
- [ ] file/ignore.ts
- [ ] session/summary.ts
- [ ] session/revert.ts

**Priority 3** (Supporting):
- [ ] All CLI commands (19 files)
- [ ] All TUI components (20+ files)
- [ ] All utilities (15 files)

---

*Analysis in progress - Session 1*
*Next: Continue with Priority 1 files*
