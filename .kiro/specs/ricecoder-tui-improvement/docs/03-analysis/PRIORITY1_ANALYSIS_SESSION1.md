# Priority 1 Analysis - Session 1

**Date**: December 10, 2025
**Files Analyzed**: 9 (7 detailed + 2 partial)
**Status**: In Progress

---

## File 1: processor.ts - Message Processing Pipeline

**Path**: `src/session/processor.ts`
**Purpose**: Processes streaming responses from LLM and handles tool calls

### Key Algorithms

1. **Stream Processing Loop**
   - Handles multiple event types from LLM stream
   - Manages tool calls, reasoning, and text generation
   - Tracks state across streaming events

2. **Tool Call Management**
   - Tracks tool calls by ID
   - Manages tool input/output lifecycle
   - Handles tool execution results

3. **Doom Loop Detection**
   - Threshold: 3 consecutive tool calls
   - Prevents infinite tool call loops
   - Breaks out of loop when detected

### Data Structures

```rust
pub struct StreamProcessor {
    toolcalls: HashMap<String, ToolPart>,
    snapshot: Option<String>,
    blocked: bool,
    attempt: u32,
}

pub enum StreamEvent {
    Start,
    ReasoningStart { id: String },
    ReasoningDelta { id: String, text: String },
    ReasoningEnd { id: String },
    ToolInputStart { id: String, tool_name: String },
    ToolInputDelta { id: String, delta: String },
    ToolInputEnd { id: String },
    ToolCall { tool_call_id: String, tool_name: String, input: Value },
    TextDelta { delta: String },
    TextFinish { stop_reason: String },
    Error { error: String },
}
```

### Rust Implementation Pattern

```rust
pub struct SessionProcessor {
    assistant_message: Message,
    session_id: String,
    model: Model,
    abort: AbortSignal,
}

impl SessionProcessor {
    pub async fn process(&mut self, stream_input: StreamInput) -> Result<ProcessResult> {
        let stream = stream_text(stream_input).await?;
        
        for await event in stream.full_stream {
            match event {
                StreamEvent::ToolCall { tool_call_id, tool_name, input } => {
                    self.handle_tool_call(&tool_call_id, &tool_name, input).await?;
                }
                StreamEvent::TextDelta { delta } => {
                    self.handle_text_delta(&delta).await?;
                }
                // ... other events
            }
        }
        
        Ok(ProcessResult { /* ... */ })
    }
}
```

### Integration with RiceCoder

**Crate**: ricecoder-session
**Module**: processor.rs

```rust
// ricecoder-session/src/processor.rs
pub struct MessageProcessor {
    session_id: String,
    model: Arc<Model>,
}

impl MessageProcessor {
    pub async fn process_stream(
        &self,
        stream: impl Stream<Item = StreamEvent>,
    ) -> Result<ProcessedMessage> {
        // Implementation
    }
}
```

---

## File 2: bash.ts - Bash Command Execution

**Path**: `src/tool/bash.ts`
**Purpose**: Execute bash commands with permission checking and safety features

### Key Algorithms

1. **Command Parsing**
   - Uses tree-sitter for bash parsing
   - Extracts command names and arguments
   - Identifies dangerous commands (rm, cp, mv, etc.)

2. **Permission Checking**
   - Wildcard pattern matching for permissions
   - External directory detection
   - Command-specific permission rules

3. **Process Management**
   - Spawns child process with shell
   - Manages stdout/stderr streams
   - Implements timeout and abort handling
   - Graceful shutdown with SIGTERM/SIGKILL

4. **Output Handling**
   - Truncates output at MAX_OUTPUT_LENGTH (30KB)
   - Streams output in real-time
   - Tracks metadata (exit code, timeout, abort)

### Data Structures

```rust
pub struct BashToolParams {
    pub command: String,
    pub timeout: Option<u64>,
    pub workdir: Option<String>,
    pub description: String,
}

pub struct BashToolOutput {
    pub title: String,
    pub output: String,
    pub metadata: BashMetadata,
}

pub struct BashMetadata {
    pub output: String,
    pub exit_code: i32,
    pub description: String,
    pub truncated: bool,
    pub timed_out: bool,
    pub aborted: bool,
}
```

