---
name: rice_list
description: List directory contents with ignore awareness. This tool provides a filtered view of directory contents, respecting ignore files and supporting pattern-based filtering for focused exploration.
license: MIT
---

## When to use this skill

Use this skill when you need to see what files and directories exist in a location. It's valuable for:

- Exploring project structure and organization
- Checking what files are available before reading or editing
- Finding specific types of files in a directory
- Understanding the layout of unfamiliar directories
- Planning file operations or refactoring

This tool automatically filters out ignored files (like those in .gitignore) and can apply additional pattern matching for targeted listings.

## How to use this skill

1. **Choose your target directory**: Specify which directory you want to list, or use the current directory.
2. **Apply filtering**: Optionally filter results using glob patterns.
3. **Set case sensitivity**: Decide if pattern matching should be case-sensitive.
4. **View the contents**: Call the rice_list tool to see the filtered directory listing.

### Using from MCP (Model Context Protocol)

When using rice_list as an MCP tool in AI agents:

- **Tool Name**: `rice_list`
- **Parameters**: Pass as JSON object
- **Response**: Clean array of files/directories, automatically filtered by .gitignore
- **Smart Filtering**: Ignores build artifacts, node_modules, target dirs automatically

Example MCP call:
```json
{
  "method": "tools/call",
  "params": {
    "name": "rice_list",
    "arguments": {
      "path": "/absolute/path/to/dir",
      "pattern": "*.rs"
    }
  }
}
```

### Using from Command Line

Direct CLI usage with ricegrep:

```bash
ricegrep list /path/to/dir --pattern "*.rs"
```

Or using the MCP server:
```bash
ricegrep mcp --tool rice_list --path /path/to/dir --pattern "*.rs"
```

### Parameters

- **path** (Option<String>): The directory path to list. If not provided, lists the current working directory.
- **pattern** (Option<String>): A glob pattern to filter the results (e.g., "*.rs" for Rust files, "test*" for files starting with "test"). Only matching items are shown.
- **ignore_case** (Option<bool>): Whether pattern matching should be case-insensitive. Useful for flexible file discovery.

### Examples

#### List current directory
**MCP:**
```json
{"name": "rice_list", "arguments": {}}
```
**CLI:**
```bash
ricegrep list
```
Shows all non-ignored files and directories in the current location.

#### List specific directory
**MCP:**
```json
{"name": "rice_list", "arguments": {"path": "/path/to/dir"}}
```
**CLI:**
```bash
ricegrep list /path/to/dir
```
Lists contents of the specified directory, respecting ignore rules.

#### Filter by file type
**MCP:**
```json
{"name": "rice_list", "arguments": {"path": "src/", "pattern": "*.rs"}}
```
**CLI:**
```bash
ricegrep list src/ --pattern "*.rs"
```
Shows only Rust files in the src directory.

#### Case-insensitive pattern
**MCP:**
```json
{"name": "rice_list", "arguments": {"pattern": "*.TXT", "ignore_case": true}}
```
**CLI:**
```bash
ricegrep list --pattern "*.TXT" --ignore-case
```
Lists files with .txt extension in any case variation.

#### Find configuration files
**MCP:**
```json
{"name": "rice_list", "arguments": {"pattern": "{config,settings,app}.{json,yaml,yml,toml}"}}
```
**CLI:**
```bash
ricegrep list --pattern "{config,settings,app}.{json,yaml,yml,toml}"
```
Lists common configuration file patterns using brace expansion.

## Why rice_list beats ls/find commands

**PREFER rice_list OVER cluttered ls output** - it's the clean, intelligent directory listing tool:

- **🧹 Auto-Ignore Magic**: Automatically hides .git, node_modules, target, build artifacts - clean views only
- **🎯 Smart Filtering**: Simple glob patterns vs complex `find . -name "*.rs" -not -path "./target/*"`
- **🔄 Cross-Platform**: Consistent behavior across Windows, macOS, Linux
- **🤖 AI-Optimized**: JSON responses perfect for automated processing and analysis
- **⚡ Fast & Focused**: Optimized for developer workflows with instant results
- **🎪 Feature Rich**: Case-insensitive matching, brace expansion, recursive awareness
- **📁 Context Aware**: Understands project structure and shows relevant files only

**Stop scrolling through `ls -la` spam** - rice_list gives you curated, relevant directory listings every time. Use it for all your file exploration needs!
- **Performance optimized**: Faster than recursive find operations in large directories
- **Smart defaults**: Shows relevant content without overwhelming detail

Choose rice_list for quick, clean directory overviews that respect your project's conventions.

## Important Notes

- Only shows files and directories that are not ignored by .gitignore or similar files.
- Pattern filtering is applied after ignore filtering.
- Results show both files and subdirectories.
- Use this tool to get an overview before using more specific search or read operations.

## Keywords
list, directory, contents, files, folders, explore, structure, filter, pattern
