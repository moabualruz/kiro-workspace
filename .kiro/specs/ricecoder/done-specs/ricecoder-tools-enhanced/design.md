# Enhanced Tools - Design

**Status**: DESIGN COMPLETE

**Date**: December 6, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Enhanced Tools provides webfetch, patch, todowrite, todoread, and websearch tools for ricecoder agents. These tools follow a hybrid architecture where built-in implementations provide default functionality, while optional MCP servers can override or extend behavior for advanced use cases.

**Key Design Decision**: Hybrid provider architecture enables zero-configuration out-of-the-box functionality while supporting advanced customization through MCP servers. This balances simplicity with extensibility.

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

### Hybrid Provider Pattern

All tools implement a provider priority chain:

```
Tool Request
  ↓
Check MCP Server (if configured)
  ↓ (if available)
Use MCP Implementation
  ↓ (if unavailable or fails)
Use Built-in Implementation
  ↓ (if unavailable or fails)
Return Error
```

**Rationale**: This pattern enables:

- Out-of-the-box functionality without configuration
- Advanced customization via MCP servers
- Graceful fallback when MCP is unavailable
- Hot-reload support for MCP server availability changes

### Tool Request Flow

```
1. Validate Input (URL, patch format, query, etc.)
2. Check MCP Server Availability
3. Attempt MCP Implementation (if available)
4. Fall back to Built-in Implementation
5. Format and Return Result
6. Handle Errors with Context
```

---

## Components and Interfaces

### Webfetch Tool

**Purpose**: Fetch and process web content from URLs

**Interface**:

```
Input: URL (string), optional max_size (bytes)
Output: Content (string), metadata (truncated: bool, size: usize)
Errors: InvalidURL, Timeout, NetworkError, ContentTooLarge
```

**Built-in Implementation**:

- Validate URL format and scheme (http/https only)
- Use HTTP client with 10-second timeout
- Truncate content at 50KB with truncation indicator
- Return structured error with failure reason

**MCP Integration**:

- Query ricecoder-mcp for available webfetch servers
- Delegate to MCP server if available
- Fall back to built-in if MCP fails

**Key Features**:

- SSRF prevention through URL validation
- Timeout handling (10 seconds)
- Content truncation with indicator
- Detailed error reporting

### Patch Tool

**Purpose**: Apply unified diff patches to files safely

**Interface**:

```
Input: File path (string), patch content (string)
Output: Success (bool), applied_hunks (usize), failed_hunks (usize)
Errors: InvalidPatch, FileNotFound, ConflictDetected, PermissionDenied
```

**Built-in Implementation**:

- Parse unified diff format
- Validate patch structure
- Apply hunks sequentially
- Detect conflicts and report failed hunks
- Preserve file on failure

**MCP Integration**:

- Query ricecoder-mcp for available patch servers
- Delegate to MCP server if available
- Fall back to built-in if MCP fails

**Key Features**:

- Conflict detection with hunk-level reporting
- Atomic application (all or nothing per hunk)
- Detailed error messages
- File preservation on failure

### Todo Tools

**Purpose**: Create, read, and update task lists with persistence

**Interface - todowrite**:

```
Input: Todos (list of {id, title, description, status, priority})
Output: Success (bool), created (usize), updated (usize)
Errors: StorageError, InvalidTodo, PermissionDenied
```

**Interface - todoread**:

```
Input: Optional filter (status, priority)
Output: Todos (list of {id, title, description, status, priority})
Errors: StorageError, PermissionDenied
```

**Built-in Implementation**:

- Store todos in JSON format in `~/.ricecoder/todos.json`
- Support create, read, update operations
- Persist changes immediately
- Load todos on startup

**MCP Integration**:

- Query ricecoder-mcp for available todo servers
- Delegate to MCP server if available
- Fall back to built-in if MCP fails

**Key Features**:

- Persistent storage across sessions
- Structured todo format
- Immediate persistence
- Cross-session consistency

### Web Search Tool

**Purpose**: Search the web and return ranked results

**Interface**:

```
Input: Query (string), optional limit (usize), optional offset (usize)
Output: Results (list of {title, url, snippet, rank}), total_count (usize)
Errors: InvalidQuery, Timeout, ServiceUnavailable, RateLimited
```

**Built-in Implementation**:

- Use free, rate-limit-free APIs (e.g., SearXNG)
- No authentication required
- Return results ranked by relevance
- Support pagination (limit + offset)
- Timeout at 10 seconds

**MCP Integration**:

- Query ricecoder-mcp for available search servers
- Support local search engines (Meilisearch, Typesense) via MCP
- Fall back to built-in free search if MCP unavailable

**Key Features**:

- Free, no-auth search by default
- Pagination support
- Relevance ranking
- Query validation (injection prevention)
- Timeout handling

---

## Data Models

### Tool Result Format

All tools return structured results:

```rust
pub struct ToolResult<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ToolError>,
    pub metadata: ResultMetadata,
}

pub struct ResultMetadata {
    pub duration_ms: u64,
    pub provider: String,  // "mcp" or "builtin"
    pub timestamp: String,
}
```

### Error Format

Consistent error reporting across all tools:

```rust
pub struct ToolError {
    pub code: String,           // e.g., "TIMEOUT", "INVALID_URL"
    pub message: String,        // Human-readable message
    pub details: Option<String>, // Additional context
    pub suggestion: Option<String>, // Corrective action
}
```

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Webfetch Content Retrieval

*For any* valid URL, webfetch SHALL either return the content or report a specific error with details about the failure cause.

**Validates: Requirements 1.1, 1.2, 1.3, 1.4**