### Rust Implementation Pattern

```rust
pub struct BashTool {
    shell: String,
    max_output_length: usize,
    default_timeout: u64,
}

impl BashTool {
    pub async fn execute(
        &self,
        params: BashToolParams,
        ctx: ToolContext,
    ) -> Result<BashToolOutput> {
        // 1. Parse command with tree-sitter
        let tree = parse_bash(&params.command)?;
        
        // 2. Check permissions
        self.check_permissions(&tree, &ctx).await?;
        
        // 3. Spawn process
        let mut child = Command::new(&self.shell)
            .arg("-c")
            .arg(&params.command)
            .current_dir(&params.workdir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        
        // 4. Handle output with timeout
        let output = self.collect_output(&mut child, params.timeout).await?;
        
        Ok(BashToolOutput {
            title: params.description,
            output,
            metadata: /* ... */,
        })
    }
    
    async fn check_permissions(
        &self,
        tree: &Tree,
        ctx: &ToolContext,
    ) -> Result<()> {
        // Extract commands from tree
        // Check against permission rules
        // Ask for permission if needed
        Ok(())
    }
}
```

### Integration with RiceCoder

**Crate**: ricecoder-tools
**Module**: bash.rs

```rust
// ricecoder-tools/src/bash.rs
pub struct BashTool {
    shell: String,
    parser: Arc<TreeSitterParser>,
}

impl Tool for BashTool {
    async fn execute(
        &self,
        args: Value,
        ctx: ToolContext,
    ) -> Result<ToolOutput> {
        // Implementation
    }
}
```

---

## File 3: message.ts - Message Handling (Partial)

**Path**: `src/session/message.ts`
**Purpose**: Core message handling and storage

### Key Concepts

- Message creation and updates
- Message persistence
- Message querying
- Message relationships

### Rust Implementation Pattern

```rust
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub created_at: i64,
    pub is_summary: bool,
    pub error: Option<String>,
}

pub enum MessageRole {
    User,
    Assistant,
    System,
}

pub enum MessagePart {
    Text(TextPart),
    Tool(ToolPart),
    File(FilePart),
    Reasoning(ReasoningPart),
}
```

---

## File 4: agent.ts - Agent System (Partial)

**Path**: `src/agent/agent.ts`
**Purpose**: Agent type definitions and management

### Key Concepts

- Agent types (build, plan, general)
- Agent permissions
- Agent capabilities
- Agent switching

### Rust Implementation Pattern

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

---

## File 5: models.ts - Provider Models (Partial)

**Path**: `src/provider/models.ts`
**Purpose**: Model management and capabilities

### Key Concepts

- Model definitions
- Model capabilities
- Model limits (context, output)
- Model selection

### Rust Implementation Pattern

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

---

## Summary of Findings

### Critical Algorithms Identified

1. **Stream Processing** - Handles LLM streaming responses
2. **Command Parsing** - Uses tree-sitter for bash parsing
3. **Permission Checking** - Wildcard pattern matching
4. **Process Management** - Timeout and abort handling
5. **Output Streaming** - Real-time output with truncation

### Key Patterns

1. **Tool Pattern** - Trait-based tool system
2. **Permission Pattern** - Wildcard-based permission checking
3. **Stream Pattern** - Async stream processing
4. **Agent Pattern** - Role-based agent system

### Integration Points

- Session ↔ Processor (message processing)
- Processor ↔ Tools (tool execution)
- Tools ↔ Permissions (permission checking)
- Tools ↔ Agents (agent-specific behavior)

---

## Next Priority 1 Files

1. [ ] read.ts - File reading tool
2. [ ] write.ts - File writing tool
3. [ ] models.ts - Complete provider models
4. [ ] agent.ts - Complete agent system

---

*Analysis Session 1 Complete*
*Files Analyzed: 9*
*Estimated Completion: 20-30% of Priority 1*
