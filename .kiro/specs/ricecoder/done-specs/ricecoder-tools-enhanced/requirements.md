# Enhanced Tools - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 1, 2025

**Purpose**: Define requirements for webfetch, patch, todo, and web search tools

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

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

Enhanced Tools provides webfetch, patch, todowrite, todoread, and web search tools for extended functionality in `projects/ricecoder/`. These tools enable agents to fetch web content, apply code patches, manage task lists, and search the web.

The tools follow a **hybrid architecture**: built-in implementations provide default functionality, while optional MCP servers can override or extend behavior for advanced use cases. Web search supports both free public APIs and local search via MCP servers.

**Related Documentation**: [OpenCode Tools Documentation](https://opencode.ai/docs/tools/)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Webfetch Tool**: Tool for fetching and processing web content from URLs
- **Patch Tool**: Tool for applying unified diff patches to files
- **Todo Tools**: Tools for creating, reading, and updating task lists
- **Web Search Tool**: Tool for searching the web using free APIs or local search engines
- **Agent**: Autonomous component that uses tools to perform tasks
- **Tool**: Reusable capability that agents can invoke
- **Built-in Tool**: Default implementation provided by ricecoder
- **MCP Server**: External Model Context Protocol server that can override or extend tool behavior
- **Tool Provider**: Either built-in implementation or MCP server that provides tool functionality
- **Free Web Search**: Search using public APIs with no rate limits (e.g., SearXNG)
- **Local Search**: Search using self-hosted or local search engines via MCP

---

## Architecture

### Hybrid Built-in + MCP

Tools follow a provider priority chain:

1. **MCP Server** (if configured and available) - Custom implementations via external MCP servers
2. **Built-in Implementation** (fallback) - Default ricecoder implementation
3. **Error** (if both unavailable) - Report that tool is not available

This enables:

- ✅ Out-of-the-box functionality with built-in tools
- ✅ Advanced customization via custom MCP servers
- ✅ Graceful fallback when MCP is unavailable
- ✅ Zero configuration required for basic use

---

## Functional Requirements

### Requirement 1: Webfetch Tool

**User Story**: As an agent, I want to fetch web content, so that I can access online resources and incorporate them into my work.

**Acceptance Criteria**

1. WHEN webfetch is invoked with a valid URL THEN the system SHALL attempt to use a configured MCP server if available, otherwise use the built-in implementation
2. WHEN webfetch is invoked with a valid URL THEN the system SHALL retrieve the content from that URL
3. WHEN the fetch operation succeeds THEN the system SHALL return the retrieved content
4. WHEN the fetch operation fails THEN the system SHALL report the error with details about the failure cause
5. WHEN retrieved content exceeds 50KB THEN the system SHALL truncate the content and indicate truncation occurred
6. WHEN the fetch operation exceeds 10 seconds THEN the system SHALL timeout and report the timeout error
7. WHEN an MCP server is configured for webfetch THEN the system SHALL use the MCP server instead of the built-in implementation

### Requirement 2: Patch Tool

**User Story**: As an agent, I want to apply patches to files, so that I can make precise, targeted code changes.

**Acceptance Criteria**

1. WHEN patch is invoked THEN the system SHALL attempt to use a configured MCP server if available, otherwise use the built-in implementation
2. WHEN a valid unified diff patch is provided THEN the system SHALL apply the patch to the target file
3. WHEN the patch is successfully applied THEN the system SHALL update the target file with the changes
4. WHEN the patch application fails THEN the system SHALL report the error and leave the target file unchanged
5. WHEN the patch cannot be applied due to conflicting content THEN the system SHALL report the conflict and indicate which hunks failed
6. WHEN the patch format is invalid THEN the system SHALL report the format error and reject the patch
7. WHEN an MCP server is configured for patch THEN the system SHALL use the MCP server instead of the built-in implementation

### Requirement 3: Todo Tools

**User Story**: As an agent, I want to manage todos, so that I can track and organize tasks across sessions.

**Acceptance Criteria**

1. WHEN todowrite or todoread is invoked THEN the system SHALL attempt to use a configured MCP server if available, otherwise use the built-in implementation
2. WHEN todowrite is invoked with a list of todos THEN the system SHALL create new todos or update existing todos
3. WHEN todoread is invoked THEN the system SHALL return all stored todos
4. WHEN todos are created via todowrite THEN the system SHALL persist them to storage
5. WHEN todoread is invoked THEN the system SHALL return all todos that were previously stored
6. WHEN todos are updated via todowrite THEN the system SHALL persist the changes and reflect them on subsequent reads
7. WHEN an MCP server is configured for todo tools THEN the system SHALL use the MCP server instead of the built-in implementation

### Requirement 4: Web Search Tool

**User Story**: As an agent, I want to search the web, so that I can find information and incorporate search results into my work.

#### Acceptance Criteria

1. WHEN websearch is invoked with a query THEN the system SHALL attempt to use a configured MCP server if available, otherwise use the built-in free web search implementation
2. WHEN websearch is invoked with a valid query THEN the system SHALL return search results with title, URL, and snippet
3. WHEN the search operation succeeds THEN the system SHALL return results ranked by relevance
4. WHEN the search operation fails THEN the system SHALL report the error with details about the failure cause
5. WHEN search results exceed 100 items THEN the system SHALL paginate results and indicate pagination information
6. WHEN the search operation exceeds 10 seconds THEN the system SHALL timeout and report the timeout error
7. WHEN an MCP server is configured for web search THEN the system SHALL use the MCP server instead of the built-in implementation
8. WHEN using built-in web search THEN the system SHALL use free, rate-limit-free APIs (e.g., SearXNG) with no authentication required
9. WHEN using MCP-based search THEN the system SHALL support local search engines (e.g., Meilisearch, Typesense) via MCP servers

---

## Non-Functional Requirements

### Performance

- Webfetch operations SHALL complete within 10 seconds (built-in) or per MCP server configuration
- Patch application operations SHALL complete within 1 second (built-in) or per MCP server configuration
- Todo operations SHALL complete within 500 milliseconds (built-in) or per MCP server configuration
- Web search operations SHALL complete within 10 seconds (built-in) or per MCP server configuration
- MCP server detection and fallback SHALL not exceed 100 milliseconds

### Reliability

- Tools SHALL handle all errors gracefully without crashing the system
- Tools SHALL not cause system instability or resource leaks
- Built-in todo storage SHALL persist across application restarts
- System SHALL gracefully fall back to built-in implementation if MCP server becomes unavailable

### Security

- Webfetch SHALL validate URLs before fetching to prevent SSRF attacks
- Patch application SHALL validate patch format and content before applying
- Todo storage SHALL be protected from unauthorized access
- Web search SHALL validate queries to prevent injection attacks
- MCP server connections SHALL be validated and authenticated per MCP specification

### Usability

- Tool error messages SHALL clearly describe the error and suggest corrective actions
- Tool output SHALL be structured and machine-readable
- Tool APIs SHALL be consistent and intuitive
- Configuration for MCP servers SHALL be optional; tools work without configuration

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Agents Spec**: `.kiro/specs/ricecoder-agents/requirements.md`
- **Design Document**: `.kiro/specs/ricecoder-tools-enhanced/design.md`
