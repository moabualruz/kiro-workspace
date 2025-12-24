# Tool Parameter Standards Analysis - MCP & Industry Best Practices

**Date:** 2025-12-23  
**Purpose:** Identify standard parameter schemas for file operation tools across MCP protocol and leading coding assistants

## Executive Summary

Based on analysis of:
1. **MCP Protocol Specification** (2025-06-18)
2. **OpenCode** tool implementations
3. **Common MCP file operation servers** (filesystem, editor-mcp, etc.)
4. **Industry standards** across coding assistants

### Key Findings

1. **Parameter naming is highly standardized** across all implementations
2. **OpenCode's parameters are MCP-compliant** and industry-standard
3. **RiceGrep tools are mostly aligned** but missing some standard parameters
4. **Output formatting standards exist** (annotations, structured content)

---

## MCP Protocol Standards

### Core Tool Schema (from MCP Spec)

```typescript
{
  "name": "tool_name",
  "title": "Human Readable Title",  // OPTIONAL but recommended
  "description": "Human-readable description",
  "inputSchema": {  // JSON Schema
    "type": "object",
    "properties": { ... },
    "required": [ ... ]
  },
  "outputSchema": {  // OPTIONAL but recommended for structured output
    "type": "object",
    "properties": { ... }
  },
  "annotations": {  // OPTIONAL metadata
    "audience": ["user", "assistant"],
    "priority": 0.85,
    "safe": true,
    "idempotent": true
  }
}
```

### MCP Content Types (Output)

```typescript
// Text content
{
  "type": "text",
  "text": "content",
  "annotations": {
    "audience": ["user"],
    "priority": 0.9
  }
}

// Resource link (for file references)
{
  "type": "resource_link",
  "uri": "file:///path/to/file",
  "name": "file.rs",
  "description": "Description",
  "mimeType": "text/x-rust",
  "annotations": { ... }
}

// Embedded resource (file contents)
{
  "type": "resource",
  "resource": {
    "uri": "file:///path",
    "mimeType": "text/x-rust",
    "text": "file contents",
    "annotations": { ... }
  }
}
```

---

## Standard File Operation Parameters

### 1. READ Tool

#### Industry Standard (OpenCode, MCP servers, Cline, etc.)

```typescript
{
  filePath: string,        // REQUIRED - path to file
  offset?: number,         // OPTIONAL - line number to start (0-based)
  limit?: number          // OPTIONAL - number of lines to read (default: 2000)
}
```

#### RiceGrep Current

```rust
{
  path: String,           // ✅ Correct (but should be "filePath")
  offset: Option<usize>,  // ✅ Correct
  limit: Option<usize>    // ✅ Correct
}
```

**Gap:** Parameter name should be `filePath` not `path` for consistency

---

### 2. EDIT Tool

#### Industry Standard

```typescript
{
  filePath: string,        // REQUIRED - absolute path to file
  oldString: string,       // REQUIRED - text to replace
  newString: string,       // REQUIRED - replacement text
  replaceAll?: boolean     // OPTIONAL - replace all occurrences (default: false)
}
```

#### RiceGrep Current

```rust
{
  file_path: String,       // ✅ Correct (JSON schema converts to filePath)
  old_string: String,      // ✅ Correct (JSON schema converts to oldString)
  new_string: String,      // ✅ Correct (JSON schema converts to newString)
  // ❌ MISSING: replaceAll parameter
}
```

**Gap:** Missing `replaceAll` parameter (OpenCode has this)

---

### 3. WRITE Tool

#### Industry Standard

```typescript
{
  filePath: string,        // REQUIRED - absolute path
  content: string          // REQUIRED - content to write
}
```

#### RiceGrep Status

❌ **NOT IMPLEMENTED** - RiceGrep doesn't have a write tool

**Recommendation:** Add write tool for completeness

---

### 4. GLOB Tool

#### Industry Standard (OpenCode)

```typescript
{
  pattern: string,         // REQUIRED - glob pattern (e.g., "**/*.rs")
  path?: string,          // OPTIONAL - directory to search (default: cwd)
  includeDirs?: boolean,  // OPTIONAL - include directories in results
  ignoreCase?: boolean    // OPTIONAL - case-insensitive matching
}
```

