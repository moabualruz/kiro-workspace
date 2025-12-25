# OpenCode → RiceCoder Migration — Design Document

## Overview

This design document maps every OpenCode source file to its RiceCoder equivalent, documenting the migration strategy for achieving full feature parity or better.

**Migration Philosophy**:
1. If RiceCoder has equivalent/better → Verify completeness, enhance if needed
2. If RiceCoder is partial → Complete the implementation
3. If RiceCoder is missing → Implement from scratch, following Rust/DDD patterns

---

## 0. Faithful Translation Methodology (MANDATORY FOR ALL TASKS)

**Every migration task MUST include these steps. No exceptions.**

### Step Template (Add to EVERY task)

```markdown
- [ ] N. Task Name
  - [ ] N.1 READ OpenCode source: `path/to/source.ts`
    - [ ] Document all functions
    - [ ] Document all parameters  
    - [ ] Document all error handling
    - [ ] Document all configuration options
  - [ ] N.2 READ Helix reference (if applicable): `path/to/reference.rs`
    - [ ] Document better patterns to ALSO support (ADD, don't replace)
    - [ ] Document different flows to ALSO support (ADD, don't replace)
  - [ ] N.3 READ RiceCoder target: `path/to/target.rs`
    - [ ] Compare function-by-function with source
    - [ ] Compare parameter-by-parameter
    - [ ] Compare error handling paths
  - [ ] N.4 DOCUMENT gaps (each gap = new subtask) — ADD NOT SUBTRACT
    - [ ] N.4.1 Gap: [missing OpenCode feature/parameter/error]
    - [ ] N.4.2 Gap: [missing Helix feature/pattern to ALSO support]
    - [ ] N.4.3 Gap: [different flow that needs BOTH supported]
    - [ ] ... (add all gaps as subtasks)
  - [ ] N.5 IMPLEMENT all gap subtasks
    - Rule: If OpenCode and Helix differ → support BOTH
    - Rule: Add parameters, don't remove existing ones
    - Rule: Add flows, don't replace existing ones
  - [ ] N.6 VERIFY translation
    - [ ] All OpenCode parameters work
    - [ ] All Helix parameters work (if applicable)
    - [ ] All existing RiceCoder parameters still work
    - [ ] All errors handled  
    - [ ] Output format compatible with ALL sources
    - [ ] Tests pass
```

### What "Faithful" Means

| Aspect | Requirement |
|--------|-------------|
| **Parameters** | ALL source parameters must exist in target (same names or documented aliases) |
| **Defaults** | ALL default values must match source |
| **Behavior** | ALL behaviors must match source (or documented as intentionally better) |
| **Errors** | ALL error cases must be handled |
| **Output** | Output format must be compatible |

### What "Or Better" Means (ADD NOT SUBTRACT)

If target has BETTER implementation:
1. Document WHY it's better
2. **Ensure source behavior is STILL supported** (backward compatible - NON-NEGOTIABLE)
3. Better = additional capability, not replacement of original
4. If sources have DIFFERENT flows → Support BOTH flows

**Examples:**
- OpenCode uses flow A, Helix uses flow B → Support BOTH A and B
- OpenCode has 3 parameters, Helix has 5 → Support ALL 5+ any RiceCoder extras
- OpenCode returns format X, Helix returns format Y → Support BOTH (or superset)

**Rule**: When in doubt, support MORE not less. Configuration > hard-coding.

**Grain Reference:** `.ai/control-sack/grains/faithful-translation-steering.md`

---

## 1. Tool Migration Architecture

### 1.1 OpenCode Tool Structure

```
tool/
├── tool.ts          # Base Tool definition
├── registry.ts      # Tool registration
├── bash.ts          # Shell execution
├── edit.ts          # File editing
├── write.ts         # File writing
├── read.ts          # File reading
├── grep.ts          # Regex search
├── glob.ts          # Pattern matching
├── ls.ts            # Directory listing
├── patch.ts         # Diff application
├── multiedit.ts     # Multiple edits
├── batch.ts         # Parallel execution
├── lsp.ts           # LSP operations
├── lsp-diagnostics.ts
├── lsp-hover.ts
├── webfetch.ts      # URL fetching
├── websearch.ts     # Web search
├── codesearch.ts    # Code search
├── todo.ts          # Task management
├── task.ts          # Background agents
├── skill.ts         # Custom skills
└── invalid.ts       # Invalid tool handler
```

