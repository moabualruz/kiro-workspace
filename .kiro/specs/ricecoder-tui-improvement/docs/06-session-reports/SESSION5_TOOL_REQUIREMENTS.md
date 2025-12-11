# Session 5 - Tool Requirements Analysis

**Date**: December 10, 2025
**Files Analyzed**: 9 (glob, ls, task, patch, webfetch, websearch, watcher, ignore, lsp-client)
**Total Progress**: 40 of 100+ files (40%)

---

## Tool Requirements Summary

### FR-11: Glob Tool (File Pattern Matching)

**Purpose**: Find files matching glob patterns

**Functional Requirements**:
- Accept glob pattern and optional search directory
- Use ripgrep for efficient pattern matching
- Return sorted results by modification time (newest first)
- Limit results to 100 files
- Indicate truncation if results exceed limit
- Support relative and absolute paths
- Return metadata (count, truncated flag)

**Technical Requirements**:
- Ripgrep integration for performance
- File stat collection for sorting
- Path resolution (relative to working directory)
- Metadata collection and formatting

**Acceptance Criteria**:
- ✅ Glob patterns match files correctly
- ✅ Results sorted by modification time
- ✅ Truncation indicated when limit reached
- ✅ Relative paths resolved correctly
- ✅ Metadata includes count and truncated flag

**Rust Implementation**:
```rust
pub struct GlobTool;

impl GlobTool {
    pub async fn execute(
        pattern: &str,
        search_dir: Option<&str>,
    ) -> Result<GlobResult, ToolError> {
        // Use ripgrep for pattern matching
        // Sort by modification time
        // Limit to 100 results
        // Return metadata
    }
}

pub struct GlobResult {
    pub files: Vec<FileInfo>,
    pub count: usize,
    pub truncated: bool,
}
```

---

### FR-12: List Tool (Directory Listing)

**Purpose**: List directory contents with tree structure

**Functional Requirements**:
- Accept directory path and optional ignore patterns
- Build tree structure of files and directories
- Apply default ignore patterns (30+ patterns)
- Support custom ignore patterns
- Limit results to 100 files
- Render tree with proper indentation
- Return metadata (count, truncated flag)

**Default Ignore Patterns**:
- Package managers: node_modules, vendor, .pnpm-store, bower_components
- Build outputs: dist, build, out, target, bin, obj
- IDE/Editor: .vscode, .idea, .turbo
- Version control: .git, .svn, .hg
- Language-specific: __pycache__, .pytest_cache, .gradle
- Caches: .cache, .webkit-cache, .history
- Other: .next, .sst, .output, desktop

**Technical Requirements**:
- Ripgrep integration for file listing
- Tree structure building
- Ignore pattern matching
- Path resolution

**Acceptance Criteria**:
- ✅ Directory tree rendered correctly
- ✅ Default ignore patterns applied
- ✅ Custom ignore patterns supported
- ✅ Results truncated at 100 files
- ✅ Metadata includes count and truncated flag

**Rust Implementation**:
```rust
pub struct ListTool;

impl ListTool {
    pub async fn execute(
        path: &str,
        ignore_patterns: Option<Vec<&str>>,
    ) -> Result<ListResult, ToolError> {
        // Build directory tree
        // Apply ignore patterns
        // Render tree structure
        // Return metadata
    }
}

pub struct ListResult {
    pub tree: String,
    pub count: usize,
    pub truncated: bool,
}
```

---

### FR-13: Task Tool (Subtask Execution)

**Purpose**: Execute subtasks with specialized agents

**Functional Requirements**:
- Accept task description and prompt
- Select specialized agent (subagent)
- Create new session for task
- Execute prompt with agent
- Track tool execution progress
- Generate task summary
- Support session continuation
- Support cancellation

**Agent Types**:
- Build agent: For build and compilation tasks
- Plan agent: For planning and analysis tasks
- General agent: For general-purpose tasks

**Technical Requirements**:
- Agent selection and configuration
- Session creation and management
- Message streaming
- Tool execution tracking
- Event publishing
- Cancellation support