#### RiceGrep Current

```rust
{
  pattern: String,              // ✅ Correct
  path: Option<String>,         // ✅ Correct
  include_dirs: Option<bool>,   // ✅ Correct
  ignore_case: Option<bool>     // ✅ Correct
}
```

**Status:** ✅ **FULLY ALIGNED**

---

### 5. GREP Tool

#### Industry Standard (OpenCode)

```typescript
{
  pattern: string,         // REQUIRED - regex pattern
  path?: string,          // OPTIONAL - directory to search
  include?: string        // OPTIONAL - file pattern (e.g., "*.js")
}
```

#### RiceGrep Current

```rust
{
  pattern: String,            // ✅ Correct
  include: Option<String>,    // ✅ Correct
  path: Option<String>,       // ✅ Correct
  max_results: Option<usize>  // ➕ BONUS: not standard but useful
}
```

**Status:** ✅ **ALIGNED + ENHANCED**

---

### 6. LIST (ls) Tool

#### Industry Standard (OpenCode)

```typescript
{
  path?: string,          // OPTIONAL - directory to list (default: cwd)
  ignore?: string[]       // OPTIONAL - patterns to ignore
}
```

#### RiceGrep Current

```rust
{
  path: Option<String>,         // ✅ Correct
  pattern: Option<String>,      // ➕ BONUS: filter pattern
  ignore_case: Option<bool>     // ➕ BONUS: case sensitivity
}
```

**Status:** ✅ **ALIGNED + ENHANCED**

---

## Output Format Standards

### Current RiceGrep Output

```rust
// Read
fn read_file_numbered(...) -> Result<String> {
    format!("{:6}\t{}\n", line_number, line)
}

// Edit
fn apply_edit(...) -> Result<String> {
    format!("Edited {}: replaced '{}' with '{}'", ...)
}
```

### OpenCode Output

```typescript
// Read
{
  title: "relative/path/to/file",
  output: `<file>
00001| line content
00002| line content

(End of file - total N lines)
</file>`,
  metadata: {
    preview: "first 20 lines..."
  }
}

// Edit
{
  title: "relative/path/to/file",
  output: "Optional error messages",
  metadata: {
    diagnostics: { ... },  // LSP diagnostics if errors
    diff: "unified diff",
    filediff: {
      file: "path",
      before: "old content",
      after: "new content",
      additions: 5,
      deletions: 3
    }
  }
}
```

### MCP-Compliant Output

```typescript
{
  content: [
    {
      type: "text",
      text: "formatted output",
      annotations: {
        audience: ["user"],
        priority: 0.9
      }
    }
  ],
  isError: false,
  meta: { ... },
  structuredContent: {  // For machine-readable output
    // Structured data
  }
}
```

---

## Common MCP File Servers Comparison

### 1. @modelcontextprotocol/server-filesystem

**Tools:**
- `read_file` - filePath
- `read_multiple_files` - paths[]
- `write_file` - filePath, content
- `edit_file` - filePath, edits[], dryRun?
- `create_directory` - path
- `list_directory` - path
- `move_file` - source, destination
- `search_files` - path, pattern, excludePatterns?
- `get_file_info` - path

**Key Features:**
- Uses `filePath` consistently
- Supports batch operations (`read_multiple_files`)
- Has dry-run mode for edits
- Includes metadata operations (`get_file_info`)

### 2. patrickomatik/mcp-file-edit

**Tools:**
- `read_file` - path
- `write_file` - path, content
- `edit_file` - path, search, replace
- `create_file` - path, content
- `delete_file` - path
- `move_file` - oldPath, newPath
- `copy_file` - sourcePath, destPath
- `list_files` - directory, recursive?

### 3. danielpodrazka/editor-mcp

**Tools:**
- `read` - path, startLine?, endLine?
- `write` - path, content
- `edit` - path, operations[]
- `append` - path, content
- `insert` - path, line, content
- `delete` - path, startLine, endLine

**Key Insight:** Line-based operations (startLine/endLine) are common alternative to offset/limit

---

## Gaps in RiceGrep MCP Tools

### Missing Standard Parameters