### 1.2 RiceCoder Tool Mapping

| OpenCode | RiceCoder Location | Status | Action |
|----------|-------------------|--------|--------|
| tool.ts | ricecoder-tools/lib.rs | ✅ EXISTS | Verify API parity |
| registry.ts | ricecoder-mcp/registry.rs | ✅ EXISTS | Verify dynamic registration |
| bash.ts | ricecoder-execution/step_executor.rs | ⚠️ PARTIAL | Add timeout, workdir, env |
| edit.ts | ricecoder-tools/edit.rs | ✅ EXISTS | Verify replaceAll |
| write.ts | ricecoder-files/writer.rs | ✅ EXISTS | Verify overwrite handling |
| read.ts | ricecoder-tools/read.rs | ✅ EXISTS | Verify offset/limit |
| grep.ts | ricegrep | ✅ SUPERIOR | Use ricegrep capabilities |
| glob.ts | ricegrep | ✅ SUPERIOR | Use ricegrep capabilities |
| ls.ts | ricecoder-files/file_repository.rs | ⚠️ PARTIAL | Add ignore patterns |
| patch.ts | ricecoder-tools/patch.rs | ✅ EXISTS | Verify unified diff |
| multiedit.ts | ricecoder-tools/edit.rs | ❌ MISSING | Implement multi-file |
| batch.ts | ricecoder-mcp/tool_orchestration.rs | ⚠️ PARTIAL | Add parallel execution |
| lsp.ts | ricecoder-lsp/* | ✅ SUPERIOR | Extensive LSP support |
| lsp-diagnostics.ts | ricecoder-lsp/diagnostics/ | ✅ EXISTS | Verify output format |
| lsp-hover.ts | ricecoder-lsp/hover/ | ✅ EXISTS | Verify output format |
| webfetch.ts | ricecoder-tools/webfetch.rs | ✅ EXISTS | Verify content extraction |
| websearch.ts | ❌ MISSING | ❌ MISSING | **IMPLEMENT** |
| codesearch.ts | ricegrep/search/ | ✅ SUPERIOR | Semantic search |
| todo.ts | ricecoder-tools/todo.rs | ✅ EXISTS | Verify session integration |
| task.ts | ricecoder-agents/executor.rs | ⚠️ PARTIAL | Add background execution |
| skill.ts | ricecoder-workflows | ⚠️ PARTIAL | Add skill registration |
| invalid.ts | ricecoder-tools/error.rs | ✅ EXISTS | Error handling |

### 1.3 Tool Implementation Pattern

```rust
// ricecoder-tools/src/lib.rs - Base pattern
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> serde_json::Value;
    async fn execute(&self, params: ToolParams, ctx: ToolContext) -> Result<ToolResult, ToolError>;
}

// Tool registration in ricecoder-mcp
pub struct ToolRegistry {
    tools: HashMap<String, Arc<dyn Tool>>,
}
```

---

## 2. Session Migration Architecture

### 2.1 OpenCode Session Structure

```
session/
├── index.ts         # Session CRUD
├── processor.ts     # LLM response processing
├── llm.ts           # LLM streaming
├── message.ts       # Legacy messages
├── message-v2.ts    # New message parts
├── prompt.ts        # Prompt building
├── system.ts        # System prompts
├── compaction.ts    # Token compaction
├── summary.ts       # Session summarization
├── status.ts        # Session status
├── retry.ts         # Retry logic
├── revert.ts        # Undo/revert
└── todo.ts          # Task management
└── prompt/          # System prompt templates
    ├── copilot-gpt-5.txt
    ├── gemini.txt
    ├── qwen.txt
    └── ...
```

### 2.2 RiceCoder Session Mapping

| OpenCode | RiceCoder Location | Status | Action |
|----------|-------------------|--------|--------|
| index.ts | ricecoder-sessions/manager.rs | ✅ EXISTS | Verify CRUD completeness |
| processor.ts | ricecoder-sessions/session_manager.rs | ✅ EXISTS | Verify streaming |
| llm.ts | ricecoder-providers/* | ✅ EXISTS | Provider integration |
| message.ts | ricecoder-sessions/models.rs | ✅ EXISTS | Legacy support |
| message-v2.ts | ricecoder-sessions/models.rs | ⚠️ PARTIAL | Add all part types |
| prompt.ts | ricecoder-sessions/context.rs | ⚠️ PARTIAL | Add agent switching |
| system.ts | ricecoder-providers/providers/* | ⚠️ PARTIAL | Centralize prompts |
| compaction.ts | ricecoder-sessions/token_estimator.rs | ⚠️ PARTIAL | Add pruning logic |
| summary.ts | ricecoder-sessions/manager.rs | ⚠️ PARTIAL | Add diff computation |
| status.ts | ricecoder-sessions/models.rs | ✅ EXISTS | SessionStatus enum |
| retry.ts | ricecoder-providers/rate_limiter.rs | ✅ EXISTS | Backoff logic |
| revert.ts | ricecoder-sessions/history.rs | ⚠️ PARTIAL | Add snapshot support |
| todo.ts | ricecoder-tools/todo.rs | ⚠️ PARTIAL | Session integration |
| prompt/*.txt | ❌ MISSING | ❌ MISSING | **IMPLEMENT** |

### 2.3 Message Part Types

```rust
// ricecoder-sessions/src/models.rs
pub enum MessagePart {
    Text { content: String },
    ToolCall { id: String, name: String, arguments: Value },
    ToolResult { id: String, content: String, is_error: bool },
    File { path: PathBuf, content: String },
    Image { url: String, alt: Option<String> },
    Reasoning { content: String },
    Snapshot { id: String, files: Vec<PathBuf> },
    Patch { file: PathBuf, diff: String },
    Error { code: String, message: String },
}
```

---

## 3. Provider Migration Architecture

### 3.1 OpenCode Provider Structure

```
provider/
├── provider.ts      # Provider abstraction
├── transform.ts     # Message transforms
├── auth.ts          # Authentication
├── models.ts        # Model definitions
├── models-macro.ts  # Model macros
└── sdk/
    └── openai-compatible/
        └── src/
            ├── index.ts
            ├── openai-compatible-provider.ts
            └── responses/
                ├── tool/
                │   ├── web-search.ts
                │   ├── local-shell.ts
                │   └── ...
                └── ...
```

### 3.2 RiceCoder Provider Mapping

| OpenCode | RiceCoder Location | Status | Action |
|----------|-------------------|--------|--------|
| provider.ts | ricecoder-providers/lib.rs | ✅ EXISTS | Verify abstraction |
| transform.ts | ricecoder-providers/domain_adapter.rs | ✅ EXISTS | Message transforms |
| auth.ts | ricecoder-providers/api_key.rs | ✅ EXISTS | API key management |
| models.ts | ricecoder-providers/models/ | ✅ EXISTS | Model registry |
| models-macro.ts | N/A | N/A | Rust macros |
| sdk/* | ricecoder-providers/providers/* | ✅ SUPERIOR | Multi-provider SDK |

**Provider Implementations (ricecoder-providers/providers/):**
- ✅ anthropic.rs
- ✅ openai.rs
- ✅ google.rs
- ✅ azure_openai.rs
- ✅ ollama.rs
- ✅ cohere.rs
- ✅ together.rs
- ✅ replicate.rs

---

## 4. Infrastructure Migration Architecture

### 4.1 OpenCode Infrastructure

```
acp/                 # Agent Context Protocol
├── agent.ts
├── session.ts
└── types.ts

config/              # Configuration
├── config.ts
└── markdown.ts

file/                # File operations
├── index.ts
├── ignore.ts
├── ripgrep.ts
├── watcher.ts
└── time.ts

shell/               # Shell execution
└── shell.ts

snapshot/            # Snapshot system
└── index.ts

storage/             # Storage abstraction
└── storage.ts

share/               # Conversation sharing
├── share.ts
└── share-next.ts

skill/               # Custom skills
├── skill.ts
└── index.ts

pty/                 # Pseudo-terminal
└── index.ts
```

### 4.2 RiceCoder Infrastructure Mapping

| OpenCode | RiceCoder Location | Status | Action |
|----------|-------------------|--------|--------|
| acp/* | ❌ MISSING | ❌ MISSING | **IMPLEMENT** ACP crate |
| config/* | ricecoder-config/* | ✅ EXISTS | Verify completeness |
| file/index.ts | ricecoder-files/lib.rs | ✅ EXISTS | Entry point |
| file/ignore.ts | ricecoder-files/manager.rs | ⚠️ PARTIAL | Add gitignore compat |
| file/ripgrep.ts | ricegrep/* | ✅ SUPERIOR | Full ripgrep impl |
| file/watcher.ts | ricecoder-files/watcher.rs | ✅ EXISTS | File watching |
| file/time.ts | std::time | ✅ EXISTS | Rust stdlib |
| shell/shell.ts | ricecoder-execution/* | ⚠️ PARTIAL | Add shell abstraction |
| snapshot/* | ricecoder-files/backup.rs | ⚠️ PARTIAL | Add git worktree |
| storage/* | ricecoder-storage/* | ✅ EXISTS | Multiple backends |
| share/* | ricecoder-sessions/share.rs | ✅ EXISTS | Sharing support |
| skill/* | ricecoder-workflows/* | ⚠️ PARTIAL | Add skill registry |
| pty/* | ❌ MISSING | ❌ MISSING | **IMPLEMENT** PTY support |

---

## 5. Utility Migration Architecture

### 5.1 OpenCode Utilities

```
util/
├── log.ts           # Logging
├── keybind.ts       # Keybindings
├── filesystem.ts    # Path utilities
├── archive.ts       # ZIP extraction
├── wildcard.ts      # Pattern matching
├── token.ts         # Token counting
├── timeout.ts       # Timeouts
├── signal.ts        # Promise signals
├── scrap.ts         # Placeholder
├── rpc.ts           # RPC utilities
├── queue.ts         # Async queue
├── lock.ts          # Locks
├── locale.ts        # Formatting
├── lazy.ts          # Lazy init
├── iife.ts          # IIFE pattern
├── fn.ts            # Function validation
├── eventloop.ts     # Event loop
├── defer.ts         # Cleanup
├── context.ts       # Async context
└── color.ts         # Color utilities
```

### 5.2 RiceCoder Utility Mapping

| OpenCode | RiceCoder Location | Status | Action |
|----------|-------------------|--------|--------|
| log.ts | ricecoder-activity-log/logger.rs | ✅ SUPERIOR | Structured logging |
| keybind.ts | ricecoder-keybinds/* | ✅ SUPERIOR | Full keybind system |
| filesystem.ts | ricecoder-files/* | ✅ EXISTS | Path utilities |
| archive.ts | ❌ MISSING | ❌ MISSING | Add zip crate usage |
| wildcard.ts | glob crate | ✅ EXISTS | Use glob crate |
| token.ts | ricecoder-providers/token_counter.rs | ✅ SUPERIOR | Provider-specific |
| timeout.ts | tokio::time::timeout | ✅ EXISTS | Tokio timeout |
| signal.ts | tokio::sync::Notify | ✅ EXISTS | Tokio notify |
| scrap.ts | N/A | N/A | Not needed |
| rpc.ts | ricecoder-mcp/transport.rs | ✅ EXISTS | MCP transport |
| queue.ts | tokio::sync::mpsc | ✅ EXISTS | Channel-based |
| lock.ts | parking_lot::RwLock | ✅ EXISTS | Lock primitives |
| locale.ts | ricecoder-common | ⚠️ PARTIAL | Add formatting utils |
| lazy.ts | once_cell::Lazy | ✅ EXISTS | Lazy static |
| iife.ts | N/A | N/A | Not needed in Rust |
| fn.ts | N/A | N/A | Trait-based validation |
| eventloop.ts | tokio runtime | ✅ EXISTS | Async runtime |
| defer.ts | Drop trait | ✅ EXISTS | RAII cleanup |
| context.ts | ricecoder-sessions/context.rs | ✅ EXISTS | Context management |
| color.ts | ricecoder-tui/style.rs | ✅ EXISTS | Theme system |

---

## 6. TUI Migration Architecture (RATATUI-FIRST)

### 6.1 TUI Strategy

**RATATUI IS PRIMARY. Helix is secondary reference.**

RiceCoder uses **ratatui** as the core TUI framework. OpenCode's Ink-based TUI is NOT migrated.

**Research Requirements (BEFORE implementing):**
1. Use Context7: `context7_get-library-docs("/ratatui/ratatui", topic="widgets")`
2. Use librarian agent for ecosystem crate research
3. Search grep.app for ratatui usage patterns

**Primary References (in order):**
1. ratatui official documentation (via Context7)
2. ratatui ecosystem crates (via librarian)
3. `projects/helix/helix-term/src/ui/` (secondary patterns)

### 6.2 Ratatui Ecosystem Crates (USE THESE)

| Crate | Purpose | Use For |
|-------|---------|---------|
| `ratatui` | Core TUI framework | ALL widgets, layout, styling |
| `ratatui-textarea` | Multi-line text input | InputArea - has vim mode! |
| `tui-input` | Single-line input | Simple prompts |
| `tui-tree-widget` | Tree view | File picker, collapsible sections |
| `tui-scrollview` | Scrollable content | Long tool outputs |
| `tui-popup` | Popup dialogs | Help, confirmations |
| `ratatui-image` | Image display | Inline images |
| `syntect` | Syntax highlighting | Code display |
| `tui-logger` | Log widget | Debug output |

### 6.3 Ratatui Built-in Widgets (DO NOT REIMPLEMENT)

- `Paragraph` - Text display with wrapping, styling
- `List` - Selectable lists
- `Table` - Tabular data
- `Tabs` - Tab navigation
- `Block` - Borders, titles
- `Gauge` - Progress bars
- `Sparkline` - Mini charts
- `BarChart` - Bar charts
- `Canvas` - Custom drawing
- `Clear` - Clear areas

### 6.4 TUI Components Mapping

| Component | RiceCoder Location | Ratatui Crate | Status |
|-----------|-------------------|---------------|--------|
| ChatWidget | ricecoder-tui/components/messaging.rs | `Paragraph` | ⚠️ PARTIAL |
| InputArea | ricecoder-tui/components/input_area.rs | `ratatui-textarea` | ❌ MISSING |
| ToolOutput | ricecoder-tui/components/tool_output.rs | `tui-tree-widget` | ⚠️ PARTIAL |
| StatusBar | ricecoder-tui/status_bar.rs | `Paragraph` + `Block` | ✅ EXISTS |
| DiffWidget | ricecoder-tui/diff.rs | `Paragraph` | ⚠️ PARTIAL |
| HelpDialog | ricecoder-tui/components/dialog.rs | `Paragraph` + `Block` | ⚠️ PARTIAL |
| FilePicker | ricecoder-tui/file_picker.rs | `tui-tree-widget` | ✅ EXISTS |
| CommandPalette | ricecoder-tui/command_palette.rs | `tui-input` | ✅ EXISTS |

---

## 7. Protocol Implementation

### 7.1 ACP (Agent Context Protocol)

**Required for Zed/VS Code integration**

```rust
// New crate: ricecoder-acp
pub struct AcpServer {
    transport: StdioTransport,
    session_manager: SessionManager,
}

impl AcpServer {
    pub async fn handle_message(&self, msg: AcpMessage) -> Result<AcpResponse>;
}

pub enum AcpMessage {
    CreateSession { id: String },
    SendMessage { session_id: String, content: String },
    CancelRequest { request_id: String },
}
```

### 7.2 PTY (Pseudo-Terminal)

```rust
// New module: ricecoder-execution/pty.rs
pub struct PtyHandle {
    master: PtyMaster,
    child: Child,
}

impl PtyHandle {
    pub fn spawn(cmd: &str, args: &[&str]) -> Result<Self>;
    pub async fn read(&self) -> Result<Bytes>;
    pub async fn write(&self, data: &[u8]) -> Result<()>;
    pub fn resize(&self, rows: u16, cols: u16) -> Result<()>;
}
```

---

## 8. Error Handling Strategy

All migrations follow unified error handling:

```rust
// ricecoder-common/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error("Tool execution failed: {0}")]
    ToolExecution(String),
    #[error("Session error: {0}")]
    Session(String),
    #[error("Provider error: {0}")]
    Provider(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

---

## 9. Testing Strategy

### Unit Tests
- Each migrated feature has corresponding tests
- Property-based testing for complex logic
- Mock providers for LLM testing

### Integration Tests
- End-to-end tool execution
- Session lifecycle testing
- Provider switching tests

### Compatibility Tests
- Verify OpenCode behavior matches RiceCoder
- Regression tests from OpenCode test suite

---

## 10. Migration Priorities

### Phase 1: Core Tools (HIGH)
1. bash.ts → Complete execution module
2. websearch.ts → New implementation
3. multiedit.ts → Multi-file editing

### Phase 2: Session System (HIGH)
1. prompt.ts → Prompt builder
2. compaction.ts → Token pruning
3. System prompt templates

### Phase 3: Infrastructure (MEDIUM)
1. ACP implementation
2. PTY support
3. Skill system

### Phase 4: TUI Completion (MEDIUM)
1. InputArea component
2. Component trait wiring
3. Helix pattern adoption

### Phase 5: Utilities & Polish (LOW)
1. Archive support
2. Locale formatting
3. Documentation

---

## 11. SOLID Principles Architecture

All migrated code MUST follow SOLID principles. Reference grains for patterns.

### 11.1 SRP (Single Responsibility Principle)

**Grain**: `.ai/control-sack/grains/architecture-god-object-refactoring.md`

```rust
// BAD: Multiple responsibilities
struct ToolExecutor {
    fn execute_bash(&self) { ... }
    fn execute_edit(&self) { ... }
    fn log_result(&self) { ... }
    fn persist_history(&self) { ... }
}

// GOOD: Single responsibility each
struct BashTool { ... }
struct EditTool { ... }
struct ResultLogger { ... }
struct HistoryPersister { ... }
```

### 11.2 ISP (Interface Segregation Principle)

**Grain**: `.ai/control-sack/grains/architecture-interface-segregation.md`

```rust
// BAD: Fat trait
trait Tool {
    fn execute(&self);
    fn validate(&self);
    fn format_result(&self);
    fn log(&self);
    fn persist(&self);
    fn cancel(&self);
    fn retry(&self);
    fn timeout(&self);
}

// GOOD: Segregated traits
trait Executable { fn execute(&self); }
trait Validatable { fn validate(&self); }
trait Cancellable { fn cancel(&self); }
trait Retryable { fn retry(&self); }
```

### 11.3 DIP (Dependency Inversion Principle)

**Grain**: `.ai/control-sack/grains/rust-di-factory-pattern.md`

```rust
// BAD: Depends on concrete
struct SessionManager {
    storage: SqliteStorage,  // Concrete!
}

// GOOD: Depends on abstraction
struct SessionManager<S: Storage> {
    storage: S,  // Trait bound
}
```

---

## 12. DDD Architecture

All domain logic MUST follow DDD patterns. Reference grains for implementation.

### 12.1 Rich Domain Models

**Grain**: `.ai/control-sack/grains/architecture-domain-model-enrichment.md`

```rust
// BAD: Anemic model
struct Session {
    pub id: String,
    pub messages: Vec<Message>,
    pub status: Status,
}

// GOOD: Rich model with behavior
struct Session {
    id: SessionId,  // Value object
    messages: Vec<Message>,
    status: Status,
}

impl Session {
    pub fn add_message(&mut self, msg: Message) -> Result<(), SessionError> {
        self.validate_can_add()?;
        self.messages.push(msg);
        self.update_status();
        Ok(())
    }
    
    pub fn compact(&mut self, max_tokens: usize) -> CompactionResult {
        // Business logic here, not in service
    }
}
```

### 12.2 Layer Separation

```
ricecoder-domain/       # Domain layer
├── entities/           # Entities with identity
├── value_objects/      # Immutable values
├── events/             # Domain events
└── errors/             # Domain errors

ricecoder-application/  # Application layer
├── use_cases/          # Orchestration
├── ports/              # Interfaces
└── dtos/               # Data transfer

ricecoder-infrastructure/  # Infrastructure layer
├── persistence/        # Database
├── http/               # API clients
└── filesystem/         # File I/O
```

---

## 13. Architectural Compliance (ARCH CHECK)

### 13.1 Crate Responsibility Matrix

**EVERY task MUST verify code placement against this matrix:**

| Crate | Layer | Responsibility | Contains | Must NOT Contain |
|-------|-------|---------------|----------|------------------|
| `ricecoder-tools` | Application | Tool logic & execution | Tool impls, I/O types, validation | Protocol, transport |
| `ricecoder-mcp` | Infrastructure | MCP protocol ONLY | JSON-RPC, stdio, transport | Tool logic, business rules |
| `ricecoder-files` | Infrastructure | File I/O | Read/write/watch, paths | Tool definitions |
| `ricecoder-execution` | Infrastructure | Command execution | Bash, PTY, shell | Tool implementations |
| `ricecoder-sessions` | Domain | Session management | Entities, history, state | File I/O, HTTP |
| `ricecoder-providers` | Infrastructure | LLM providers | API clients, streaming | Session logic |
| `ricegrep` | Domain+Infra | Search capabilities | Algorithms, indexing, CLI | MCP protocol |
| `ricecoder-common` | Shared | Common utilities | Error types, formatting | Business logic |

### 13.2 ARCH CHECK Template (Add to Every Task)

```markdown
### ARCH CHECK
- [ ] **Pre-Implementation**: Target crate matches responsibility matrix
- [ ] **Layer Correct**: Code is in correct DDD layer (Domain/Application/Infrastructure)
- [ ] **No Violations**: No tool logic in protocol crates, no infra in domain
- [ ] **Post-Implementation**: Verified no violations introduced
- [ ] **Refactor Tracked**: If violation found, added to "Architectural Refactors" section
```

### 13.3 Common Violations to Check

| Violation | Example | Fix |
|-----------|---------|-----|
| Tool logic in MCP | `BatchTool` in `ricecoder-mcp` | Move to `ricecoder-tools` |
| Protocol in tools | JSON-RPC handler in tool file | Move to `ricecoder-mcp` |
| File I/O in domain | Direct `std::fs` in session entity | Use repository port |
| HTTP in domain | API call in domain entity | Use provider port |
| God object | File >500 lines with multiple concerns | Split per SRP |

### 13.4 Refactor Tracking

All violations MUST be tracked in tasks.md under "Architectural Refactors" section with:
- Violation description
- Current location
- Target location
- Priority (high/medium/low)
- Blocking status

---

## 14. Execution Methodology

### 14.1 Maximum Delegation

**ALWAYS delegate to expert agents:**

| Task Type | Delegate To | Tool |
|-----------|-------------|------|
| Codebase exploration | `explore` agent | `background_task` |
| External docs lookup | `librarian` agent | `background_task` |
| Architecture decisions | `oracle` agent | `task` |
| UI/UX implementation | `frontend-ui-ux-engineer` | `task` |
| Documentation writing | `document-writer` | `task` |

### 13.2 Maximum Parallelization

**Fire multiple agents simultaneously:**

```
# CORRECT: Parallel execution
background_task(agent="explore", prompt="Find tool implementations...")
background_task(agent="explore", prompt="Find session patterns...")
background_task(agent="librarian", prompt="Research ratatui widgets...")
# Continue working while they run

# WRONG: Sequential execution
result1 = task(agent="explore", ...)  # Wait
result2 = task(agent="explore", ...)  # Wait
result3 = task(agent="librarian", ...) # Wait
```

### 13.3 Research Tools

| Tool | Use For |
|------|---------|
| Context7 | Library documentation lookup |
| grep.app | GitHub code examples |
| librarian agent | Official docs, OSS examples |
| Kiro prompts MCP | Spec workflow patterns |

### 13.4 Kiro Prompts Integration

Use Kiro prompts MCP for spec-related guidance:

```
# Get workflow patterns
mymcp-04-kiro-prompts_get_system_instruction(instruction_type="workflow-patterns")

# Search for specific guidance
mymcp-04-kiro-prompts_search_instructions(query="specification refinement")
```