**Acceptance Criteria**:
- ✅ Subtasks execute with correct agent
- ✅ New sessions created for tasks
- ✅ Tool execution tracked and reported
- ✅ Task summary generated
- ✅ Cancellation works correctly

**Rust Implementation**:
```rust
pub struct TaskTool;

impl TaskTool {
    pub async fn execute(
        description: &str,
        prompt: &str,
        agent_type: &str,
        session_id: Option<&str>,
    ) -> Result<TaskResult, ToolError> {
        // Select agent
        // Create or continue session
        // Execute prompt
        // Track execution
        // Generate summary
    }
}

pub struct TaskResult {
    pub title: String,
    pub session_id: String,
    pub summary: Vec<ToolExecution>,
    pub output: String,
}
```

---

### FR-14: Patch Tool (Patch Application)

**Purpose**: Apply patches to modify multiple files

**Functional Requirements**:
- Accept patch text in unified diff format
- Parse patch to extract hunks
- Support add, update, delete, move operations
- Check permissions for external directories
- Validate file paths
- Apply changes atomically
- Track file times for conflict detection
- Publish file change events
- Generate change summary

**Patch Operations**:
- Add: Create new files
- Update: Modify existing files
- Delete: Remove files
- Move: Rename/move files

**Technical Requirements**:
- Patch parsing
- File operations (atomic writes)
- Permission checking
- File time tracking
- Event publishing
- Diff generation

**Acceptance Criteria**:
- ✅ Patches parsed correctly
- ✅ All operations applied successfully
- ✅ Permissions checked
- ✅ File times tracked
- ✅ Change events published
- ✅ Summary generated

**Rust Implementation**:
```rust
pub struct PatchTool;

impl PatchTool {
    pub async fn execute(
        patch_text: &str,
        context: &ToolContext,
    ) -> Result<PatchResult, ToolError> {
        // Parse patch
        // Validate operations
        // Check permissions
        // Apply changes
        // Publish events
        // Generate summary
    }
}

pub struct PatchResult {
    pub title: String,
    pub changed_files: Vec<String>,
    pub diff: String,
    pub output: String,
}
```

---

### FR-15: WebFetch Tool (Web Content Fetching)

**Purpose**: Fetch and convert web content

**Functional Requirements**:
- Accept URL and desired format
- Support HTTP/HTTPS URLs only
- Support format conversion (text, markdown, HTML)
- Convert HTML to markdown using Turndown
- Extract text from HTML
- Manage timeouts (max 120 seconds)
- Limit response size (max 5MB)
- Negotiate content type with Accept headers
- Check permissions

**Format Support**:
- Text: Plain text extraction from HTML
- Markdown: HTML to markdown conversion
- HTML: Raw HTML content

**Technical Requirements**:
- HTTP client with timeout
- HTML parsing and conversion
- Content type negotiation
- Response size limiting
- Permission checking

**Acceptance Criteria**:
- ✅ URLs fetched correctly
- ✅ Content converted to requested format
- ✅ Timeouts enforced
- ✅ Response size limited
- ✅ Permissions checked

**Rust Implementation**:
```rust
pub struct WebFetchTool;

impl WebFetchTool {
    pub async fn execute(
        url: &str,
        format: FetchFormat,
        timeout: Option<u64>,
    ) -> Result<WebFetchResult, ToolError> {
        // Validate URL
        // Fetch content
        // Convert format
        // Return result
    }
}

pub enum FetchFormat {
    Text,
    Markdown,
    Html,
}

pub struct WebFetchResult {
    pub output: String,
    pub title: String,
}
```

---

### FR-16: WebSearch Tool (Web Search)

**Purpose**: Search the web using Exa API

**Functional Requirements**:
- Accept search query
- Support search type options (auto, fast, deep)
- Support live crawl modes (fallback, preferred)
- Configure result count (default 8)
- Optimize context for LLMs
- Parse SSE responses
- Manage timeouts (25 seconds)
- Check permissions

