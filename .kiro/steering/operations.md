---
inclusion: always
title: Operations and Maintenance Guide
description: Command logging, technology stack, and steering document maintenance guidelines
version: 1.0.0
---

# Operations and Maintenance Guide

**Purpose**: High-level guidance for operational procedures, command logging, technology stack, and steering document maintenance. For comprehensive details, see the linked comprehensive guides.

---

## Core Principles

1. **Persistent Logging**: Commands with large outputs must be logged to files for easier analysis
2. **Clear Technology Stack**: Maintain awareness of workspace technology and configuration
3. **Proactive Maintenance**: Keep steering documents synchronized with workspace changes
4. **Automation-Ready**: Design processes to support automation through agent hooks
5. **Searchability**: Enable easy discovery and analysis of operational data

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Command Logging** | Log large outputs to files, never flood terminal | [Command Output Logging](#command-output-logging) |
| **Technology Stack** | Windows (win32), CMD shell, VS Code with Kiro | [Technology Stack](#technology-stack) |
| **Steering Maintenance** | Update steering docs when workspace changes | [Steering Document Maintenance](#steering-document-maintenance) |
| **Log Organization** | Store in `logs/` directory with descriptive names | [Log File Organization](#log-file-organization) |
| **MCP Configuration** | User-level at `~/.kiro/settings/mcp.json` | [Model Context Protocol](#model-context-protocol) |

---

## Command Output Logging

### Core Principle

**Commands with large outputs must be logged to files for easier analysis and searching.**

Never try to capture large outputs directly in the terminal. Always pipe or redirect to log files.

### Commands That Require Logging

**Test Execution**

All test commands produce large outputs with multiple test results:

```bash
# ❌ Wrong - output floods terminal
npm test

# ✅ Correct - log to file
npm test > test-results.log 2>&1

# ✅ Also correct - with timestamp
npm test > test-results-$(date +%Y%m%d-%H%M%S).log 2>&1
```

Applies to: `npm test`, `yarn test`, `pnpm test`, `pytest`, `cargo test`, `dotnet test`, `go test ./...`, `mvn test`, `gradle test`, `jest`, `vitest`, `mocha`

**Application Startup/Server Logs**

Development servers and application startup produce continuous logs:

```bash
# ❌ Wrong - blocks terminal and hard to search
npm run dev

# ✅ Correct - use background process with logging
npm run dev > dev-server.log 2>&1 &
```

Applies to: `npm run dev`, `npm start`, `python manage.py runserver`, `cargo run`, `dotnet run`, `go run main.go`, `rails server`

**Build Processes**

Build commands produce verbose compilation output:

```bash
# ❌ Wrong
npm run build

# ✅ Correct
npm run build > build.log 2>&1
```

Applies to: `npm run build`, `yarn build`, `webpack`, `vite build`, `rollup`, `tsc`, `cargo build`, `dotnet build`, `go build`, `mvn package`, `gradle build`, `make`

**Linting and Type Checking**

Linters and type checkers can produce many warnings/errors:

```bash
# ❌ Wrong
eslint .

# ✅ Correct
eslint . > lint-results.log 2>&1
```

Applies to: `eslint`, `tslint`, `pylint`, `flake8`, `mypy`, `cargo clippy`, `rubocop`, `tsc --noEmit`

**Dependency Installation**

Package installation produces verbose output:

```bash
# ❌ Wrong
npm install

# ✅ Correct
npm install > install.log 2>&1
```

Applies to: `npm install`, `yarn install`, `pnpm install`, `pip install`, `cargo build` (first time), `dotnet restore`, `go mod download`, `bundle install`

**Database Migrations**

Migration commands show detailed SQL and status:

```bash
# ❌ Wrong
npm run migrate

# ✅ Correct
npm run migrate > migration.log 2>&1
```

Applies to: `npm run migrate`, `yarn migrate`, `python manage.py migrate`, `rails db:migrate`, `dotnet ef database update`

**Code Generation**

Generators produce lists of created files:

```bash
# ❌ Wrong
npm run generate:api

# ✅ Correct
npm run generate:api > generation.log 2>&1
```

Applies to: API generators, schema generators, scaffold commands, code generation tools

**Git Operations (Large Repos)**

Git commands in large repos can be verbose:

```bash
# ❌ Wrong (for large diffs)
git diff

# ✅ Correct
git diff > changes.log 2>&1
```

Applies to: `git log` (with many commits), `git diff` (large changes), `git status` (many files)

**Search Operations**

Searching large codebases produces many results:

```bash
# ❌ Wrong
grep -r "pattern" .

# ✅ Correct
grep -r "pattern" . > search-results.log 2>&1
```

Note: Use `grepSearch` tool instead, which handles output automatically.

**Performance Profiling**

Profilers and benchmarks produce detailed metrics:

```bash
# ❌ Wrong
npm run benchmark

# ✅ Correct
npm run benchmark > benchmark-results.log 2>&1
```

### Log File Organization

**Location**

Store logs in a dedicated directory:

```
projects/<project-name>/
  └── logs/
      ├── test-results-20241115-143022.log
      ├── build.log
      ├── dev-server.log
      └── migration.log
```

Add `logs/` to `.gitignore`:

```gitignore
# Log files
logs/
*.log
```

**Naming Convention**

Use descriptive names with timestamps for repeated operations:

- **One-time logs**: `build.log`, `install.log`
- **Repeated logs**: `test-results-YYYYMMDD-HHMMSS.log`
- **Continuous logs**: `dev-server.log` (overwrite each time)

### Windows-Specific Syntax

On Windows, use PowerShell only (do not use CMD.exe):

```powershell
# Redirect both streams
npm test *> test-results.log

# Append to existing log
npm test *>> test-results.log

# Redirect to file with timestamp
npm test *> "test-results-$(Get-Date -Format 'yyyyMMdd-HHmmss').log"
```

### After Logging

Once logged, you can:

1. **Read the log file** with `readFile` tool
2. **Search the log** with `grepSearch` tool
3. **Analyze specific sections** by reading line ranges
4. **Share relevant excerpts** with the user

---

## Technology Stack

### Configuration

- **Editor**: Visual Studio Code with Kiro extension
- **Platform**: Windows (win32)
- **Shell**: CMD

### Model Context Protocol (MCP)

The workspace uses MCP for extended AI capabilities:

- **MCP Configuration**: Located at `~/.kiro/settings/mcp.json` (user-level)
- **Active Servers**:
  - `fetch`: Provides web fetching capabilities via `mcp-server-fetch`

### Common Commands

Since this is primarily a configuration workspace, most operations are done through the Kiro interface:

- **MCP Management**: Use Command Palette → Search "MCP" for server management
- **Reconnect MCP Servers**: Available from MCP Server view in Kiro feature panel
- **File Operations**: Standard Windows CMD commands (`dir`, `type`, `copy`, etc.)

### Development Notes

- MCP servers auto-reconnect on configuration changes
- The `uvx` command is used to run MCP servers (requires `uv` Python package manager)

---

## Steering Document Maintenance

### Overview

This section provides guidelines for maintaining steering documents when new files, folders, or resources are added to the workspace.

### Activation Trigger

**This maintenance process applies when the user says**:

- "Update the steering documents"
- "Check and update steering files"
- "Refresh steering documentation"
- "Sync steering with workspace changes"
- "Maintain steering documents"

**DO NOT apply for**:

- Regular development tasks
- Feature implementation
- Bug fixes
- General questions
- Any other requests

### Maintenance Workflow

**Step 1: Scan for New Content**

When explicitly asked to update steering documents, scan these directories for new or changed content:

Primary Directories:
- `knowledge-base/` - New documentation or guides
- `best-practices/` - New best practice documents
- `templates/` - New code templates
- `boilerplates/` - New project boilerplates
- `style-guides/` - New style guides
- `checklists/` - New checklists
- `.kiro/specs/` - New spec examples

**Step 2: Identify Affected Steering Documents**

Map new content to existing steering documents and update accordingly.

**Step 3: Update Existing Steering Documents**

For each affected steering document:

1. Read the current document to understand its structure
2. Identify the appropriate section for new content
3. Add markdown links to new resources using relative paths
4. Maintain consistent formatting with existing entries
5. Update quick reference tables if present
6. Preserve existing content - only add, don't remove

**Step 4: Determine if New Steering Document is Needed**

Create a new steering document if:

- ✅ Topic has 5+ related files in knowledge base
- ✅ Topic doesn't fit naturally in existing documents
- ✅ Topic represents a distinct domain (e.g., DevOps, CI/CD, Deployment)
- ✅ Topic has its own best practices, templates, and guides
- ✅ Topic would make existing document too large (> 1000 lines)

**Don't Create New Document If**:

- ❌ Only 1-2 files for the topic
- ❌ Topic fits naturally in existing document
- ❌ Topic is a subtopic of existing document
- ❌ Would create redundancy

**Step 5: Verify Coverage**

Ensure all new resources are linked in appropriate steering documents:

- New knowledge base directories are covered
- New major sections are documented
- New steering documents are cross-referenced
- Significant new resources are accessible

**Step 6: Verify Cross-References**

Ensure all steering documents properly cross-reference each other:

- Related Documentation sections are up-to-date
- New steering documents are linked from related documents
- Knowledge base index includes all steering documents
- No broken links

### Quality Checks

Before completing maintenance, verify:

- [ ] All new files are linked in appropriate steering documents
- [ ] All links use relative paths and are clickable
- [ ] Knowledge base index is updated
- [ ] Cross-references are bidirectional
- [ ] No broken links
- [ ] Consistent formatting
- [ ] Quick reference tables updated
- [ ] Version numbers updated if significant changes
- [ ] No duplicate content across documents
- [ ] All steering documents properly cross-referenced

---

## Agent Hooks for Automation

Several operational processes can be automated using agent hooks:

**Recommended Automatic Hooks**:

- **Test Runner with Logging** - Automatic test execution with logging
- **Build with Logging** - Automatic build with logging
- **Steering Document Sync** - Auto-update steering docs when workspace changes

**Recommended Manual Hooks**:

- **Project Setup** - Initialize project structure
- **Validation** - Run validation checks

---

## See Also

- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)
- **Templates and Boilerplates**: [.kiro/steering/templates-boilerplates.md](./templates-boilerplates.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