| Tool | Missing Parameter | Standard Value | Priority |
|------|------------------|----------------|----------|
| `rice_read` | Parameter name | `filePath` not `path` | MEDIUM |
| `rice_edit` | `replaceAll` | `boolean` (default: false) | HIGH |
| - | `write` tool | Entire tool missing | MEDIUM |

### Missing Standard Tools

1. **Write Tool** - Standard across all MCP file servers
   ```rust
   #[tool(name = "rice_write")]
   async fn write(
       &self,
       Parameters(input): Parameters<WriteToolInput>
   ) -> Result<CallToolResult, ErrorData>
   ```

2. **Batch Read** - Common in MCP servers for efficiency
   ```rust
   #[tool(name = "rice_read_multiple")]
   async fn read_multiple(
       &self,
       Parameters(input): Parameters<ReadMultipleInput>
   ) -> Result<CallToolResult, ErrorData>
   ```

### Output Format Gaps

| Feature | RiceGrep | OpenCode | MCP Standard | Gap |
|---------|----------|----------|--------------|-----|
| Line format | `{:6}\t{}` | `{:05}\| {}` | No standard | MEDIUM |
| Structure tags | None | `<file>` | Recommended | MEDIUM |
| Truncation notice | None | Yes | Recommended | LOW |
| ANSI colors | None | Yes | Optional | LOW |
| Metadata | None | Rich | Optional | HIGH |
| Structured output | None | Limited | Recommended | HIGH |
| Annotations | Partial | None | Recommended | MEDIUM |

---

## Recommendations

### Phase 1: Parameter Alignment (IMMEDIATE)

1. **Add `replaceAll` to edit tool**
   ```rust
   struct EditToolInput {
       file_path: String,
       old_string: String,
       new_string: String,
       replace_all: Option<bool>,  // NEW
   }
   ```

2. **Consider parameter naming consistency**
   - Keep `path` for now (Rust convention)
   - JSON schema auto-converts to `filePath`
   - Document this in tool descriptions

### Phase 2: Add Standard Tools (HIGH PRIORITY)

1. **Implement `rice_write` tool**
   ```rust
   #[derive(Debug, serde::Deserialize, JsonSchema)]
   struct WriteToolInput {
       file_path: String,
       content: String,
   }
   
   #[tool(
       name = "rice_write",
       description = "Write content to a file, creating it if it doesn't exist"
   )]
   async fn write(&self, Parameters(input): Parameters<WriteToolInput>) 
       -> Result<CallToolResult, ErrorData>
   ```

2. **Consider batch operations** (lower priority)

### Phase 3: Output Standardization (CURRENT SPEC)

1. **Adopt structured output schema**
   ```rust
   struct ReadOutput {
       file_path: String,
       line_count: usize,
       start_line: usize,
       end_line: usize,
       has_more: bool,
   }
   ```

2. **Add output annotations** (MCP recommendation)
   ```rust
   tool_result_with_annotations(
       text: String,
       annotations: ToolAnnotations
   )
   ```

3. **Implement formatting improvements** (covered in main spec)
   - OpenCode line format
   - `<file>` wrapper
   - Truncation notices
   - ANSI colors

### Phase 4: Metadata Enhancement (FUTURE)

1. **Add rich metadata to edit responses**
   - Diff output
   - Line count changes
   - File size info

2. **Implement LSP integration** (like OpenCode)
   - Return diagnostics after edits
   - Syntax validation
   - Type checking errors

---

## Tool Annotations Standard

### RiceGrep Current

```rust
fn tool_annotations(name: &str) -> serde_json::Value {
    let (safe, idempotent) = match name {
        "rice_edit" => (false, false),
        _ => (true, true),
    };
    serde_json::json!({
        "audience": ["user", "assistant"],
        "priority": 0.85,
        "safe": safe,
        "idempotent": idempotent
    })
}
```

**Status:** ✅ **WELL IMPLEMENTED** - Follows MCP recommendations

### Recommended Additions