**Rationale**: Ensures webfetch is reliable and provides actionable error information.

### Property 2: Webfetch Timeout Enforcement

*For any* webfetch operation, if the operation exceeds 10 seconds, the system SHALL timeout and report the timeout error.

**Validates: Requirements 1.6**

**Rationale**: Ensures operations don't hang indefinitely.

### Property 3: Webfetch Content Truncation

*For any* content exceeding 50KB, webfetch SHALL truncate the content and indicate truncation occurred in the result metadata.

**Validates: Requirements 1.5**

**Rationale**: Ensures large content is handled safely without memory issues.

### Property 4: Patch Safety

*For any* patch, application SHALL either succeed completely or fail without modifying the target file.

**Validates: Requirements 2.2, 2.3, 2.4**

**Rationale**: Ensures patch application is atomic and safe.

### Property 5: Patch Conflict Detection

*For any* patch that cannot be applied due to conflicting content, the system SHALL report the conflict and indicate which hunks failed.

**Validates: Requirements 2.5**

**Rationale**: Ensures users understand why patches fail and which parts are affected.

### Property 6: Patch Format Validation

*For any* invalid patch format, the system SHALL report the format error and reject the patch without modifying the file.

**Validates: Requirements 2.6**

**Rationale**: Ensures invalid patches are caught early.

### Property 7: Todo Persistence

*For any* todo created via todowrite, subsequent todoread operations SHALL return the same todo with identical data.

**Validates: Requirements 3.2, 3.4, 3.5, 3.6**

**Rationale**: Ensures todos persist correctly across sessions.

### Property 8: Web Search Result Ranking

*For any* web search query, results SHALL be ranked by relevance with the most relevant results first.

**Validates: Requirements 4.3**

**Rationale**: Ensures search results are useful and properly ordered.

### Property 9: Web Search Pagination

*For any* search query returning more than 100 results, the system SHALL paginate results and indicate pagination information (total_count, current_offset).

**Validates: Requirements 4.5**

**Rationale**: Ensures large result sets are manageable.

### Property 10: Web Search Timeout Enforcement

*For any* web search operation, if the operation exceeds 10 seconds, the system SHALL timeout and report the timeout error.

**Validates: Requirements 4.6**

**Rationale**: Ensures search operations don't hang indefinitely.

### Property 11: MCP Provider Priority

*For any* tool invocation, if an MCP server is configured and available, the system SHALL use the MCP server instead of the built-in implementation.

**Validates: Requirements 1.1, 1.7, 2.1, 2.7, 3.1, 3.7, 4.1, 4.7**

**Rationale**: Ensures MCP servers take priority when available.

### Property 12: Graceful Fallback

*For any* tool invocation where the MCP server is unavailable or fails, the system SHALL fall back to the built-in implementation without error.

**Validates: Requirements 1.1, 2.1, 3.1, 4.1**

**Rationale**: Ensures tools work even when MCP is unavailable.

---

## Error Handling

### Error Categories

**Validation Errors** (user input):

- Invalid URL format
- Invalid patch format
- Invalid query (injection attempts)
- Missing required fields

**Operational Errors** (runtime):

- Timeout
- Network failure
- File not found
- Permission denied

**System Errors** (internal):

- Storage failure
- MCP server error
- Resource exhaustion

### Error Response Strategy

All errors include:

1. **Code**: Machine-readable error identifier
2. **Message**: Human-readable description
3. **Details**: Additional context (e.g., which hunks failed)
4. **Suggestion**: Recommended corrective action

Example:

```json
{
  "code": "PATCH_CONFLICT",
  "message": "Patch could not be applied due to conflicting content",
  "details": "Failed hunks: 2, 5, 7",
  "suggestion": "Review the file changes and reapply the patch manually"
}
```

---

## Testing Strategy

### Unit Testing

**Webfetch Tests**:

- Valid URL retrieval
- Invalid URL rejection
- Timeout handling
- Content truncation
- Error reporting

**Patch Tests**:

- Valid patch application
- Conflict detection
- Invalid patch rejection
- File preservation on failure
- Hunk-level reporting

**Todo Tests**:

- Create todos
- Read todos
- Update todos
- Persistence across restarts
- Storage error handling

**Web Search Tests**:

- Query execution
- Result ranking
- Pagination
- Timeout handling
- Query validation

### Property-Based Testing

**Property 1**: Webfetch content retrieval

- Generate random valid URLs
- Verify content is returned or error is reported

**Property 2**: Webfetch timeout enforcement

- Generate slow responses
- Verify timeout occurs at 10 seconds

**Property 3**: Webfetch content truncation

- Generate large content (>50KB)
- Verify truncation indicator is set

**Property 4**: Patch safety

- Generate random patches and files
- Verify file is unchanged on failure

**Property 5**: Patch conflict detection

- Generate conflicting patches
- Verify conflicts are detected and reported

**Property 6**: Patch format validation

- Generate invalid patch formats
- Verify rejection without file modification

**Property 7**: Todo persistence

- Generate random todos
- Verify persistence across read/write cycles

**Property 8**: Web search result ranking

- Generate search queries
- Verify results are ranked by relevance

**Property 9**: Web search pagination

- Generate queries with >100 results
- Verify pagination information is correct

**Property 10**: Web search timeout enforcement

- Generate slow search responses
- Verify timeout occurs at 10 seconds

**Property 11**: MCP provider priority

- Configure MCP servers
- Verify MCP is used when available

**Property 12**: Graceful fallback

- Disable MCP servers
- Verify built-in implementation is used

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-tools-enhanced/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Agents Spec**: `.kiro/specs/ricecoder-agents/requirements.md`