**Search Types**:
- Auto: Balanced search (default)
- Fast: Quick results
- Deep: Comprehensive search

**Live Crawl Modes**:
- Fallback: Use live crawling as backup
- Preferred: Prioritize live crawling

**Technical Requirements**:
- MCP protocol integration
- HTTP client with timeout
- SSE response parsing
- Permission checking

**Acceptance Criteria**:
- ✅ Searches execute correctly
- ✅ Results returned in correct format
- ✅ Timeouts enforced
- ✅ Permissions checked
- ✅ SSE responses parsed

**Rust Implementation**:
```rust
pub struct WebSearchTool;

impl WebSearchTool {
    pub async fn execute(
        query: &str,
        search_type: SearchType,
        num_results: Option<usize>,
    ) -> Result<WebSearchResult, ToolError> {
        // Build search request
        // Call Exa API
        // Parse response
        // Return results
    }
}

pub enum SearchType {
    Auto,
    Fast,
    Deep,
}

pub struct WebSearchResult {
    pub output: String,
    pub title: String,
}
```

---

### FR-17: File Watcher (File Change Detection)

**Purpose**: Monitor file changes and publish events

**Functional Requirements**:
- Watch directory for file changes
- Support platform-specific backends (Windows, macOS, Linux)
- Publish events for add, change, delete
- Apply ignore patterns
- Watch git directory separately
- Support configuration-based ignore patterns
- Lazy initialization
- State management

**Platform Backends**:
- Windows: Windows API
- macOS: FSEvents
- Linux: inotify

**Event Types**:
- Add: File created
- Change: File modified
- Unlink: File deleted

**Technical Requirements**:
- Parcel watcher integration
- Platform detection
- Event publishing
- Ignore pattern matching
- State management

**Acceptance Criteria**:
- ✅ File changes detected
- ✅ Events published correctly
- ✅ Ignore patterns applied
- ✅ Platform-specific backends work
- ✅ State managed correctly

**Rust Implementation**:
```rust
pub struct FileWatcher;

impl FileWatcher {
    pub fn init() {
        // Initialize watcher
        // Set up event handlers
        // Start watching
    }

    pub async fn watch(
        path: &str,
        ignore_patterns: Vec<&str>,
    ) -> Result<(), WatcherError> {
        // Watch directory
        // Publish events
    }
}

pub enum FileEvent {
    Add(String),
    Change(String),
    Unlink(String),
}
```

---

### FR-18: File Ignore (Ignore Pattern Matching)

**Purpose**: Match files against ignore patterns

**Functional Requirements**:
- Support folder-based ignoring (30+ patterns)
- Support file glob patterns (20+ patterns)
- Support whitelist patterns
- Support extra glob patterns
- Efficient matching

**Default Ignore Folders** (30):
- node_modules, bower_components, .pnpm-store, vendor, .npm
- dist, build, out, .next, target, bin, obj
- .git, .svn, .hg, .vscode, .idea, .turbo, .output
- desktop, .sst, .cache, .webkit-cache, __pycache__
- .pytest_cache, mypy_cache, .history, .gradle