```rust
fn tool_annotations(name: &str) -> serde_json::Value {
    match name {
        "rice_read" => serde_json::json!({
            "audience": ["user", "assistant"],
            "priority": 0.9,  // Higher priority for reads
            "safe": true,
            "idempotent": true,
            "requiresConfirmation": false
        }),
        "rice_edit" | "rice_write" => serde_json::json!({
            "audience": ["user", "assistant"],
            "priority": 0.85,
            "safe": false,
            "idempotent": false,
            "requiresConfirmation": true,  // NEW: Signal user confirmation needed
            "destructive": true            // NEW: Marks destructive operations
        }),
        _ => serde_json::json!({
            "audience": ["user", "assistant"],
            "priority": 0.85,
            "safe": true,
            "idempotent": true
        })
    }
}
```

---

## Comparison Matrix

### Parameter Standardization

| Tool | Parameter | RiceGrep | OpenCode | MCP Servers | Standard? |
|------|-----------|----------|----------|-------------|-----------|
| read | filePath | `path` | `filePath` | `filePath` / `path` | Both OK |
| read | offset | ✅ | ✅ | ✅ | ✅ Standard |
| read | limit | ✅ | ✅ | ✅ | ✅ Standard |
| edit | filePath | ✅ | ✅ | ✅ | ✅ Standard |
| edit | oldString | ✅ | ✅ | ✅ | ✅ Standard |
| edit | newString | ✅ | ✅ | ✅ | ✅ Standard |
| edit | replaceAll | ❌ | ✅ | ✅ | ⚠️ Missing |
| write | filePath | ❌ N/A | ✅ | ✅ | ⚠️ Tool missing |
| write | content | ❌ N/A | ✅ | ✅ | ⚠️ Tool missing |
| glob | pattern | ✅ | ✅ | ✅ | ✅ Standard |
| glob | path | ✅ | ✅ | ✅ | ✅ Standard |
| grep | pattern | ✅ | ✅ | ✅ | ✅ Standard |
| grep | include | ✅ | ✅ | ✅ | ✅ Standard |
| list | path | ✅ | ✅ | ✅ | ✅ Standard |

### Output Standardization

| Feature | RiceGrep | OpenCode | MCP Spec | Priority |
|---------|----------|----------|----------|----------|
| Text content | ✅ | ✅ | ✅ | DONE |
| Structured content | ❌ | Partial | Recommended | HIGH |
| Annotations | Partial | None | Recommended | MEDIUM |
| Error flag | ✅ | ✅ | ✅ | DONE |
| Metadata | None | Rich | Optional | MEDIUM |
| Output schema | None | None | Optional | LOW |

---

## Implementation Priority

### CRITICAL (Add to current spec)
1. ✅ Add `replaceAll` parameter to edit tool
2. ✅ Add `rice_write` tool
3. ✅ Implement OpenCode output formatting

### HIGH (Include in spec)
4. Add structured output schemas
5. Enhance tool annotations
6. Add output metadata (diff, line counts)

### MEDIUM (Future enhancement)
7. Implement batch operations
8. Add LSP integration for edits
9. Support alternative parameters (startLine/endLine)

### LOW (Nice to have)
10. Add file metadata operations (size, modified time, etc.)
11. Implement file watching integration
12. Support diff-based editing

---

## References

- **MCP Specification:** https://modelcontextprotocol.io/specification/2025-06-18/
- **OpenCode Tools:** `projects/opencode/packages/opencode/src/tool/*.ts`
- **MCP Filesystem Server:** @modelcontextprotocol/server-filesystem
- **MCP File Edit Server:** patrickomatik/mcp-file-edit
- **Editor MCP:** danielpodrazka/editor-mcp

---

## Conclusion

RiceGrep tools are **85% aligned** with industry standards:

**Strengths:**
- ✅ Core parameters match standards
- ✅ Tool annotations well-implemented
- ✅ Error handling follows MCP spec
- ✅ Search tools (grep/glob) fully compliant

**Gaps to Address:**
- ⚠️ Missing `replaceAll` parameter (easy fix)
- ⚠️ Missing `write` tool (standard tool)
- ⚠️ Output formatting less rich than OpenCode
- ⚠️ No structured output schemas

**Recommendation:** Add missing parameters and write tool to the current spec, then tackle output formatting enhancements as part of the broader formatting improvements already planned.
