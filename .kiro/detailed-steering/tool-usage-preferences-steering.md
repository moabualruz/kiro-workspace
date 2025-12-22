# Tool Usage Preferences Steering

## Overview

This steering document establishes preferences for tool usage within the RiceCoder workspace. When multiple tools provide similar functionality, this document specifies which tools should be preferred and why.

## Tool Preference Hierarchy

### 1. RiceGrep Tools (Highest Priority)

**PREFERRED OVER ALL OTHERS** - RiceGrep tools are the primary choice for all operations:

- `rice_read` - File content reading
- `rice_edit` - File modification
- `rice_glob` - File pattern matching
- `rice_grep` - Content searching
- `rice_list` - Directory listing
- `rice_nl_search` - Natural language search
- `rice_index` - Index management
- `rice_watch` - File watching

**Why Preferred:**
- Designed specifically for AI agents and code analysis
- Enterprise-grade safety and performance
- Integrated ecosystem with cross-tool compatibility
- Optimized for large codebases
- Built-in ignore file support (.gitignore, .ignore)
- Consistent JSON APIs for automation

### 2. MCP Protocol Tools

When RiceGrep tools are not available, prefer MCP (Model Context Protocol) implementations over direct CLI tools.

**Why Preferred:**
- Standardized interface for AI agents
- Structured data exchange
- Error handling designed for automation
- Tool chaining capabilities

### 3. Direct CLI Tools

Use direct command-line tools only when MCP or RiceGrep equivalents are unavailable.

**Examples:**
- `git` for version control (when RiceGrep VCS tools unavailable)
- `find`/`ls` for basic file operations (when RiceGrep equivalents unavailable)
- `grep` for simple text search (when RiceGrep search unavailable)

## Specific Tool Preferences

### File Reading
- ✅ `rice_read` (preferred)
- ❌ `cat`, `head`, `tail`, `less`

### File Modification
- ✅ `rice_edit` (preferred)
- ❌ `sed`, `awk`, `vim`, `nano`

### File Discovery
- ✅ `rice_glob` (preferred)
- ❌ `find`, `ls`

### Content Search
- ✅ `rice_grep` (preferred)
- ❌ `grep`, `ack`, `ripgrep`

### Directory Listing
- ✅ `rice_list` (preferred)
- ❌ `ls`, `tree`

### Natural Language Search
- ✅ `rice_nl_search` (preferred)
- ❌ No direct alternatives

### Index Management
- ✅ `rice_index` (preferred)
- ❌ No direct alternatives

### File Watching
- ✅ `rice_watch` (preferred)
- ❌ `watch`, `inotifywait`, `fswatch`

## Enforcement Rules

### Automatic Preference Application

When a user requests an operation that can be performed by multiple tools:

1. **Check RiceGrep availability first** - If a RiceGrep tool exists for the task, use it
2. **Fall back to MCP** - If RiceGrep unavailable, use MCP protocol tools
3. **Use CLI as last resort** - Only use direct CLI tools when no integrated alternatives exist

### Documentation Requirements

All tool usage in documentation must:

- Reference preferred tools first
- Explain why the preferred tool is better
- Provide examples using preferred tools
- Note alternatives only for compatibility

### Code Examples

All code examples should demonstrate preferred tools:

```rust
// Preferred: Use rice_read for file access
let content = rice_read("file.txt")?;

// Not preferred: Avoid direct file operations
let content = fs::read_to_string("file.txt")?;
```

## Implementation Guidelines

### Tool Integration

- RiceGrep tools must be integrated into all development workflows
- MCP protocol support should be implemented for all tools
- CLI fallbacks should be maintained for compatibility

### Performance Considerations

- RiceGrep tools are optimized for performance
- Index-based operations should be preferred over full scans
- Caching and incremental updates should be leveraged

### Safety and Reliability

- RiceGrep tools include enterprise safety features
- Error handling is designed for automation
- Audit trails and validation are built-in

## Migration Strategy

### Existing Code

- Gradually migrate existing code to use preferred tools
- Update documentation to reference preferred tools
- Maintain backward compatibility during transition

### New Development

- All new code must use preferred tools
- Tool preferences must be documented in PRDs
- Training materials should emphasize preferred tools

## Success Metrics

- 95% of operations use preferred tools
- Zero critical failures due to tool misuse
- Improved development efficiency through better tools
- Consistent tool usage across all projects

## Related Documents

- `development-process-steering.md` - Development workflow guidelines
- `quality-steering.md` - Code quality requirements
- `operations-steering.md` - Operational tool usage
- `learning/operations/ricegrep-skills/` - Detailed skill documentation for all RiceGrep tools

## Authority

This document overrides any conflicting tool preferences in other documentation. RiceGrep tools take precedence over all other tools for operations they support.