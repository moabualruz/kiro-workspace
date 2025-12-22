---
name: rice_index
description: Manage search indexes for fast, indexed code search and analysis. This tool provides comprehensive index management including building, updating, clearing, and status checking for optimal search performance.
license: MIT
---

## When to use this skill

Use this skill when you need to manage search indexes for efficient code search and analysis. It's essential for:

- Building initial search indexes for new codebases
- Updating indexes after significant code changes
- Clearing corrupted or outdated index data
- Checking index status and health
- Optimizing search performance for large projects
- Preparing for intensive code analysis sessions
- Troubleshooting search performance issues

This tool manages the underlying search infrastructure that powers fast, indexed searches across your codebase.

## How to use this skill

1. **Choose the operation**: Decide what index management task you need (build, update, clear, status)
2. **Specify paths**: For build/update operations, provide the directories to index
3. **Execute the command**: Call the appropriate rice_index subcommand with your parameters

### Using from MCP (Model Context Protocol)

When using rice_index as an MCP tool in AI agents:

- **Tool Name**: `rice_index`
- **Subcommands**: build, update, clear, status
- **Parameters**: Vary by subcommand (paths for build/update, none for clear/status)
- **Response**: Operation results with success/failure status and details

Example MCP calls:
```json
{
  "method": "tools/call",
  "params": {
    "name": "rice_index",
    "arguments": {
      "command": "build",
      "paths": ["/absolute/path/to/project"]
    }
  }
}
```

### Using from Command Line

Direct CLI usage with ricegrep:

```bash
# Build index
ricegrep index build /path/to/project

# Update existing index
ricegrep index update /path/to/project

# Clear index data
ricegrep index clear

# Check index status
ricegrep index status
```

Or using the MCP server:
```bash
ricegrep mcp --tool rice_index --command build --paths /path/to/project
```

### Subcommands and Parameters

#### Build Command
Creates a new search index for the specified paths.

- **paths** (Array<String>, required): Directory paths to index for search

#### Update Command
Updates an existing index with new or changed files.

- **paths** (Array<String>, required): Directory paths to update in the index

#### Clear Command
Removes all cached index data.

- No parameters required

#### Status Command
Shows current index status and statistics.

- No parameters required

### Examples

#### Build index for project
**MCP:**
```json
{"name": "rice_index", "arguments": {"command": "build", "paths": ["/path/to/project"]}}
```
**CLI:**
```bash
ricegrep index build /path/to/project
```
Creates a search index for the entire project directory.

#### Update index after changes
**MCP:**
```json
{"name": "rice_index", "arguments": {"command": "update", "paths": ["src/", "tests/"]}}
```
**CLI:**
```bash
ricegrep index update src/ tests/
```
Updates the index with changes in src and tests directories.

#### Clear corrupted index
**MCP:**
```json
{"name": "rice_index", "arguments": {"command": "clear"}}
```
**CLI:**
```bash
ricegrep index clear
```
Removes all index data to start fresh.

#### Check index health
**MCP:**
```json
{"name": "rice_index", "arguments": {"command": "status"}}
```
**CLI:**
```bash
ricegrep index status
```
Shows index statistics, file counts, and last update times.

## Why rice_index is essential for fast code search

**INDEX YOUR CODEBASE WITH rice_index** - it's the foundation for lightning-fast, intelligent search:

- **🚀 Performance Revolution**: Transforms grep's full scans into instant index lookups
- **🧠 Semantic Search Ready**: Powers AI-powered natural language queries
- **⚡ Real-time Updates**: Incremental updates keep search current with code changes
- **🛡️ Data Integrity**: Built-in corruption detection and automatic recovery
- **📊 Rich Analytics**: Detailed status reporting for optimization insights
- **🔄 Smart Caching**: Intelligent caching reduces rebuild times dramatically
- **🎯 Selective Indexing**: Index only what matters - respects .gitignore automatically
- **⚙️ Enterprise Scale**: Handles massive codebases with millions of lines efficiently

**Don't suffer slow searches** - rice_index gives you enterprise-grade search performance. Always index before intensive analysis sessions!

## Important Notes

- Index building can take time for large codebases - plan accordingly
- Indexes are stored locally in .ricegrep/index/ directory
- Use update for incremental changes, rebuild for major restructuring
- Status command helps diagnose search performance issues
- Indexes automatically respect .gitignore and other ignore files
- Clear command is safe - you can always rebuild from scratch

## Keywords
index, search, build, update, clear, status, performance, cache, database, optimize