**Default Ignore Files** (20+):
- *.swp, *.swo, *.pyc
- .DS_Store, Thumbs.db
- logs/*, tmp/*, temp/*, *.log
- coverage/*, .nyc_output/*

**Technical Requirements**:
- Glob pattern matching
- Efficient folder checking
- Whitelist support
- Bun Glob integration

**Acceptance Criteria**:
- ✅ Patterns matched correctly
- ✅ Folders ignored efficiently
- ✅ Whitelists respected
- ✅ Extra patterns supported

**Rust Implementation**:
```rust
pub struct FileIgnore;

impl FileIgnore {
    pub fn match_path(
        path: &str,
        options: IgnoreOptions,
    ) -> bool {
        // Check folder patterns
        // Check file patterns
        // Check whitelist
        // Return match result
    }
}

pub struct IgnoreOptions {
    pub extra: Vec<String>,
    pub whitelist: Vec<String>,
}
```

---

### FR-19: LSP Client (Language Server Integration)

**Purpose**: Communicate with language servers

**Functional Requirements**:
- Initialize LSP connection
- Send/receive messages
- Handle diagnostics
- Support file operations (open, change, close)
- Request hover information
- Manage configuration
- Detect language from file extension
- Handle timeouts (45 seconds for init)
- Negotiate capabilities

**Technical Requirements**:
- JSON-RPC message protocol
- Stream-based communication
- Diagnostic handling
- Language detection
- Timeout management
- Capability negotiation

**Acceptance Criteria**:
- ✅ LSP connection established
- ✅ Messages sent/received correctly
- ✅ Diagnostics published
- ✅ File operations work
- ✅ Timeouts enforced

**Rust Implementation**:
```rust
pub struct LspClient {
    connection: MessageConnection,
    diagnostics: HashMap<String, Vec<Diagnostic>>,
}

impl LspClient {
    pub async fn new(
        server_id: &str,
        root: &str,
    ) -> Result<Self, LspError> {
        // Create connection
        // Initialize
        // Return client
    }

    pub async fn open_file(&self, path: &str) -> Result<(), LspError> {
        // Send didOpen notification
    }

    pub async fn get_diagnostics(&self, path: &str) -> Vec<Diagnostic> {
        // Return diagnostics for file
    }
}
```

---

## Integration Points

### Tool Registry Integration
- All tools registered in tool registry
- Tool discovery and execution
- Permission checking
- Error handling

### Event System Integration
- File watcher publishes events
- Patch tool publishes file change events
- Task tool publishes progress events
- LSP client publishes diagnostic events

### Permission System Integration
- WebFetch requires permission
- WebSearch requires permission
- Patch requires permission for external directories
- Task tool respects agent permissions

### Session Integration
- Task tool creates sessions
- Task tool tracks execution
- Task tool generates summaries
- Task tool supports cancellation

---

## Crate Mapping

### ricecoder-tools
- GlobTool → glob.rs
- ListTool → ls.rs
- TaskTool → task.rs
- PatchTool → patch.rs
- WebFetchTool → webfetch.rs
- WebSearchTool → websearch.rs

### ricecoder-files
- FileWatcher → watcher.rs
- FileIgnore → ignore.rs

### ricecoder-lsp
- LspClient → client.rs

---

## Performance Considerations

### Glob Tool
- Ripgrep is highly optimized for pattern matching
- Results limited to 100 to prevent memory issues
- Sorting by mtime is O(n log n)

### List Tool
- Ripgrep for efficient directory traversal
- Tree building is O(n)
- Results limited to 100 files

### Task Tool
- Subtask execution is async
- Progress tracking via event bus
- Cancellation via abort signal

### Patch Tool
- Atomic file operations prevent corruption
- File time tracking prevents conflicts
- Event publishing for UI updates

### WebFetch Tool
- Timeout prevents hanging
- Response size limit prevents memory issues
- Content negotiation for efficiency

### WebSearch Tool
- 25-second timeout for API calls
- SSE response parsing for streaming
- Result context optimization

### File Watcher
- Platform-specific backends for efficiency
- Lazy initialization
- Ignore patterns reduce events

### LSP Client
- 45-second timeout for initialization
- Capability negotiation for compatibility
- Diagnostic caching

---

## Testing Strategy

### Unit Tests
- Pattern matching (glob, ignore)
- Tree building (list)
- Patch parsing
- HTML conversion
- File event handling

### Integration Tests
- Tool execution with context
- Permission checking
- Event publishing
- Session creation (task)
- LSP communication

### Property Tests
- Glob patterns match correctly
- Ignore patterns work consistently
- Patch application is reversible
- File watching detects all changes

---

## Next Steps

1. Analyze remaining CLI commands (19 files)
2. Analyze remaining TUI components (20+ files)
3. Analyze utilities (15 files)
4. Analyze configuration and project management
5. Consolidate all requirements into final spec

---

*Analysis completed: December 10, 2025*
*Files analyzed this session: 9*
*Total progress: 40 of 100+ files (40%)*
